// 本项目由 fileterm 二开而来
pub fn copy_profile(app: &AppHandle, profile_id: &str, requested_name: Option<&str>) -> Result<(), AppError> {
    let (mut profiles, _) = read_and_heal_profiles(app)?;
    let copy = copy_profile_value(&profiles, profile_id, requested_name)?;
    profiles.insert(0, copy);
    // Re-encrypt credentials under the new ID; no secrets cross the renderer boundary.
    persist_profiles(app, &profiles)
}

fn copy_profile_value(
    profiles: &[Value],
    profile_id: &str,
    requested_name: Option<&str>,
) -> Result<Value, AppError> {
    let source = profiles.iter().find(|profile| profile.get("id").and_then(Value::as_str) == Some(profile_id))
        .ok_or_else(|| AppError::Storage("Profile not found".to_string()))?;
    let mut copy = source.clone();
    let name = source.get("name").and_then(Value::as_str).unwrap_or("Connection");
    let copied_name = if let Some(requested_name) = requested_name {
        let requested_name = requested_name.trim();
        if requested_name.is_empty() {
            return Err(AppError::Storage("Connection name is required".to_string()));
        }
        requested_name.to_string()
    } else {
        let mut number = 2;
        loop {
            let candidate = format!("{name} ({number})");
            if !profiles.iter().any(|profile| {
                profile
                    .get("name")
                    .and_then(Value::as_str)
                    .is_some_and(|name| name.to_lowercase() == candidate.to_lowercase())
            }) {
                break candidate;
            }
            number += 1;
        }
    };
    let object = copy.as_object_mut().ok_or_else(|| AppError::Storage("Invalid profile".to_string()))?;
    object.insert("id".to_string(), Value::String(new_id("profile")));
    object.insert("name".to_string(), Value::String(copied_name));
    object.insert("order".to_string(), Value::Number(chrono_now_ms().into()));
    object.remove("lastUsedAt");
    Ok(copy)
}

#[cfg(test)]
mod copy_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn copy_round_trips_encrypted_credentials_without_exposing_them() {
        let source = json!({"id":"p1","name":"Server","type":"ssh","group":"Prod","parentId":"f1","host":"localhost","lastUsedAt":"yesterday","password":"login-secret","passphrase":"key-secret","privateKeyId":"key1","sudoPassword":"sudo-secret","proxy":{"type":"http","password":"proxy-secret"},"jumpHostProfileIds":["jump1"]});
        let copy = copy_profile_value(&[source.clone(), json!({"id":"p2","name":"Server (2)"})], "p1", None).unwrap();
        assert_ne!(copy["id"], source["id"]);
        assert_eq!(copy["name"], "Server (3)");
        assert!(copy.get("lastUsedAt").is_none());
        for key in ["parentId", "group", "privateKeyId", "jumpHostProfileIds"] { assert_eq!(copy[key], source[key]); }
        let directory = std::env::temp_dir().join(format!("fileterm-copy-{}", uuid::Uuid::new_v4()));
        std::fs::create_dir_all(&directory).unwrap();
        let path = directory.join("profile-secrets.json");
        let profiles = vec![source, copy];
        let store = build_profile_secrets(&path, &profiles, None).unwrap();
        let bytes = serde_json::to_vec_pretty(&store).unwrap();
        assert!(!String::from_utf8_lossy(&bytes).contains("login-secret"));
        write_secure_secret_file(&path, &bytes).unwrap();
        let mut public: Vec<Value> = profiles.iter().map(strip_secret_fields_public).collect();
        assert!(public[1].get("password").is_none());
        assert!(public[1]["proxy"].get("password").is_none());
        hydrate_profile_secrets(&path, &mut public).unwrap();
        for key in ["password", "passphrase", "sudoPassword", "proxy"] { assert_eq!(public[1][key], profiles[0][key]); }
        std::fs::remove_dir_all(directory).unwrap();
        assert!(copy_profile_value(&profiles, "missing", None).is_err());
        assert_eq!(copy_profile_value(&profiles, "p1", Some("Named copy")).unwrap()["name"], "Named copy");
    }
}
