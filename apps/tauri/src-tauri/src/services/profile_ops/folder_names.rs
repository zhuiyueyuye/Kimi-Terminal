// 本项目由 fileterm 二开而来
// `group` identifies folders by name, so names must be unique across the library.
fn validate_folder_name(folders: &[Value], name: &str, exclude_id: Option<&str>) -> Result<String, AppError> {
    let name = name.trim();
    if name.is_empty() {
        return Err(AppError::Command("文件夹名称不能为空 / Folder name is required".to_string()));
    }
    if folders.iter().any(|folder| {
        folder.get("id").and_then(Value::as_str) != exclude_id
            && folder.get("name").and_then(Value::as_str)
                .is_some_and(|value| value.trim().to_lowercase() == name.to_lowercase())
    }) {
        return Err(AppError::Command(format!("已存在同名文件夹：{name} / Folder name already exists")));
    }
    Ok(name.to_string())
}

/// Keep every folder ID and child reference when disambiguating old/imported names.
fn repair_folder_names(profiles: &mut [Value], folders: &mut [Value]) -> bool {
    let mut reserved: std::collections::HashSet<String> = folders.iter()
        .filter_map(|folder| folder.get("name").and_then(Value::as_str))
        .map(|name| name.trim().to_lowercase()).collect();
    let mut seen = std::collections::HashSet::new();
    let mut dirty = false;
    for folder in folders {
        let old = folder.get("name").and_then(Value::as_str).unwrap_or_default().to_string();
        let base = if old.trim().is_empty() { "Folder" } else { old.trim() };
        let mut name = base.to_string();
        if !seen.insert(name.to_lowercase()) {
            let mut number = 2;
            while reserved.contains(&format!("{base} ({number})").to_lowercase()) { number += 1; }
            name = format!("{base} ({number})");
            seen.insert(name.to_lowercase());
        }
        reserved.insert(name.to_lowercase());
        if name != old {
            let id = folder.get("id").and_then(Value::as_str).map(str::to_owned);
            folder["name"] = Value::String(name.clone());
            for profile in profiles.iter_mut() {
                if id.is_some() && profile.get("parentId").and_then(Value::as_str) == id.as_deref() {
                    profile["group"] = Value::String(name.clone());
                }
            }
            dirty = true;
        }
    }
    dirty
}

#[cfg(test)]
mod folder_name_tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn validates_create_and_rename_without_rejecting_same_folder() {
        let folders = vec![json!({"id":"f1","name":"Prod"}), json!({"id":"f2","name":"Test"})];
        assert!(validate_folder_name(&folders, " prod ", None).is_err());
        assert!(validate_folder_name(&folders, "PROD", Some("f2")).is_err());
        assert_eq!(validate_folder_name(&folders, " Prod ", Some("f1")).unwrap(), "Prod");
        assert!(validate_folder_name(&folders, "  ", None).is_err());
    }

    #[test]
    fn repair_preserves_all_folders_and_profile_membership_and_is_idempotent() {
        let mut folders = vec![json!({"id":"f1","name":"213"}), json!({"id":"f2","name":"213"}), json!({"id":"f3","name":"213 (2)","parentId":"f2"})];
        let mut profiles = vec![json!({"id":"p1","group":"213","parentId":"f1"}), json!({"id":"p2","group":"213","parentId":"f2"})];
        assert!(repair_folder_names(&mut profiles, &mut folders));
        assert_eq!(folders[1]["name"], "213 (3)");
        assert_eq!(folders[2]["parentId"], "f2");
        assert_eq!(profiles[1]["group"], "213 (3)");
        assert!(!heal_profiles(&mut profiles, &folders));
        assert_eq!(profiles[0]["parentId"], "f1");
        assert_eq!(profiles[1]["parentId"], "f2");
        assert!(!repair_folder_names(&mut profiles, &mut folders));
    }
}
