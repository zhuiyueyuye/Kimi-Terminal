//! One last-known-good encrypted snapshot, local to this profile. Never
//! duplicate the key. Restore only on explicit approval and under the writer lock.
use super::*;

thread_local! {
    pub(super) static SAVE_NOTICE: std::cell::Cell<Option<fn(bool)>> = const { std::cell::Cell::new(None) };
}

pub(crate) fn set_save_notice(notify: fn(bool)) {
    SAVE_NOTICE.with(|slot| slot.set(Some(notify)));
}

fn atomic_copy(path: &Path, bytes: &[u8]) -> Result<()> {
    use std::io::Write;
    let tmp = path.with_file_name(format!(
        "{}.tmp",
        path.file_name().unwrap().to_string_lossy()
    ));
    let mut options = fs::OpenOptions::new();
    options.create_new(true).write(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    // A previous crash may have left the staging file behind.
    if tmp.is_file() {
        fs::remove_file(&tmp)?;
    }
    let mut file = options.open(&tmp)?;
    file.write_all(bytes)?;
    drop(file);
    fs::rename(tmp, path)?;
    Ok(())
}

pub(super) fn snapshot(path: &Path, encrypted: &str) -> Result<()> {
    atomic_copy(&path.with_extension("json.bak"), encrypted.as_bytes())
}

fn read_backup(path: &Path) -> Result<Vec<u8>> {
    let key: [u8; 32] = fs::read(path.with_file_name("secret.key"))?
        .try_into()
        .map_err(|_| anyhow::anyhow!("invalid profile key"))?;
    let saved = fs::read(path.with_extension("json.bak"))?;
    let config: ConfigFile = serde_json::from_slice(&saved)?;
    let valid = |v: &Secret| v.is_empty() || ConfigStore::try_decrypt(&key, v.as_str()).is_some();
    anyhow::ensure!(
        config
            .credentials
            .iter()
            .all(|v| valid(&v.password) && valid(&v.private_key_inline))
            && config.sessions.iter().all(|s| valid(&s.password)
                && valid(&s.private_key_inline)
                && s.triggers.iter().all(|t| valid(&t.response))),
        "the backup needs its matching secret.key"
    );
    Ok(saved)
}

pub(crate) fn recovery_available(path: &Path) -> bool {
    fs::read(path).is_ok_and(|bytes| serde_json::from_slice::<ConfigFile>(&bytes).is_err())
        && read_backup(path).is_ok()
}

pub(crate) fn recover_snapshot(path: &Path) -> Result<()> {
    let _lock = lock_config(path)?;
    let current = fs::read(path)?;
    anyhow::ensure!(
        serde_json::from_slice::<ConfigFile>(&current).is_err(),
        "configuration is no longer damaged"
    );
    let saved = read_backup(path)?;
    atomic_copy(&path.with_extension("json.corrupt"), &current)?;
    atomic_copy(path, &saved)
}

impl ConfigStore {
    /// An alias is a display name. Forwarded ports on the same host commonly
    /// represent different machines and must be imported independently.
    pub(crate) fn import_connections(
        &mut self,
        entries: impl IntoIterator<Item = Session>,
    ) -> Result<usize> {
        let start = self.cache.sessions.len();
        for entry in entries {
            if self.sessions().iter().any(|s| {
                s.kind == entry.kind
                    && s.port == entry.port
                    && s.host.eq_ignore_ascii_case(&entry.host)
                    && s.user == entry.user
            }) {
                continue;
            }
            // The SSH config and pasted-list parsers only create new sessions.
            let mut session = entry;
            session.id = uuid::Uuid::new_v4().to_string();
            self.upsert(session);
        }
        let added = self.sessions().len() - start;
        if added > 0 {
            if let Err(error) = self.save_inner() {
                self.cache.sessions.truncate(start);
                return Err(error);
            }
        }
        Ok(added)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn make(port: u16) -> Session {
        Session {
            name: format!("server-{port}"),
            host: "test.example".into(),
            user: "ops".into(),
            port,
            password: Secret::new("test-only-value"),
            ..Session::new_empty()
        }
    }

    #[test]
    fn import_by_endpoint_and_rollback() {
        let dir = std::env::temp_dir().join(Uuid::new_v4().to_string());
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("sessions.json");
        let mut store = fixture_store(path.clone(), vec![]);
        assert_eq!(
            store
                .import_connections([make(22), make(2222), make(22)])
                .unwrap(),
            2
        );
        fs::write(&path, "{}").unwrap();
        assert!(store.import_connections([make(2223)]).is_err());
        assert_eq!(store.sessions().len(), 2);
        assert_eq!(fs::read_to_string(path).unwrap(), "{}");
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn recovery_keeps_original_and_checks_key() {
        let dir = std::env::temp_dir().join(Uuid::new_v4().to_string());
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("sessions.json");
        let store = fixture_store(path.clone(), vec![make(22)]);
        let key = dir.join("secret.key");
        fs::write(&key, store.key).unwrap();
        store.save().unwrap();
        let saved = fs::read_to_string(&path).unwrap();
        assert!(!saved.contains("test-only-value"));
        assert!(!recovery_available(&path));
        fs::write(&path, b"{broken").unwrap();
        fs::write(&key, [0; 32]).unwrap();
        assert!(!recovery_available(&path));
        assert!(recover_snapshot(&path).is_err());
        fs::write(&key, store.key).unwrap();
        assert!(recovery_available(&path));
        recover_snapshot(&path).unwrap();
        assert_eq!(fs::read_to_string(&path).unwrap(), saved);
        assert_eq!(
            fs::read_to_string(path.with_extension("json.corrupt")).unwrap(),
            "{broken"
        );
        assert!(recover_snapshot(&path).is_err());
        fs::remove_dir_all(dir).unwrap();
    }
}
