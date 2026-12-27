//! Commands behind the settings window.
use crate::{config::Config, keys, platform, ring, AppState};
use serde::Serialize;
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder, WindowEvent};
use tauri_plugin_autostart::ManagerExt;
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_global_shortcut::{GlobalShortcutExt, ShortcutState};

pub fn open(app: &AppHandle) {
    if let Some(window) = app.get_webview_window("settings") {
        let _ = window.unminimize();
        let _ = window.show();
        let _ = window.set_focus();
        return;
    }
    let built = WebviewWindowBuilder::new(app, "settings", WebviewUrl::App("index.html".into()))
        .title("Open Ring")
        .inner_size(920.0, 820.0)
        .min_inner_size(780.0, 560.0)
        // Lets the page use ordinary HTML drag and drop for reordering on Windows.
        .disable_drag_drop_handler()
        .build();
    match built {
        Ok(window) => {
            let handle = app.clone();
            window.on_window_event(move |event| {
                // Closing mid-capture must not leave the ring without its key.
                if let WindowEvent::Destroyed = event {
                    let _ = pause_trigger(handle.clone(), false);
                }
            });
            let _ = window.set_focus();
        }
        Err(e) => eprintln!("settings window: {e}"),
    }
}

/// Makes `trigger` the key that opens the ring. On failure the old one keeps working.
pub fn set_trigger(app: &AppHandle, trigger: &str) -> Result<(), String> {
    let shortcut = keys::parse_trigger(trigger)?;
    let state = app.state::<AppState>();
    let mut current = state.trigger.lock().unwrap();
    if *current == Some(shortcut) {
        return Ok(());
    }
    app.global_shortcut()
        .on_shortcut(shortcut, |app, _, event| match event.state {
            ShortcutState::Pressed => ring::pressed(app),
            ShortcutState::Released => ring::released(app),
        })
        .map_err(|_| format!("{trigger} is already used by another app. Pick a different key."))?;
    if let Some(old) = current.replace(shortcut) {
        let _ = app.global_shortcut().unregister(old);
    }
    Ok(())
}

#[derive(Serialize)]
pub struct Status {
    config: Config,
    mac: bool,
    can_press_keys: bool,
    autostart: bool,
    problem: Option<String>,
}

#[tauri::command]
pub fn get_status(app: AppHandle) -> Status {
    let state = app.state::<AppState>();
    let config = state.config.lock().unwrap().clone();
    let problem = state.problem.lock().unwrap().take();
    Status {
        config,
        mac: cfg!(target_os = "macos"),
        can_press_keys: platform::can_press_keys(),
        autostart: app.autolaunch().is_enabled().unwrap_or(false),
        problem,
    }
}

#[tauri::command]
pub fn can_press_keys() -> bool {
    platform::can_press_keys()
}

#[tauri::command]
pub fn ask_for_keyboard() -> Result<(), String> {
    platform::ask_for_keyboard()
}

#[tauri::command]
pub fn save_config(app: AppHandle, config: Config) -> Result<(), String> {
    config.validate()?;
    let state = app.state::<AppState>();
    let old = state.config.lock().unwrap().trigger.clone();
    set_trigger(&app, &config.trigger)?;
    if let Err(e) = config.save(&state.path) {
        let _ = set_trigger(&app, &old);
        return Err(format!("Couldn't save: {e}"));
    }
    *state.config.lock().unwrap() = config;
    Ok(())
}

/// Releases the trigger while the user is choosing a new one, so the page can see the key press.
#[tauri::command]
pub fn pause_trigger(app: AppHandle, paused: bool) -> Result<(), String> {
    let state = app.state::<AppState>();
    if paused {
        if let Some(old) = state.trigger.lock().unwrap().take() {
            let _ = app.global_shortcut().unregister(old);
        }
        return Ok(());
    }
    let trigger = state.config.lock().unwrap().trigger.clone();
    set_trigger(&app, &trigger)
}

/// Apps to offer when adding a ring for one, without duplicates or this app itself.
#[tauri::command]
pub fn running_apps() -> Vec<String> {
    let mut apps = platform::running_apps();
    apps.retain(|a| !a.to_lowercase().starts_with("open-ring") && a != "Open Ring");
    apps.sort_by_key(|a| a.to_lowercase());
    apps.dedup_by_key(|a| a.to_lowercase());
    apps
}

#[tauri::command]
pub fn set_autostart(app: AppHandle, enabled: bool) -> Result<(), String> {
    let auto = app.autolaunch();
    if enabled { auto.enable() } else { auto.disable() }.map_err(|e| e.to_string())
}

// The dialogs below block, so these commands are async to stay off the main thread.

#[tauri::command]
pub async fn export_config(app: AppHandle) -> Result<bool, String> {
    let config = app.state::<AppState>().config.lock().unwrap().clone();
    let picked = app
        .dialog()
        .file()
        .set_title("Export ring")
        .set_file_name("my-ring.json")
        .add_filter("Open Ring config", &["json"])
        .blocking_save_file();
    let Some(path) = picked else { return Ok(false) };
    config.save(&path.into_path().map_err(|e| e.to_string())?)?;
    Ok(true)
}

#[derive(Serialize)]
pub struct Import {
    name: String,
    config: Config,
    launches: Vec<String>,
}

/// Reads a config for preview. Nothing changes until the page calls `save_config`.
#[tauri::command]
pub async fn pick_import(app: AppHandle) -> Result<Option<Import>, String> {
    let picked = app
        .dialog()
        .file()
        .set_title("Import ring")
        .add_filter("Open Ring config", &["json"])
        .blocking_pick_file();
    let Some(path) = picked else { return Ok(None) };
    let path = path.into_path().map_err(|e| e.to_string())?;
    let config = Config::load(&path)?;
    let name = path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default();
    Ok(Some(Import { name, launches: config.launches(), config }))
}
