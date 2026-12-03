//! Island — a Dynamic-Island-style desktop shell for Windows (Tauri 2).
//!
//! Architecture (see README): providers (speed, reminders, Google Calendar /
//! Tasks, media) publish `Activity` items to the event bus; the Svelte UI's
//! Activity Manager decides what the single black island shows.

mod activity;
mod commands;
mod db;
mod google;
mod island;
mod media;
mod reminders;
mod settings;
mod speed;
mod state;
mod tray;
mod util;
mod win;

use std::path::PathBuf;
use std::time::Duration;

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager};

use crate::state::AppState;

/// Saves everything and exits (tray "Quit", island quit button).
pub(crate) fn quit(app: &AppHandle) {
    speed::flush(app);
    app.state::<AppState>().save_persisted();
    app.exit(0);
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
struct NoticePayload {
    key: String,
    count: u32,
}

/// One-time import of NetSpeed Monitor V.2/V.3 history (`netspeed_stats.json`).
fn auto_import_v3(app: AppHandle) {
    let _ = std::thread::Builder::new()
        .name("island-v3-import".into())
        .spawn(move || {
            std::thread::sleep(Duration::from_secs(5));
            let st = app.state::<AppState>();
            let already = st
                .db
                .lock()
                .ok()
                .and_then(|c| db::kv_get(&c, "v3_imported"))
                .is_some();
            if already {
                return;
            }
            let mut candidates: Vec<PathBuf> = Vec::new();
            if let Some(dir) = std::env::current_exe()
                .ok()
                .and_then(|p| p.parent().map(|d| d.to_path_buf()))
            {
                candidates.push(dir.join("netspeed_stats.json"));
            }
            for p in [
                r"D:\Apps\NetSpeedMonitor\netspeed_stats.json",
                r"D:\vscode\netspeed_stats.json",
                r"D:\vscode\dist\netspeed_stats.json",
            ] {
                candidates.push(PathBuf::from(p));
            }
            let Some(path) = candidates.into_iter().find(|p| p.is_file()) else {
                return;
            };

            if st.first_run {
                if let Some(s) = speed::import_v3_settings(&path, &st.settings()) {
                    if let (Ok(json), Ok(conn)) = (serde_json::to_string(&s), st.db.lock()) {
                        let _ = db::kv_set(&conn, "settings", &json);
                    }
                    if let Ok(mut cur) = st.settings.write() {
                        *cur = s.clone();
                    }
                    let _ = app.emit("settings:changed", &s);
                    island::reposition(&app);
                }
            }
            match speed::import_v3(&app, &path) {
                Ok(count) => {
                    let _ = app.emit(
                        "island:notice",
                        NoticePayload {
                            key: "importedV3".into(),
                            count,
                        },
                    );
                }
                Err(e) => eprintln!("[import] {}: {e}", path.display()),
            }
        });
}

pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            island::show(app);
        }))
        .plugin(tauri_plugin_autostart::init(
            tauri_plugin_autostart::MacosLauncher::LaunchAgent,
            Some(vec!["--autostart"]),
        ))
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .setup(|app| {
            let handle = app.handle().clone();
            let state = AppState::init(&handle)?;
            app.manage(state);

            island::register_shortcuts(&handle);
            tray::create(&handle)?;
            island::setup(&handle)?;
            island::spawn_pointer_poller(handle.clone());

            speed::spawn(handle.clone());
            reminders::spawn(handle.clone());
            google::spawn(handle.clone());
            media::spawn(handle.clone());
            auto_import_v3(handle);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            commands::island_set_hit_rects,
            commands::island_start_drag,
            commands::island_info,
            commands::island_set_ghost,
            commands::island_focus,
            commands::island_hide,
            commands::app_quit,
            commands::open_url,
            commands::settings_get,
            commands::settings_save,
            commands::speed_snapshot,
            commands::speed_reset_session,
            commands::usage_report,
            commands::export_report_png,
            commands::import_v3_history,
            commands::activities_get,
            commands::activity_action,
            commands::reminders_list,
            commands::reminder_add,
            commands::reminder_update,
            commands::reminder_delete,
            commands::reminder_complete,
            commands::reminder_snooze,
            commands::google_status,
            commands::google_data,
            commands::google_connect,
            commands::google_disconnect,
            commands::google_sync_now,
            commands::media_control,
        ])
        .build(tauri::generate_context!())
        .expect("error while building Island")
        .run(|app, event| {
            if let tauri::RunEvent::Exit = event {
                speed::flush(app);
                app.state::<AppState>().save_persisted();
            }
        });
}
