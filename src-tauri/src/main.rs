#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod config;
mod keys;
mod platform;
mod ring;
mod settings;

use config::Config;
use std::{path::PathBuf, sync::Mutex};
use tauri::{
    menu::{Menu, MenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Manager, RunEvent,
};
use tauri_plugin_dialog::{DialogExt, MessageDialogKind};
use tauri_plugin_global_shortcut::Shortcut;

pub struct AppState {
    path: PathBuf,
    config: Mutex<Config>,
    ring: Mutex<ring::RingState>,
    trigger: Mutex<Option<Shortcut>>,
    /// Whether Esc is currently claimed to close the ring.
    escape: Mutex<bool>,
    /// A startup problem to show once in the settings window.
    problem: Mutex<Option<String>>,
}

pub fn report(app: &AppHandle, message: &str) {
    app.dialog().message(message).title("Open Ring").kind(MessageDialogKind::Error).show(|_| {});
}

/// Loads the config, keeping a copy of one that can't be read instead of overwriting it.
fn load(path: &PathBuf) -> (Config, Option<String>, bool) {
    if !path.exists() {
        let config = Config::default();
        let problem = config.save(path).err();
        return (config, problem, true);
    }
    match Config::load(path) {
        Ok(config) => (config, None, false),
        Err(e) => {
            let backup = path.with_extension("broken.json");
            let _ = std::fs::copy(path, &backup);
            let note = format!("Your config couldn't be read, so the default ring is loaded. The old file is at {}. ({e})", backup.display());
            (Config::default(), Some(note), false)
        }
    }
}

fn main() {
    let builder = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _, _| settings::open(app)))
        .plugin(tauri_plugin_global_shortcut::Builder::new().build())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_autostart::Builder::new().build());
    #[cfg(target_os = "macos")]
    let builder = builder.plugin(tauri_nspanel::init());

    builder
        .invoke_handler(tauri::generate_handler![
            ring::close_ring,
            ring::perform,
            ring::volume_text,
            ring::step_volume,
            ring::toggle_mute,
            ring::turn_dial,
            settings::get_status,
            settings::can_press_keys,
            settings::ask_for_keyboard,
            settings::save_config,
            settings::pause_trigger,
            settings::set_autostart,
            settings::running_apps,
            settings::export_config,
            settings::pick_import,
        ])
        .setup(|app| {
            // Lives in the menu bar, with no Dock icon.
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);

            let path = app.path().app_config_dir()?.join("config.json");
            let (config, mut problem, first_run) = load(&path);
            let trigger = config.trigger.clone();
            app.manage(AppState {
                path,
                config: Mutex::new(config),
                ring: Default::default(),
                trigger: Mutex::new(None),
                escape: Mutex::new(false),
                problem: Mutex::new(None),
            });
            let handle = app.handle();
            ring::create(handle)?;
            if let Err(e) = settings::set_trigger(handle, &trigger) {
                problem = Some(problem.map_or(e.clone(), |p| format!("{p} {e}")));
            }

            let open = MenuItem::with_id(app, "settings", "Settings…", true, None::<&str>)?;
            let quit = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            TrayIconBuilder::new()
                .icon(app.default_window_icon().expect("bundled icon").clone())
                .tooltip("Open Ring")
                .menu(&Menu::with_items(app, &[&open, &quit])?)
                .show_menu_on_left_click(cfg!(target_os = "macos"))
                .on_menu_event(|app, event| match event.id().as_ref() {
                    "settings" => settings::open(app),
                    "quit" => app.exit(0),
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                        if !cfg!(target_os = "macos") {
                            settings::open(tray.app_handle());
                        }
                    }
                })
                .build(app)?;

            if first_run || problem.is_some() {
                *app.state::<AppState>().problem.lock().unwrap() = problem;
                settings::open(handle);
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .expect("error while starting Open Ring")
        .run(|_, event| {
            // Closing the settings window leaves the ring running.
            if let RunEvent::ExitRequested { code: None, api, .. } = event {
                api.prevent_exit();
            }
        });
}
