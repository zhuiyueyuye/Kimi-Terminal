//! 本项目由 fileterm 二开而来。
use super::*;
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::TcpListener,
};

async fn server(
    replies: Vec<(u16, Value)>,
) -> (GistClient, tokio::task::JoinHandle<Vec<(String, Value)>>) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let client = GistClient::test(format!("http://{}", listener.local_addr().unwrap()));
    let task = tokio::spawn(async move {
        let mut requests = Vec::new();
        for (status, reply) in replies {
            let (mut stream, _) = listener.accept().await.unwrap();
            let mut header = Vec::new();
            while !header.ends_with(b"\r\n\r\n") {
                let mut byte = [0];
                stream.read_exact(&mut byte).await.unwrap();
                header.push(byte[0]);
            }
            let header = String::from_utf8(header).unwrap();
            let len: usize = header
                .lines()
                .find_map(|line| {
                    line.to_lowercase()
                        .strip_prefix("content-length:")
                        .map(|v| v.trim().parse().unwrap())
                })
                .unwrap_or(0);
            let mut body = vec![0; len];
            stream.read_exact(&mut body).await.unwrap();
            requests.push((
                header,
                if body.is_empty() {
                    Value::Null
                } else {
                    serde_json::from_slice(&body).unwrap()
                },
            ));
            let reply = serde_json::to_string(&reply).unwrap();
            let response = format!("HTTP/1.1 {status} Test\r\nContent-Length: {}\r\nContent-Type: application/json\r\nConnection: close\r\n\r\n{reply}", reply.len());
            stream.write_all(response.as_bytes()).await.unwrap();
        }
        requests
    });
    (client, task)
}

#[tokio::test]
async fn creates_secret_gist_and_updates_only_named_file() {
    let (client, server) = server(vec![
        (201, json!({"id":"abc123"})),
        (200, json!({"public":false})),
        (200, json!({"id":"abc123"})),
    ])
    .await;
    client.upload("", "ciphertext").await.unwrap();
    client.upload("abc123", "new-ciphertext").await.unwrap();
    let requests = server.await.unwrap();
    assert!(requests[0].0.starts_with("POST /gists "));
    assert!(requests[0]
        .0
        .to_lowercase()
        .contains("authorization: bearer test-token"));
    assert_eq!(requests[0].1["public"], false);
    assert!(requests[2].0.starts_with("PATCH /gists/abc123 "));
    assert_eq!(requests[2].1["files"].as_object().unwrap().len(), 1);
    assert_eq!(
        requests[2].1["files"][FILE_NAME]["content"],
        "new-ciphertext"
    );
}

#[tokio::test]
async fn rejects_public_gists_auth_failures_and_missing_file() {
    let (client, server) = server(vec![
        (200, json!({"public":true})),
        (401, json!({"message":"secret response"})),
        (200, json!({"files":{}})),
    ])
    .await;
    assert!(client
        .upload("abc123", "secret")
        .await
        .unwrap_err()
        .to_string()
        .contains("Secret Gist"));
    let failure = client.get("abc123").await.unwrap_err().to_string();
    assert!(failure.contains("401"));
    assert!(!failure.contains("test-token"));
    assert!(!failure.contains("secret response"));
    assert!(client.download("abc123").await.is_err());
    assert_eq!(server.await.unwrap().len(), 3);
}

#[tokio::test]
async fn reads_content_and_rejects_truncated_untrusted_origin() {
    let (client, server) = server(vec![
        (200,json!({"files":{FILE_NAME:{"content":"complete", "truncated":false}}})),
        (200,json!({"files":{FILE_NAME:{"content":"partial", "truncated":true, "raw_url":"http://127.0.0.1/secret"}}}))
    ]).await;
    assert_eq!(client.download("abc123").await.unwrap(), b"complete");
    assert!(client.download("abc123").await.is_err());
    server.await.unwrap();
    assert!(
        transport::validated_raw_url("https://gist.githubusercontent.com/user/abc/raw/config")
            .is_ok()
    );
    assert!(
        transport::validated_raw_url("https://gist.githubusercontent.com.evil.test/file").is_err()
    );
}

#[test]
fn validates_ids_and_encrypts_local_gist_credentials() {
    assert_eq!(
        normalize_id("https://gist.github.com/user/abc123/").unwrap(),
        "abc123"
    );
    assert!(normalize_id("../abc123").is_err());
    assert!(normalize_id("https://example.com/abc123").is_err());
    let config = Config {
        gist_id: "abc123".into(),
        token: Some("private-test-token".into()),
        ..Default::default()
    };
    assert!(!public_config(&config)
        .to_string()
        .contains("private-test-token"));
    let directory =
        std::env::temp_dir().join(format!("fileterm-gist-test-{}", uuid::Uuid::new_v4()));
    fs::create_dir_all(&directory).unwrap();
    let path = directory.join("gist-sync.json");
    write_config_at(&path, &config).unwrap();
    let bytes = fs::read_to_string(&path).unwrap();
    assert!(!bytes.contains("private-test-token"));
    assert!(!bytes.contains("abc123"));
    let loaded = read_config_at(&path).unwrap();
    assert_eq!(loaded.gist_id, "abc123");
    assert_eq!(loaded.token.as_deref(), Some("private-test-token"));
    assert_eq!(
        &*sync_password(&loaded).unwrap(),
        &*sync_password(&config).unwrap()
    );
    let saved: Config = serde_json::from_str(&bytes).unwrap();
    let token = crate::services::secret_crypto::decrypt_or_migrate(
        &directory,
        "gist/token",
        saved.token.as_deref().unwrap(),
    )
    .unwrap()
    .0;
    assert_eq!(token, "private-test-token");
    let gist_id =
        crate::services::secret_crypto::decrypt_or_migrate(&directory, "gist/id", &saved.gist_id)
            .unwrap()
            .0;
    assert_eq!(gist_id, "abc123");
    fs::remove_dir_all(directory).unwrap();
}

#[test]
fn missing_token_blocks_sync_key_derivation() {
    let config = Config {
        gist_id: "abc123".into(),
        ..Default::default()
    };
    assert!(sync_password(&config).is_err());
}

#[test]
fn encrypted_settings_round_trip_and_wrong_password_rejection() {
    let settings =
        json!({"keyboardShortcuts":{"tab1":"Alt+Q"},"closeBehavior":"hide","locale":"zhCN"});
    let (bytes, _) = backup_crypto::encrypt_configuration(
        vec![],
        vec![],
        Some(settings.clone()),
        "BackupPassword123",
        "2026-12-07T00:00:00Z",
    )
    .unwrap();
    assert!(!String::from_utf8_lossy(&bytes).contains("Alt+Q"));
    let decoded = backup_crypto::decode_bundle(&bytes, Some("BackupPassword123")).unwrap();
    assert_eq!(decoded.configuration, Some(settings));
    assert!(backup_crypto::decode_bundle(&bytes, Some("WrongPassword123")).is_err());
}

#[test]
fn sync_never_imports_machine_paths_security_or_legacy_external_features() {
    let input = import_preferences(&json!({"locale":"zhCN", "localTerminalShells":{"win32":"remote.exe"}, "mcpAgent":{"enabled":true}, "autoCheckUpdates":true})).unwrap();
    assert_eq!(input.locale.as_deref(), Some("zhCN"));
    assert!(input.local_terminal_shells.is_none());
    assert!(input.mcp_agent.is_none());
    assert!(input.auto_check_updates.is_none());
    assert!(import_preferences(&json!({"keyboardShortcuts":[]})).is_err());
}
