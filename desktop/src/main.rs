#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};
use tracing_subscriber::EnvFilter;

fn main() {
    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("rustlisten_server=info,rustlisten_desktop=info")),
        )
        .init();

    tauri::Builder::default()
        .setup(|app| {
            let data_dir = app
                .path()
                .app_data_dir()
                .unwrap_or_else(|_| std::path::PathBuf::from("./data"));
            let db_path = data_dir.join("rustlisten.db");

            let addr = tauri::async_runtime::block_on(async move {
                rustlisten_server::spawn_embedded_api(db_path).await
            })
            .map_err(|e| std::io::Error::new(std::io::ErrorKind::Other, e.to_string()))?;

            let api_base = format!("http://{addr}");
            tracing::info!("Embedded RustListen API running at {api_base}");

            let init_script = format!(
                "window.__RUSTLISTEN_API_BASE__ = {};",
                serde_json::to_string(&api_base).unwrap_or_else(|_| "\"\"".into())
            );

            WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
                .title("RustListen")
                .inner_size(1180.0, 760.0)
                .min_inner_size(820.0, 560.0)
                .center()
                .initialization_script(&init_script)
                .build()?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running RustListen desktop application");
}
