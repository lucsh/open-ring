//! The overlay window: showing it at the pointer, tracking the pointer, and running actions.
use crate::{
    config::{self, Action, Dial, Item, MediaCommand},
    keys, platform, AppState,
};
use serde::Serialize;
use std::{thread, sync::mpsc, time::{Duration, Instant}};
use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

/// Must match SIDE in src/lib/geometry.ts.
const SIDE: f64 = 360.0;

/// Repeats of a held key arrive closer together than this.
const REPEAT_GAP: Duration = Duration::from_secs(1);
/// Presses shorter than this may be mouse software sending taps while a button is held...
const SHORT_PRESS: Duration = Duration::from_millis(120);
/// ...so in hold mode, wait this long for a second one before treating the key as released.
const FIRST_TAP_GRACE: Duration = Duration::from_millis(500);
/// Once presses are arriving steadily, the next one is due sooner.
const REPEAT_GRACE: Duration = Duration::from_millis(120);

/// Where the ring is, in desktop units: pixels on Windows, points on macOS.
#[derive(Clone, Copy)]
pub struct Place {
    x: f64,
    y: f64,
    scale: f64,
}

#[derive(Default)]
pub struct RingState {
    /// Set while the ring is open. The number tells an old tracking thread to stop.
    pub open: Option<(u64, Place, Instant)>,
    opened: u64,
    previous_focus: isize,
    /// Whether the ring on show closes when the trigger is let go.
    hold: bool,
    /// When the trigger went down, until it is released.
    down: Option<Instant>,
    last_press: Option<Instant>,
    presses: u64,
    /// The bubbles on show, which depend on the app in front.
    items: Vec<Item>,
}

#[derive(Serialize, Clone)]
struct Opened {
    accent: String,
    hold: bool,
    /// Wheel events arrive with the opposite sign to how dials should turn.
    flip_wheel: bool,
    items: Vec<Item>,
}

#[derive(Serialize, Clone)]
struct Pointer {
    x: f64,
    y: f64,
}

#[derive(Serialize, Clone)]
struct Release {
    pointer: Pointer,
    held_ms: u64,
}

#[cfg(target_os = "macos")]
mod panel {
    tauri_nspanel::tauri_panel! {
        panel!(RingPanel {
            config: {
                can_become_key_window: false,
                can_become_main_window: false,
                is_floating_panel: true
            }
        })
    }
}

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let window = WebviewWindowBuilder::new(app, "ring", WebviewUrl::App("ring.html".into()))
        .title("Open Ring Overlay")
        .inner_size(SIDE, SIDE)
        .decorations(false)
        .transparent(true)
        .shadow(false)
        .resizable(false)
        .always_on_top(true)
        .skip_taskbar(true)
        .visible_on_all_workspaces(true)
        .focusable(false)
        .focused(false)
        .accept_first_mouse(true)
        .visible(false)
        .build()?;
    #[cfg(target_os = "macos")]
    {
        use tauri_nspanel::{CollectionBehavior, PanelLevel, StyleMask, WebviewWindowExt};
        let panel = window.to_panel::<panel::RingPanel>()?;
        if let Err(e) = panel.add_style_mask(StyleMask::empty().nonactivating_panel().value()) {
            eprintln!("ring panel may take focus: {e}");
        }
        panel.set_level(PanelLevel::PopUpMenu.value());
        panel.set_hides_on_deactivate(false);
        panel.set_collection_behavior(
            CollectionBehavior::new().can_join_all_spaces().full_screen_auxiliary().stationary().value(),
        );
    }
    #[cfg(windows)]
    platform::make_overlay(window.hwnd()?);
    let _ = window;
    Ok(())
}

/// Shows the window centred on `place` without taking focus.
fn show_window(window: &WebviewWindow, place: Place) {
    let half = SIDE * place.scale / 2.0;
    #[cfg(windows)]
    if let Ok(handle) = window.hwnd() {
        let (x, y) = ((place.x - half).round() as i32, (place.y - half).round() as i32);
        platform::show_overlay(handle, x, y, (half * 2.0).round() as i32);
    }
    #[cfg(target_os = "macos")]
    {
        use tauri_nspanel::ManagerExt;
        let _ = window.set_position(tauri::LogicalPosition::new(place.x - half, place.y - half));
        if let Ok(panel) = window.app_handle().get_webview_panel("ring") {
            panel.order_front_regardless();
        }
    }
}

fn hide_window(window: &WebviewWindow) {
    #[cfg(windows)]
    if let Ok(handle) = window.hwnd() {
        platform::hide_overlay(handle);
    }
    #[cfg(target_os = "macos")]
    {
        use tauri_nspanel::ManagerExt;
        if let Ok(panel) = window.app_handle().get_webview_panel("ring") {
            panel.hide();
        }
    }
}

fn pointer(app: &AppHandle) -> Option<(f64, f64)> {
    let p = app.cursor_position().ok()?;
    // macOS reports points multiplied by the primary display's scale.
    let unit = if cfg!(target_os = "macos") { app.primary_monitor().ok()??.scale_factor() } else { 1.0 };
    Some((p.x / unit, p.y / unit))
}

/// Centres the ring on the pointer, moved inward if it would leave the display.
fn place(app: &AppHandle) -> Option<Place> {
    let (x, y) = pointer(app)?;
    for m in app.available_monitors().ok()? {
        let unit = if cfg!(target_os = "macos") { m.scale_factor() } else { 1.0 };
        let (left, top) = (m.position().x as f64 / unit, m.position().y as f64 / unit);
        let (w, h) = (m.size().width as f64 / unit, m.size().height as f64 / unit);
        if x < left || y < top || x >= left + w || y >= top + h {
            continue;
        }
        let scale = m.scale_factor() / unit;
        let half = SIDE * scale / 2.0;
        return Some(Place {
            x: x.clamp(left + half, (left + w - half).max(left + half)),
            y: y.clamp(top + half, (top + h - half).max(top + half)),
            scale,
        });
    }
    Some(Place { x, y, scale: 1.0 })
}

fn relative(app: &AppHandle, place: Place) -> Option<Pointer> {
    let (x, y) = pointer(app)?;
    Some(Pointer { x: (x - place.x) / place.scale, y: (y - place.y) / place.scale })
}

pub fn pressed(app: &AppHandle) {
    let state = app.state::<AppState>();
    let (was_open, hold) = {
        let mut ring = state.ring.lock().unwrap();
        let recent = ring.last_press.replace(Instant::now()).is_some_and(|t| t.elapsed() < REPEAT_GAP);
        ring.presses += 1;
        if ring.down.is_some() && recent {
            return; // a repeat of the key being held
        }
        ring.down = Some(Instant::now());
        (ring.open.is_some(), ring.hold)
    };
    if was_open {
        // In hold mode this is the next tap from a held mouse button.
        if !hold {
            close(app);
        }
        return;
    }
    let (Some(window), Some(place)) = (app.get_webview_window("ring"), place(app)) else { return };
    let opened = {
        let config = state.config.lock().unwrap();
        Opened {
            accent: config.accent.clone(),
            hold: config.hold,
            flip_wheel: platform::wheel_reversed() != config.reverse_dials,
            items: config.items_for(platform::focused_app().as_deref()).to_vec(),
        }
    };
    let id = {
        let mut ring = state.ring.lock().unwrap();
        ring.opened += 1;
        ring.open = Some((ring.opened, place, Instant::now()));
        ring.previous_focus = platform::focused_window();
        ring.items = opened.items.clone();
        ring.hold = opened.hold;
        ring.opened
    };
    let _ = app.emit_to("ring", "ring:open", opened);
    show_window(&window, place);
    sync_escape(app);
    track(app.clone(), id, place);
}

/// Claims Esc while the ring is open and gives it back afterwards. The ring never has keyboard
/// focus, so it can't see the key itself. Runs on its own thread because shortcuts can't be
/// changed from inside a shortcut handler; the lock makes the last open or close win.
fn sync_escape(app: &AppHandle) {
    let app = app.clone();
    thread::spawn(move || {
        let state = app.state::<AppState>();
        let mut claimed = state.escape.lock().unwrap();
        let open = state.ring.lock().unwrap().open.is_some();
        if open == *claimed {
            return;
        }
        let shortcuts = app.global_shortcut();
        let changed = if open {
            shortcuts.on_shortcut("Escape", |app, _, event| {
                if event.state == ShortcutState::Pressed {
                    close(app);
                }
            })
        } else {
            shortcuts.unregister("Escape")
        };
        if changed.is_ok() {
            *claimed = open;
        }
    });
}

/// Streams the pointer to the ring. Polling also covers the pointer leaving the window,
/// so quick flicks register and clicking elsewhere dismisses the ring.
fn track(app: AppHandle, id: u64, place: Place) {
    thread::spawn(move || {
        let mut was_down = platform::mouse_down();
        loop {
            let current = app.state::<AppState>().ring.lock().unwrap().open.map(|(id, ..)| id);
            if current != Some(id) {
                return;
            }
            if let Some(p) = relative(&app, place) {
                let down = platform::mouse_down();
                let outside = p.x.abs().max(p.y.abs()) > SIDE / 2.0;
                if down && !was_down && outside {
                    close(&app);
                    return;
                }
                was_down = down;
                let _ = app.emit_to("ring", "ring:pointer", p);
            }
            thread::sleep(Duration::from_millis(12));
        }
    });
}

pub fn released(app: &AppHandle) {
    let state = app.state::<AppState>();
    let (grace, presses) = {
        let mut ring = state.ring.lock().unwrap();
        // Repeats can each report the same release.
        let Some(since) = ring.down.take() else { return };
        let grace = if !ring.hold {
            None
        } else if since.elapsed() < SHORT_PRESS {
            Some(FIRST_TAP_GRACE)
        } else if ring.last_press.is_some_and(|t| t.elapsed() < SHORT_PRESS) {
            Some(REPEAT_GRACE)
        } else {
            None
        };
        (grace, ring.presses)
    };
    let Some(grace) = grace else {
        finish_release(app);
        return;
    };
    let app = app.clone();
    thread::spawn(move || {
        thread::sleep(grace);
        if app.state::<AppState>().ring.lock().unwrap().presses == presses {
            finish_release(&app);
        }
    });
}

fn finish_release(app: &AppHandle) {
    let Some((_, place, since)) = app.state::<AppState>().ring.lock().unwrap().open else { return };
    if let Some(pointer) = relative(app, place) {
        let held_ms = since.elapsed().as_millis() as u64;
        let _ = app.emit_to("ring", "ring:release", Release { pointer, held_ms });
    }
}

pub fn close(app: &AppHandle) {
    if app.state::<AppState>().ring.lock().unwrap().open.take().is_none() {
        return;
    }
    let _ = app.emit_to("ring", "ring:closed", ());
    if let Some(window) = app.get_webview_window("ring") {
        hide_window(&window);
    }
    sync_escape(app);
}

#[tauri::command]
pub fn close_ring(app: AppHandle) {
    close(&app);
}

#[tauri::command]
pub fn volume_text() -> String {
    platform::volume_text()
}

#[tauri::command]
pub fn step_volume(percent: f32) -> String {
    let _ = platform::step_volume(percent.clamp(-25.0, 25.0));
    platform::volume_text()
}

#[tauri::command]
pub fn toggle_mute() -> String {
    let _ = platform::toggle_mute();
    platform::volume_text()
}

/// Runs the chosen item. The page only names a position in the ring on show, so it
/// can't ask for anything the user hasn't configured.
///
/// With `stay`, media and mute leave the ring up so they can be clicked repeatedly.
/// Shortcuts and launchers always close it, since they act on whatever is behind it.
#[tauri::command]
pub fn perform(app: AppHandle, path: Vec<usize>, stay: bool) {
    let state = app.state::<AppState>();
    let Some(action) = config::find(&state.ring.lock().unwrap().items, &path).map(|i| i.action.clone()) else { return };
    if stay && matches!(action, Action::Media { .. } | Action::Mute | Action::MuteMic) {
        if let Err(e) = run(&action) {
            fail(&app, &e);
        }
        return;
    }
    let focus = state.ring.lock().unwrap().previous_focus;
    close(&app);
    platform::restore_focus(focus);
    thread::spawn(move || {
        // Keys still held from the trigger would otherwise mix into the shortcut we send.
        let start = Instant::now();
        while platform::modifiers_down() && start.elapsed() < Duration::from_millis(1500) {
            thread::sleep(Duration::from_millis(10));
        }
        let steps = if let Action::Steps { steps } = action { steps } else { vec![action] };
        for step in steps {
            if let Action::Wait { ms } = step {
                thread::sleep(Duration::from_millis(ms.into()));
                continue;
            }
            if let Err(e) = run_on_main(&app, step) {
                fail(&app, &e);
                return;
            }
            // Gives the app in front a moment to react before the next step.
            thread::sleep(Duration::from_millis(40));
        }
    });
}

/// Shows why an action didn't work. A missing permission is explained in the settings window.
fn fail(app: &AppHandle, error: &str) {
    if error == keys::NOT_ALLOWED {
        close(app);
        crate::settings::open(app);
    } else {
        crate::report(app, error);
    }
}

/// Runs an action on the main thread and waits for its result.
fn run_on_main(app: &AppHandle, action: Action) -> Result<(), String> {
    let (done, result) = mpsc::channel();
    app.run_on_main_thread(move || {
        let _ = done.send(run(&action));
    })
    .map_err(|e| e.to_string())?;
    result.recv().map_err(|e| e.to_string())?
}

/// Turns the dial at `path`: up for positive notches, down for negative. The ring stays open.
/// Returns false if a key held from the trigger would corrupt the shortcut.
#[tauri::command]
pub fn turn_dial(app: AppHandle, path: Vec<usize>, notches: i32) -> Result<bool, String> {
    let state = app.state::<AppState>();
    let found = config::find(&state.ring.lock().unwrap().items, &path).map(|i| i.action.clone());
    let Some(Action::Dial { dial, mac }) = found else { return Ok(false) };
    if platform::modifiers_down() {
        return Ok(false);
    }
    let dial = for_this_os(dial, mac);
    let combo = keys::parse_combo(if notches > 0 { &dial.up } else { &dial.down })?;
    for _ in 0..notches.unsigned_abs().min(5) {
        if let Err(e) = keys::send(&combo) {
            if e == keys::NOT_ALLOWED {
                fail(&app, &e);
            }
            return Err(e);
        }
    }
    Ok(true)
}

fn for_this_os(dial: Dial, mac: Option<Dial>) -> Dial {
    mac.filter(|_| cfg!(target_os = "macos")).unwrap_or(dial)
}

fn run(action: &Action) -> Result<(), String> {
    let mac = cfg!(target_os = "macos");
    match action {
        Action::Media { command } => keys::tap(match command {
            MediaCommand::PlayPause => enigo::Key::MediaPlayPause,
            MediaCommand::Next => enigo::Key::MediaNextTrack,
            MediaCommand::Previous => enigo::Key::MediaPrevTrack,
        }),
        Action::Mute => platform::toggle_mute(),
        Action::Keys { keys, mac: other } => {
            keys::send(&keys::parse_combo(if mac { other.as_ref().unwrap_or(keys) } else { keys })?)
        }
        Action::Open { windows, mac: other } => match if mac { other } else { windows } {
            Some(target) => platform::open(target),
            None => Err("This bubble has nothing to open on this computer.".into()),
        },
        Action::MuteMic => platform::toggle_mic(),
        Action::Lock => platform::lock(),
        Action::Text { text } => keys::type_text(text),
        Action::Dial { dial, mac } => match for_this_os(dial.clone(), mac.clone()).press {
            Some(press) => keys::send(&keys::parse_combo(&press)?),
            None => Ok(()),
        },
        // Handled by the ring page or by `perform`.
        Action::Volume { .. } | Action::Folder { .. } | Action::Steps { .. } | Action::Wait { .. } => Ok(()),
    }
}
