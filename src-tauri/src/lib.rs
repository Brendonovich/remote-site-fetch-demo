use tauri::{async_runtime, Url, WebviewUrl, WebviewWindow};

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_http::init())
        .setup(|app| {
            let app = app.handle().clone();
            async_runtime::spawn(async move {
                WebviewWindow::builder(
                    &app,
                    "main",
                    WebviewUrl::External(Url::parse("https://opencode.ai").unwrap()),
                )
                .inner_size(800.0, 600.0)
                .initialization_script(include_str!(
                    "../../tauri-fetch-polyfill/dist/index.iife.js"
                ))
                .build()?;

                Ok::<(), tauri::Error>(())
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
