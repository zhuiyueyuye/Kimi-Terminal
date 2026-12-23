//! Windows intranet builds keep runtime files next to the installed executable.
use super::*;

#[cfg(target_os = "windows")]
const MIGRATION_MARKER: &str = "configuration-migrated";

#[derive(Debug)]
pub struct InstallationPaths {
    pub root: PathBuf,
    pub config: PathBuf,
    pub cache: PathBuf,
    pub temporary: PathBuf,
    pub webview: PathBuf,
    pub logs: PathBuf,
}

impl InstallationPaths {
    pub fn for_executable(executable: &Path) -> Result<Self, AppError> {
        let parent = executable
            .parent()
            .filter(|path| path.is_absolute())
            .ok_or_else(|| AppError::Storage("无法确定 Kimi Terminal 安装目录".to_string()))?;
        let root = parent.join("KimiTerminalData");
        let cache = root.join("cache");
        Ok(Self {
            config: root.join("config"),
            temporary: cache.join("temp"),
            webview: cache.join("webview2"),
            logs: root.join("logs"),
            cache,
            root,
        })
    }

    fn prepare(&self) -> Result<(), AppError> {
        for directory in [
            &self.root,
            &self.config,
            &self.cache,
            &self.temporary,
            &self.webview,
            &self.logs,
        ] {
            fs::create_dir_all(directory).map_err(|error| AppError::Storage(format!(
                "无法创建安装目录中的数据文件夹 {}。请将 Kimi Terminal 安装到当前用户可写的目录。{error}", directory.display()
            )))?;
            let probe = directory.join(format!(".write-check-{}", uuid::Uuid::new_v4()));
            write_restricted_file(&probe, b"").map_err(|error| {
                AppError::Storage(format!(
                    "安装目录中的数据文件夹不可写：{}。不会回退到系统临时目录。{error}",
                    directory.display()
                ))
            })?;
            fs::remove_file(probe).map_err(|error| AppError::Storage(error.to_string()))?;
        }
        Ok(())
    }
}

#[cfg(target_os = "windows")]
pub fn paths() -> Result<InstallationPaths, AppError> {
    let executable =
        std::env::current_exe().map_err(|error| AppError::Storage(error.to_string()))?;
    InstallationPaths::for_executable(&executable)
}

/// Call once, before constructing Tauri or starting any background workers.
#[cfg(target_os = "windows")]
pub fn initialize_runtime() -> Result<InstallationPaths, AppError> {
    let paths = paths()?;
    paths.prepare()?;
    // Only this process and its children inherit these values. System/user
    // environment variables are never changed. This also covers updater temps.
    std::env::set_var("TEMP", &paths.temporary);
    std::env::set_var("TMP", &paths.temporary);
    std::env::set_var("WEBVIEW2_USER_DATA_FOLDER", &paths.webview);
    Ok(paths)
}

#[cfg(target_os = "windows")]
pub fn migration_completed() -> Result<bool, AppError> {
    Ok(paths()?.root.join(MIGRATION_MARKER).is_file())
}

#[cfg(target_os = "windows")]
pub fn finish_migration() -> Result<(), AppError> {
    let marker = paths()?.root.join(MIGRATION_MARKER);
    if !marker.is_file() {
        write_restricted_file(
            &marker,
            b"Existing configuration copied; original files retained.\n",
        )?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_runtime_directory_follows_the_selected_install_directory() {
        let directory =
            std::env::temp_dir().join(format!("kimiterminal-install-paths-{}", uuid::Uuid::new_v4()));
        let executable = directory.join("自定义 安装目录").join("kimiterminal.exe");
        let paths = InstallationPaths::for_executable(&executable).unwrap();
        paths.prepare().unwrap();
        for child in [
            &paths.config,
            &paths.cache,
            &paths.temporary,
            &paths.webview,
            &paths.logs,
        ] {
            assert!(child.starts_with(executable.parent().unwrap()));
            assert!(child.is_dir());
            assert_eq!(
                fs::read_dir(child).unwrap().count(),
                if child == &paths.cache { 2 } else { 0 }
            );
        }
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn invalid_install_directory_fails_without_falling_back() {
        assert!(InstallationPaths::for_executable(Path::new("kimiterminal.exe")).is_err());
        let directory =
            std::env::temp_dir().join(format!("kimiterminal-install-blocked-{}", uuid::Uuid::new_v4()));
        fs::create_dir_all(&directory).unwrap();
        fs::write(
            directory.join("KimiTerminalData"),
            b"blocked by an existing file",
        )
        .unwrap();
        let paths = InstallationPaths::for_executable(&directory.join("kimiterminal.exe")).unwrap();
        assert!(paths.prepare().is_err());
        assert_eq!(fs::read_dir(&directory).unwrap().count(), 1);
        fs::remove_dir_all(directory).unwrap();
    }

    #[test]
    fn configuration_migration_preserves_secrets_and_never_overwrites_new_data() {
        let directory = std::env::temp_dir().join(format!(
            "kimiterminal-install-migration-{}",
            uuid::Uuid::new_v4()
        ));
        let paths =
            InstallationPaths::for_executable(&directory.join("installed/kimiterminal.exe")).unwrap();
        paths.prepare().unwrap();
        fs::write(paths.logs.join("startup.log"), b"startup").unwrap();
        let source = directory.join("old-appdata");
        fs::create_dir_all(source.join("ssh-keys")).unwrap();
        for (name, content) in [
            ("profiles.json", "connections"),
            ("ssh-keys/id_test", "test-key"),
        ] {
            fs::write(source.join(name), content).unwrap();
        }
        let ciphertext =
            crate::services::secret_crypto::encrypt(&source, "migration-test", "test-password")
                .unwrap();
        fs::write(source.join("profile-secrets.json"), &ciphertext).unwrap();
        migrate_portable_data_from_source(&paths.config, &source).unwrap();
        let migrated = fs::read_to_string(paths.config.join("profile-secrets.json")).unwrap();
        assert_eq!(
            crate::services::secret_crypto::decrypt(&paths.config, "migration-test", &migrated)
                .unwrap(),
            "test-password"
        );
        assert_eq!(
            fs::read(paths.config.join("ssh-keys/id_test")).unwrap(),
            b"test-key"
        );
        assert!(source.join("profile-secrets.json").exists());
        fs::write(paths.config.join("profiles.json"), b"new connections").unwrap();
        migrate_portable_data_from_source(&paths.config, &source).unwrap();
        assert_eq!(
            fs::read(paths.config.join("profiles.json")).unwrap(),
            b"new connections"
        );
        fs::remove_dir_all(directory).unwrap();
    }
}
