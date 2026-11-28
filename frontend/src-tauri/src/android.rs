// Android entry point for the original OpenJarvis Tauri frontend.
// Desktop-only process management (Ollama, uv, system tray, autostart and
// desktop shortcuts) is intentionally not started on Android.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .plugin(tauri_plugin_dialog::init())
        .run(tauri::generate_context!())
        .expect("error while running OpenJarvis on Android");
}
