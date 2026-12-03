//! System tray icon + menu (show/hide, quick add, ghost mode, settings, quit).

use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager};

use crate::island;
use crate::state::AppState;

pub fn create(app: &AppHandle) -> tauri::Result<()> {
    let en = app.state::<AppState>().settings().language == "en";
    let label = |id: &str, en_text: &str| {
        if en {
            en_text.to_string()
        } else {
            id.to_string()
        }
    };

    let toggle = MenuItem::with_id(
        app,
        "toggle",
        label("Tampilkan / sembunyikan island", "Show / hide island"),
        true,
        None::<&str>,
    )?;
    let quick = MenuItem::with_id(
        app,
        "quickadd",
        label(
            "Tambah pengingat…  (Ctrl+Alt+Space)",
            "Add reminder…  (Ctrl+Alt+Space)",
        ),
        true,
        None::<&str>,
    )?;
    let ghost = MenuItem::with_id(
        app,
        "ghost",
        label("Ghost mode  (Ctrl+Alt+N)", "Ghost mode  (Ctrl+Alt+N)"),
        true,
        None::<&str>,
    )?;
    let settings = MenuItem::with_id(
        app,
        "settings",
        label("Pengaturan", "Settings"),
        true,
        None::<&str>,
    )?;
    let separator = PredefinedMenuItem::separator(app)?;
    let quit = MenuItem::with_id(app, "quit", label("Keluar", "Quit"), true, None::<&str>)?;
    let menu = Menu::with_items(
        app,
        &[&toggle, &quick, &ghost, &settings, &separator, &quit],
    )?;

    let mut builder = TrayIconBuilder::with_id("island-tray")
        .tooltip("Island")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id.as_ref() {
            "toggle" => island::toggle(app),
            "quickadd" => island::command(app, "quickadd"),
            "ghost" => island::toggle_ghost(app),
            "settings" => island::command(app, "settings"),
            "quit" => crate::quit(app),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                island::toggle(tray.app_handle());
            }
        });
    if let Some(icon) = app.default_window_icon() {
        builder = builder.icon(icon.clone());
    }
    builder.build(app)?;
    Ok(())
}
