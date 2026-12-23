// 本项目由 fileterm 二开而来
#[tauri::command]
pub async fn app_get_gist_sync_config(app: AppHandle) -> Result<Value, AppError> {
    let _guard = lock_library_after_transfer_hydration(&app).await?;
    crate::services::gist::get_config(&app)
}
#[tauri::command]
pub async fn app_set_gist_sync_config(app: AppHandle, input: Value) -> Result<Value, AppError> {
    let _guard = lock_library_after_transfer_hydration(&app).await?;
    crate::services::gist::save_config(&app, input)
}
#[tauri::command]
pub async fn app_test_gist_sync(app: AppHandle) -> Result<Value, AppError> {
    let _guard = lock_library_after_transfer_hydration(&app).await?;
    crate::services::gist::test_connection(&app).await
}
#[tauri::command]
pub async fn app_upload_gist_sync(app: AppHandle) -> Result<Value, AppError> {
    let _guard = lock_library_after_transfer_hydration(&app).await?;
    crate::services::gist::upload(&app).await
}
#[tauri::command]
pub async fn app_download_gist_sync(app: AppHandle, mode: Option<String>) -> Result<Value, AppError> {
    let _guard = lock_library_after_transfer_hydration(&app).await?;
    let result = crate::services::gist::download(&app, mode.as_deref()).await?;
    if let Ok(snapshot) = get_workspace_snapshot_unlocked(app.clone()).await {
        let _ = app.emit("workspace:snapshot", snapshot);
    }
    Ok(result)
}
