#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let builder = tauri::Builder::default()
        // System text-to-speech, so the games can talk on every platform (including Android).
        .plugin(tauri_plugin_tts::init())
        // Opens the new APK download in the browser on Android.
        .plugin(tauri_plugin_opener::init());

    // Auto-update on Windows, macOS and Linux.
    #[cfg(desktop)]
    let builder = builder
        .plugin(tauri_plugin_updater::Builder::new().build())
        .plugin(tauri_plugin_process::init());

    builder
        .run(tauri::generate_context!())
        .expect("error while running FREE MINI GAMES");
}
