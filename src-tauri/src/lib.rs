#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        // System text-to-speech, so the games can talk on every platform (including Android).
        .plugin(tauri_plugin_tts::init())
        .run(tauri::generate_context!())
        .expect("error while running FREE MINI GAMES");
}
