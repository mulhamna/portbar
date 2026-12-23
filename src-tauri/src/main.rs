#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod updates;

use portbar_core::PortEntry;
use tauri::{
    menu::{Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, WindowEvent,
};
use tauri_plugin_clipboard_manager::ClipboardExt;
use tauri_plugin_notification::NotificationExt;

async fn blocking<T: Send + 'static>(
    task: impl FnOnce() -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(task)
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn scan(include_all: bool) -> Result<Vec<PortEntry>, String> {
    blocking(move || portbar_core::scan(include_all)).await
}

#[tauri::command]
async fn stop_container(runtime: String, id: String, port: u16) -> Result<(), String> {
    blocking(move || portbar_core::stop_container(&runtime, &id, port)).await
}

#[tauri::command]
async fn terminate(pid: u32, port: u16) -> Result<(), String> {
    blocking(move || portbar_core::terminate(pid, port)).await
}

#[tauri::command]
fn copy_port(app: AppHandle, port: u16) -> Result<(), String> {
    app.clipboard()
        .write_text(format!(":{port}"))
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn open_port(port: u16, target: Option<u16>) -> Result<(), String> {
    let scheme = if target.unwrap_or(port) == 443 {
        "https"
    } else {
        "http"
    };
    tauri_plugin_opener::open_url(format!("{scheme}://localhost:{port}"), None::<&str>)
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn notify_update(app: AppHandle, version: String) -> Result<(), String> {
    let version = semver::Version::parse(&version).map_err(|e| e.to_string())?;
    app.notification()
        .builder()
        .title(format!("PortBar {version} is available"))
        .body("Open PortBar settings to update.")
        .show()
        .map_err(|e| e.to_string())
}

#[tauri::command]
fn restart(app: AppHandle) {
    app.request_restart();
}

#[tauri::command]
fn notify_ports(app: AppHandle, ports: Vec<u16>) -> Result<(), String> {
    let ports = ports
        .into_iter()
        .map(|p| format!(":{p}"))
        .collect::<Vec<_>>();
    app.notification()
        .builder()
        .title("New listening ports")
        .body(ports.join(", "))
        .show()
        .map_err(|e| e.to_string())
}

fn tray_title(symbol: &str, count: Option<usize>) -> Result<String, String> {
    if symbol.chars().any(char::is_control) || symbol.encode_utf16().count() > 8 {
        return Err("Use up to eight characters".into());
    }
    let text = symbol.trim();
    Ok(match count {
        Some(n) if text.is_empty() => n.to_string(),
        Some(n) => format!("{text} {n}"),
        None => text.to_owned(),
    })
}

fn badge_image(pixels: Vec<u8>) -> Result<tauri::image::Image<'static>, String> {
    const HEIGHT: usize = 44;
    let width = pixels.len() / (HEIGHT * 4);
    if !(1..=256).contains(&width) || pixels.len() != width * HEIGHT * 4 {
        return Err("Invalid menu bar badge size".into());
    }
    Ok(tauri::image::Image::new_owned(
        pixels,
        width as u32,
        HEIGHT as u32,
    ))
}

#[tauri::command]
fn tray_icon(
    app: AppHandle,
    icon: &str,
    symbol: &str,
    count: Option<usize>,
    pixels: Option<Vec<u8>>,
) -> Result<(), String> {
    let tray = app.tray_by_id("ports").ok_or("Tray unavailable")?;
    let title = tray_title(if icon == "custom" { symbol } else { "" }, count)?;
    match icon {
        "badge" => tray.set_icon(Some(badge_image(pixels.ok_or("Missing badge image")?)?)),
        "portbar" => tray.set_icon(Some(tauri::include_image!("icons/tray.png"))),
        "network" => tray.set_icon_templated(Some(tauri::include_image!("icons/network.png"))),
        "computer" => tray.set_icon_templated(Some(tauri::include_image!("icons/computer.png"))),
        #[cfg(target_os = "macos")]
        "custom" if !symbol.trim().is_empty() => {
            // Keep the status item visible while switching to a text-only button.
            tray.set_title(Some(&title)).map_err(|e| e.to_string())?;
            return tray.set_icon(None).map_err(|e| e.to_string());
        }
        _ => return Err("Choose a valid tray icon".into()),
    }
    .map_err(|e| e.to_string())?;
    #[cfg(windows)]
    return tray
        .set_tooltip(Some(if title.is_empty() {
            "PortBar".into()
        } else {
            format!("PortBar · {title} ports")
        }))
        .map_err(|e| e.to_string());
    #[cfg(not(windows))]
    tray.set_title(Some(title)).map_err(|e| e.to_string())
}

#[tauri::command]
fn legacy_preferences() -> serde_json::Value {
    #[cfg(target_os = "macos")]
    if let Some(home) = std::env::var_os("HOME") {
        let file =
            std::path::PathBuf::from(home).join("Library/Preferences/com.portbar.PortBar.plist");
        if let Ok(prefs) = plist::Value::from_file(file) {
            let mut result = serde_json::json!({});
            for key in [
                "autoWatch",
                "defaultShowAll",
                "notifyOnNewPort",
                "showCount",
                "columns",
            ] {
                if let Some(value) = prefs
                    .as_dictionary()
                    .and_then(|p| p.get(&format!("pb.{key}")))
                {
                    result[key] = serde_json::json!(value);
                }
            }
            return result;
        }
    }
    serde_json::json!({})
}

#[tauri::command]
fn quit(app: AppHandle) {
    app.exit(0);
}

fn show(app: &AppHandle, action: &str) -> tauri::Result<()> {
    if let Some(window) = app.get_webview_window("main") {
        if matches!(action, "show" | "settings") {
            window.unminimize()?;
            window.show()?;
            window.set_focus()?;
        }
        window.emit("tray-action", action)?;
    }
    Ok(())
}

fn setup_tray(app: &tauri::App) -> tauri::Result<()> {
    let item = |id, label| MenuItem::with_id(app, id, label, true, None::<&str>);
    let menu = Menu::with_items(
        app,
        &[
            &item("show", "Show PortBar")?,
            &item("watch", "Toggle watch")?,
            &item("refresh", "Refresh now")?,
            &item("settings", "Settings…")?,
            &PredefinedMenuItem::separator(app)?,
            &item("quit", "Quit PortBar")?,
        ],
    )?;
    TrayIconBuilder::with_id("ports")
        .icon(tauri::include_image!("icons/tray.png"))
        .tooltip("PortBar")
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "quit" => app.exit(0),
            action @ ("show" | "settings" | "watch" | "refresh") => {
                if let Err(e) = show(app, action) {
                    eprintln!("Tray action failed: {e}");
                }
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                let app = tray.app_handle();
                if let Some(w) = app.get_webview_window("main") {
                    if w.is_visible().unwrap_or(false) && w.is_focused().unwrap_or(false) {
                        let _ = w.hide();
                        return;
                    }
                }
                let _ = show(app, "show");
            }
        })
        .build(app)?;
    Ok(())
}

fn main() {
    use tauri_plugin_window_state::{Builder, StateFlags};
    tauri::Builder::default()
        .plugin(
            Builder::default()
                .with_state_flags(StateFlags::SIZE)
                .build(),
        )
        .plugin(tauri_plugin_clipboard_manager::init())
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            setup_tray(app)?;
            #[cfg(target_os = "macos")]
            app.set_activation_policy(tauri::ActivationPolicy::Accessory);
            Ok(())
        })
        .on_window_event(|window, event| {
            if let WindowEvent::CloseRequested { api, .. } = event {
                // Linux desktops may not have a tray host. Keep the taskbar entry available.
                #[cfg(target_os = "linux")]
                let result = window.minimize();
                #[cfg(any(windows, target_os = "macos"))]
                let result = window.hide();
                if result.is_ok() {
                    api.prevent_close();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            scan,
            terminate,
            stop_container,
            copy_port,
            open_port,
            notify_ports,
            notify_update,
            restart,
            tray_icon,
            legacy_preferences,
            updates::version,
            updates::check_update,
            updates::open_release,
            updates::brew_available,
            updates::upgrade,
            quit
        ])
        .run(tauri::generate_context!())
        .expect("Could not launch PortBar");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn badge_accepts_only_complete_bounded_rgba_images() {
        let image = badge_image(vec![0; 72 * 44 * 4]).unwrap();
        assert_eq!((image.width(), image.height()), (72, 44));
        for size in [0, 44 * 4 + 1, 257 * 44 * 4] {
            assert!(badge_image(vec![0; size]).is_err());
        }
    }

    #[test]
    fn menu_bar_title_preserves_the_symbol_across_watch_updates() {
        assert_eq!(tray_title("", Some(23)).unwrap(), "23");
        assert_eq!(tray_title("⚡", Some(23)).unwrap(), "⚡ 23");
        assert_eq!(tray_title("PB", None).unwrap(), "PB");
        assert_eq!(tray_title("", None).unwrap(), "");
        assert!(tray_title("a\nb", None).is_err());
        assert!(tray_title("too long!", None).is_err());
    }
}
