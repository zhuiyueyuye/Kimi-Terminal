//! 本项目由 fileterm 二开而来。
//! Explicit, encrypted configuration synchronization with GitHub Gist.
use crate::{
    services::{backup_crypto, profile_ops, ssh_keys, webdav},
    AppError,
};
use reqwest::{Client, Method};
use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{fs, path::Path, time::Duration};
use tauri::AppHandle;
use zeroize::Zeroizing;

mod transport;
use transport::GistClient;
#[cfg(test)]
mod tests;

const FILE_NAME: &str = "fileterm-config.encrypted.json";
const MAX_BYTES: usize = 8 * 1024 * 1024;

#[derive(Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
struct Config {
    gist_id: String,
    token: Option<String>,
    last_synced_at: Option<String>,
}

fn error(message: impl Into<String>) -> AppError {
    AppError::Command(message.into())
}

fn normalize_id(value: &str) -> Result<String, AppError> {
    let value = value.trim();
    let id = if value.starts_with("https://gist.github.com/") {
        let url = url::Url::parse(value).map_err(|_| error("Gist URL 无效"))?;
        url.path()
            .trim_end_matches('/')
            .rsplit('/')
            .next()
            .unwrap_or("")
            .to_string()
    } else {
        value.to_string()
    };
    if !id.is_empty()
        && (id.len() < 5 || id.len() > 64 || !id.chars().all(|c| c.is_ascii_hexdigit()))
    {
        return Err(error("请输入 GitHub Gist ID 或 Gist 页面地址"));
    }
    Ok(id)
}

fn read_config(app: &AppHandle) -> Result<Config, AppError> {
    let path = crate::storage::workspace_file(app, "gist-sync.json")?;
    read_config_at(&path)
}

fn read_config_at(path: &Path) -> Result<Config, AppError> {
    let mut config: Config = if path.exists() {
        serde_json::from_slice(&fs::read(path).map_err(|e| error(e.to_string()))?)
            .map_err(|e| error(e.to_string()))?
    } else {
        Config::default()
    };
    let (gist_id, gist_id_migrated) = crate::services::secret_crypto::decrypt_or_migrate(
        path.parent().unwrap(),
        "gist/id",
        &config.gist_id,
    )?;
    config.gist_id = normalize_id(&gist_id)?;
    if let Some(token) = &mut config.token {
        *token = crate::services::secret_crypto::decrypt_or_migrate(
            path.parent().unwrap(),
            "gist/token",
            token,
        )?
        .0;
    }
    if gist_id_migrated && !config.gist_id.is_empty() {
        write_config_at(path, &config)?;
    }
    Ok(config)
}

fn write_config_at(path: &Path, config: &Config) -> Result<(), AppError> {
    let mut encrypted = config.clone();
    if !encrypted.gist_id.is_empty() {
        encrypted.gist_id = crate::services::secret_crypto::encrypt(
            path.parent().unwrap(),
            "gist/id",
            &encrypted.gist_id,
        )?;
    }
    if let Some(token) = &mut encrypted.token {
        *token =
            crate::services::secret_crypto::encrypt(path.parent().unwrap(), "gist/token", token)?;
    }
    let bytes = serde_json::to_vec_pretty(&encrypted).map_err(|e| error(e.to_string()))?;
    let temporary = path.with_file_name(format!(".gist-sync-{}.tmp", uuid::Uuid::new_v4()));
    crate::storage::write_restricted_file(&temporary, &bytes)?;
    let result = crate::storage::replace_file_atomically(&temporary, path);
    if result.is_err() {
        let _ = fs::remove_file(temporary);
    }
    result
}

fn write_config(app: &AppHandle, config: &Config) -> Result<(), AppError> {
    write_config_at(
        &crate::storage::workspace_file(app, "gist-sync.json")?,
        config,
    )
}

fn public_config(config: &Config) -> Value {
    json!({"gistId":config.gist_id, "hasToken":config.token.as_ref().is_some_and(|token| !token.is_empty()), "lastSyncedAt":config.last_synced_at})
}

/// Gist sync uses the encrypted GitHub token plus Gist ID as the stable
/// cross-device bundle key. No user-managed synchronization password is stored.
fn sync_password(config: &Config) -> Result<Zeroizing<String>, AppError> {
    let token = config
        .token
        .as_deref()
        .filter(|value| !value.is_empty())
        .ok_or_else(|| error("请先填写 GitHub Token"))?;
    let mut digest = Sha256::new();
    digest.update(b"kimi-terminal-gist-sync-v1\0");
    digest.update(token.as_bytes());
    digest.update(b"\0");
    digest.update(config.gist_id.as_bytes());
    Ok(Zeroizing::new(format!(
        "KimiTerminal{:x}",
        digest.finalize()
    )))
}

pub fn get_config(app: &AppHandle) -> Result<Value, AppError> {
    Ok(public_config(&read_config(app)?))
}

pub fn save_config(app: &AppHandle, input: Value) -> Result<Value, AppError> {
    let mut config = read_config(app)?;
    let id = normalize_id(
        input
            .get("gistId")
            .and_then(Value::as_str)
            .unwrap_or(&config.gist_id),
    )?;
    if id != config.gist_id {
        config.last_synced_at = None;
    }
    config.gist_id = id;
    if let Some(token) = input.get("token").and_then(Value::as_str) {
        let token = token.trim();
        if token.len() > 4096 || token.chars().any(char::is_whitespace) {
            return Err(error("GitHub Token 格式无效"));
        }
        config.token = (!token.is_empty()).then(|| token.to_string());
    }
    write_config(app, &config)?;
    Ok(public_config(&config))
}

pub async fn test_connection(app: &AppHandle) -> Result<Value, AppError> {
    let config = read_config(app)?;
    let client = GistClient::new(&config)?;
    if config.gist_id.is_empty() {
        client
            .request(Method::GET, "/gists?per_page=1", None)
            .await?;
    } else {
        client.get(&config.gist_id).await?;
    }
    Ok(
        json!({"message":"GitHub Gist 连接成功 / Connection successful", "config":public_config(&config)}),
    )
}

pub async fn upload(app: &AppHandle) -> Result<Value, AppError> {
    let mut config = read_config(app)?;
    let client = GistClient::new(&config)?;
    let password = sync_password(&config)?;
    let (profiles, _) = profile_ops::read_and_heal_profiles(app)?;
    let keys = ssh_keys::export_for_backup(app)?;
    webdav::validate_profile_key_references(&profiles, &keys)?;
    // Only portable UI settings are synced. Tokens, runtime state, security
    // passwords and machine-specific executable paths never enter this object.
    let preferences = crate::commands::app_get_ui_preferences(app.clone())?;
    let config_value = json!({
        "theme":preferences.theme, "locale":preferences.locale,
        "themeConfig":preferences.theme_config, "customThemes":preferences.custom_themes,
        "terminalFontWeight":preferences.terminal_font_weight,
        "closeBehavior":preferences.close_behavior, "keyboardShortcuts":preferences.keyboard_shortcuts,
        "tabBarLayout":preferences.tab_bar_layout, "compactTabBar":preferences.compact_tab_bar,
        "connectionDefaults":preferences.connection_defaults,
        "overviewShowStats":preferences.overview_show_stats, "overviewShowRecent":preferences.overview_show_recent,
        "overviewShowAllConnections":preferences.overview_show_all_connections,
        "overviewShowQuickActions":preferences.overview_show_quick_actions,
        "overviewSectionOrder":preferences.overview_section_order
    });
    let (bytes, _) = backup_crypto::encrypt_configuration(
        profiles,
        keys,
        Some(config_value),
        &password,
        &webdav::export_timestamp(),
    )
    .map_err(|e| error(e.to_string()))?;
    if bytes.len() > MAX_BYTES {
        return Err(error("Gist 配置包超过 8 MB 限制"));
    }
    let content = String::from_utf8(bytes).map_err(|e| error(e.to_string()))?;
    let gist = client.upload(&config.gist_id, &content).await?;
    config.gist_id = normalize_id(
        gist.get("id")
            .and_then(Value::as_str)
            .ok_or_else(|| error("GitHub 未返回 Gist ID"))?,
    )?;
    if config.gist_id.is_empty() {
        return Err(error("GitHub 返回了空 Gist ID"));
    }
    config.last_synced_at = Some(webdav::export_timestamp());
    write_config(app, &config)?;
    Ok(
        json!({"message":"配置已加密上传 / Encrypted configuration uploaded", "config":public_config(&config)}),
    )
}

pub async fn download(app: &AppHandle, mode: Option<&str>) -> Result<Value, AppError> {
    let mode = webdav::parse_download_mode(mode)?;
    let mut config = read_config(app)?;
    if config.gist_id.is_empty() {
        return Err(error("请先填写 Gist ID"));
    }
    let client = GistClient::new(&config)?;
    let bytes = client.download(&config.gist_id).await?;
    if !backup_crypto::requires_password(&bytes).map_err(|e| error(e.to_string()))? {
        return Err(error("仅接受 Kimi Terminal 加密配置包"));
    }
    let password = sync_password(&config)?;
    let decoded =
        backup_crypto::decode_bundle(&bytes, Some(&password)).map_err(|e| error(e.to_string()))?;
    // Deserialize settings before changing any connection or key data.
    let preferences = decoded
        .configuration
        .as_ref()
        .map(import_preferences)
        .transpose()
        .map_err(|e| error(format!("Gist 界面配置无效: {e}")))?;
    let summary = webdav::import_bundle(app, &bytes, Some(&password), mode)?;
    if let Some(preferences) = preferences {
        crate::commands::app_set_ui_preferences(app.clone(), preferences)?;
    }
    config.last_synced_at = Some(webdav::export_timestamp());
    write_config(app, &config)?;
    Ok(
        json!({"message":format!("配置已恢复 / Configuration restored (新增 {}，更新 {})", summary.imported, summary.updated), "config":public_config(&config)}),
    )
}

fn import_preferences(
    value: &Value,
) -> Result<crate::commands::UiPreferencesInput, serde_json::Error> {
    let mut value = value.clone();
    if let Some(object) = value.as_object_mut() {
        object.retain(|key, _| {
            matches!(
                key.as_str(),
                "theme"
                    | "locale"
                    | "themeConfig"
                    | "customThemes"
                    | "terminalFontWeight"
                    | "closeBehavior"
                    | "keyboardShortcuts"
                    | "tabBarLayout"
                    | "compactTabBar"
                    | "connectionDefaults"
                    | "overviewShowStats"
                    | "overviewShowRecent"
                    | "overviewShowAllConnections"
                    | "overviewShowQuickActions"
                    | "overviewSectionOrder"
            )
        });
    }
    serde_json::from_value(value)
}
