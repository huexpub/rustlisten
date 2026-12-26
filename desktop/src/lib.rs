use tauri::{Manager, WebviewUrl, WebviewWindowBuilder};
use tracing_subscriber::EnvFilter;

#[tauri::command]
fn win_start_dragging(#[allow(unused_variables)] window: tauri::Window) -> Result<(), String> {
    #[cfg(desktop)]
    {
        window.start_dragging().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn win_minimize(#[allow(unused_variables)] window: tauri::Window) -> Result<(), String> {
    #[cfg(desktop)]
    {
        window.minimize().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[tauri::command]
fn win_toggle_maximize(#[allow(unused_variables)] window: tauri::Window) -> Result<bool, String> {
    #[cfg(desktop)]
    {
        let is_max = window.is_maximized().map_err(|e| e.to_string())?;
        if is_max {
            window.unmaximize().map_err(|e| e.to_string())?;
            return Ok(false);
        } else {
            window.maximize().map_err(|e| e.to_string())?;
            return Ok(true);
        }
    }
    #[cfg(not(desktop))]
    Ok(false)
}

#[tauri::command]
fn win_close(#[allow(unused_variables)] window: tauri::Window) -> Result<(), String> {
    #[cfg(desktop)]
    {
        window.close().map_err(|e| e.to_string())?;
    }
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let _ = tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| EnvFilter::new("rustlisten_server=info,rustlisten_desktop=info")),
        )
        .try_init();

    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![
            win_start_dragging,
            win_minimize,
            win_toggle_maximize,
            win_close
        ])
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

            let is_desktop = cfg!(desktop);
            let init_script = format!(
                "window.__RUSTLISTEN_API_BASE__ = {}; window.__RUSTLISTEN_DESKTOP__ = {};",
                serde_json::to_string(&api_base).unwrap_or_else(|_| "\"\"".into()),
                is_desktop
            );

            let builder =
                WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
                    .initialization_script(&init_script);

            #[cfg(desktop)]
            let builder = builder
                .title("RustListen")
                .inner_size(1180.0, 760.0)
                .min_inner_size(820.0, 560.0)
                .decorations(false)
                .center();

            builder.build()?;

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running RustListen application");
}
