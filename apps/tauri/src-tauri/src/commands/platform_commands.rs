// Platform, architecture, clipboard, and local diagnostics commands.
#[tauri::command]
pub fn app_get_platform() -> String {
    std::env::consts::OS.to_string()
}

// This is a conservative visual policy, not a probe of the compositor's
// actual corner radius. X11 (including remote desktops) may lack alpha
// compositing, and non-GNOME desktops use their own window themes.
fn resolve_linux_window_corner_style(desktop: &str, session_type: &str) -> &'static str {
    let desktops: Vec<_> = desktop
        .split(':')
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_ascii_lowercase)
        .collect();
    if session_type.trim().eq_ignore_ascii_case("wayland")
        && desktops.iter().any(|value| value == "gnome")
        && desktops
            .iter()
            .all(|value| matches!(value.as_str(), "gnome" | "ubuntu" | "pop"))
    {
        "rounded"
    } else {
        "square"
    }
}

#[tauri::command]
pub fn app_get_linux_window_corner_style() -> &'static str {
    if !cfg!(target_os = "linux") {
        return "square";
    }
    let desktop = std::env::var("XDG_CURRENT_DESKTOP")
        .ok()
        .filter(|value| !value.trim().is_empty())
        .or_else(|| std::env::var("XDG_SESSION_DESKTOP").ok())
        .unwrap_or_default();
    let session_type = std::env::var("XDG_SESSION_TYPE").unwrap_or_default();
    resolve_linux_window_corner_style(&desktop, &session_type)
}

fn canonical_arch(arch: &str) -> String {
    match arch {
        "aarch64" => "arm64".to_string(),
        "x86_64" => "x64".to_string(),
        other => other.to_string(),
    }
}

#[tauri::command]
pub fn app_get_arch() -> String {
    canonical_arch(std::env::consts::ARCH)
}

#[tauri::command]
pub fn app_get_runtime_version() -> String {
    tauri::VERSION.to_string()
}

#[tauri::command]
pub fn app_read_clipboard_text() -> Result<String, AppError> {
    let mut clipboard =
        arboard::Clipboard::new().map_err(|error| AppError::Clipboard(error.to_string()))?;
    clipboard
        .get_text()
        .map_err(|error| AppError::Clipboard(error.to_string()))
}

#[tauri::command]
pub fn app_write_clipboard_text(text: String) -> Result<(), AppError> {
    let mut clipboard =
        arboard::Clipboard::new().map_err(|error| AppError::Clipboard(error.to_string()))?;
    clipboard
        .set_text(text)
        .map_err(|error| AppError::Clipboard(error.to_string()))
}

#[tauri::command]
pub async fn app_open_external_url(app: AppHandle, url: String) -> Result<(), AppError> {
    let parsed = validate_external_url(&url)?;
    crate::services::external_links::open_url(&app, parsed.as_str()).await
}

fn validate_external_url(url: &str) -> Result<url::Url, AppError> {
    crate::services::external_links::validate_url(url)
}

#[tauri::command]
pub fn app_open_logs_directory(app: AppHandle) -> Result<(), AppError> {
    let log_directory = crate::storage::logs_directory(&app)?;
    std::fs::create_dir_all(&log_directory)
        .map_err(|error| AppError::Storage(error.to_string()))?;
    open::that(log_directory).map_err(|error| AppError::Command(error.to_string()))
}

/// Write a bounded renderer-side diagnostic into the same local app log as
/// backend session events. This is intentionally limited to the supported levels
/// understood by the structured logger so a stale or malformed WebView cannot
/// create an unparseable log stream. The logger performs the final secret
/// redaction and one-line/size bounding.
#[tauri::command]
pub fn app_write_diagnostic_log(
    app: AppHandle,
    level: String,
    scope: String,
    message: String,
) -> Result<(), AppError> {
    let level = crate::services::logging::LogLevel::parse(&level).ok_or_else(|| {
        AppError::Command("诊断日志级别无效，仅支持 TRACE/DEBUG/INFO/WARN/ERROR".to_string())
    })?;
    if scope.trim().is_empty() {
        return Err(AppError::Command("诊断日志 scope 不能为空".to_string()));
    }
    let message = if scope == "renderer:performance" {
        crate::services::workspace::augment_renderer_health(
            &app.state::<crate::services::workspace::WorkspaceState>(),
            &message,
        )
        .unwrap_or(message)
    } else {
        message
    };
    crate::services::logging::write_level(&app, level, &scope, message);
    Ok(())
}

pub use crate::services::serial_ports::SerialPortSnapshot as SerialPortListItem;

#[tauri::command]
pub async fn app_list_serial_ports() -> Result<Vec<SerialPortListItem>, AppError> {
    crate::services::serial_ports::list()
        .await
        .map_err(AppError::Command)
}
