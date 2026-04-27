mod api;
mod audio;
mod commands;
mod hotkey;
mod keychain;

use commands::AppState;
use tauri::Manager;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_store::Builder::new().build())
        .manage(AppState::new())
        .invoke_handler(tauri::generate_handler![
            commands::start_recording,
            commands::stop_and_transcribe,
            commands::load_history,
            commands::save_api_key,
            commands::has_api_key,
            commands::set_parakeet_url,
            commands::set_whisper_url,
        ])
        .setup(|app| {
            let handle = app.handle().clone();
            match hotkey::install(handle) {
                Ok(m) => {
                    // Keep the manager alive for the process lifetime
                    std::mem::forget(m);
                }
                Err(e) => eprintln!("hotkey install failed: {}", e),
            }

            // Apply vibrancy / acrylic blur for Apple-style frameless glass look
            if let Some(win) = app.get_webview_window("main") {
                #[cfg(target_os = "macos")]
                {
                    use tauri_plugin_window_vibrancy::{apply_vibrancy, NSVisualEffectMaterial};
                    let _ = apply_vibrancy(&win, NSVisualEffectMaterial::HudWindow, None, None);
                }
                #[cfg(target_os = "windows")]
                {
                    use tauri_plugin_window_vibrancy::apply_acrylic;
                    let _ = apply_acrylic(&win, Some((20, 20, 30, 200)));
                }
                let _ = win;
            }

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
