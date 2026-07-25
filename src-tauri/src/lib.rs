mod local_server;
mod overlay_manager;

use tauri::Manager;

#[tauri::command]
fn get_overlay_token(app: tauri::AppHandle) -> Result<String, String> {
    let dir = app.path().app_data_dir().map_err(|e| e.to_string())?;
    Ok(local_server::overlay_token(&dir))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .setup(|app| {
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let dir = handle
                    .path()
                    .app_data_dir()
                    .expect("app data dir");
                let token = local_server::overlay_token(&dir);
                local_server::start(dir, token).await;
            });
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            get_overlay_token,
            overlay_manager::overlay_list_builtin,
            overlay_manager::overlay_list_custom,
            overlay_manager::overlay_add_custom,
            overlay_manager::overlay_remove_custom,
            overlay_manager::alerts_broadcast_to_overlay,
            overlay_manager::overlay_publish_data,
            overlay_manager::overlay_list_data_keys,
            overlay_manager::overlay_preview_template,
            overlay_manager::overlay_create_from_template,
            overlay_manager::overlay_get_template_params,
            overlay_manager::overlay_update_template,
            overlay_manager::overlay_preview_canvas,
            overlay_manager::overlay_create_from_canvas,
            overlay_manager::overlay_get_canvas_params,
            overlay_manager::overlay_update_canvas,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
