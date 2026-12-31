use super::*;
use russh_sftp::protocol::{Attrs, Data, File, Handle, Name, Status};
use tokio::fs;

struct TestServer {
    content: Arc<Vec<u8>>,
    fail_at: Option<u64>,
}

impl russh_sftp::server::Handler for TestServer {
    type Error = StatusCode;

    fn unimplemented(&self) -> StatusCode {
        StatusCode::OpUnsupported
    }

    async fn stat(&mut self, id: u32, _: String) -> Result<Attrs, StatusCode> {
        let mut attrs = FileAttributes::default();
        attrs.permissions = Some(0o100644);
        attrs.size = Some(self.content.len() as u64);
        attrs.mtime = Some(123);
        attrs.atime = Some(123);
        Ok(Attrs { id, attrs })
    }

    async fn open(
        &mut self,
        id: u32,
        handle: String,
        _: OpenFlags,
        _: FileAttributes,
    ) -> Result<Handle, StatusCode> {
        Ok(Handle { id, handle })
    }

    async fn read(
        &mut self,
        id: u32,
        _: String,
        offset: u64,
        len: u32,
    ) -> Result<Data, StatusCode> {
        if self.fail_at == Some(offset) {
            return Err(StatusCode::Failure);
        }
        // Force multiple short replies for every full block.
        let start = offset as usize;
        let end = start + len.min(8192) as usize;
        Ok(Data {
            id,
            data: self.content[start..end].to_vec(),
        })
    }
}

#[tokio::test]
async fn failed_block_never_leaves_a_hole_on_retry() -> Result<()> {
    let dest = std::env::temp_dir().join(Uuid::new_v4().to_string());
    let local = dest.to_str().unwrap();
    let content = Arc::new((0..200_001).map(|i| (i % 251) as u8).collect::<Vec<_>>());
    let part = super::super::partial::path(
        local,
        "host",
        "/file",
        content.len() as u64,
        Some(123),
        true,
    )
    .unwrap();
    fs::write(&dest, b"original").await?;
    let failure = 65536;
    for fail_at in [Some(failure), None] {
        let (client, server) = tokio::io::duplex(1024 * 1024);
        russh_sftp::server::run(
            server,
            TestServer {
                content: content.clone(),
                fail_at,
            },
        )
        .await;
        let raw = RawSftpSession::new(client);
        raw.init().await?;
        let (events, mut received) = mpsc::unbounded_channel();
        let result = download_stream(
            &raw,
            "host",
            "/file",
            local,
            "file",
            "id",
            &events,
            &AtomicBool::new(false),
            true,
        )
        .await;
        if fail_at.is_some() {
            assert!(result.is_err());
            assert_eq!(fs::read(&dest).await?, b"original");
            assert_eq!(fs::read(&part).await?, &content[..failure as usize]);
            // The retry has to wait for that handle like a user would.
            super::super::partial::wait_until_unlocked(&part);
        } else {
            assert!(result?);
            assert!(
                matches!(received.try_recv(), Ok(SessionEvent::SftpTransfer { transferred, .. }) if transferred == failure)
            );
            assert_eq!(fs::read(&dest).await?, *content);
            assert!(!part.exists());
        }
    }
    fs::remove_file(dest).await?;
    Ok(())
}

#[tokio::test]
async fn failed_plain_download_preserves_original_and_cleans_staging() -> Result<()> {
    let folder = std::env::temp_dir().join(Uuid::new_v4().to_string());
    fs::create_dir(&folder).await?;
    let dest = folder.join("report.txt");
    fs::write(&dest, b"original").await?;
    let content = Arc::new(vec![1; 131072]);
    for fail_at in [Some(65536), None] {
        let (client, server) = tokio::io::duplex(1024 * 1024);
        russh_sftp::server::run(
            server,
            TestServer {
                content: content.clone(),
                fail_at,
            },
        )
        .await;
        let raw = RawSftpSession::new(client);
        raw.init().await?;
        let (events, _rows) = mpsc::unbounded_channel();
        let result = download_stream(
            &raw,
            "host",
            "/report.txt",
            dest.to_str().unwrap(),
            "report.txt",
            "job",
            &events,
            &AtomicBool::new(false),
            false,
        )
        .await;
        if fail_at.is_some() {
            assert!(result.is_err());
            assert_eq!(fs::read(&dest).await?, b"original");
        } else {
            assert!(result?);
            assert_eq!(fs::read(&dest).await?, *content);
        }
        assert_eq!(std::fs::read_dir(&folder)?.count(), 1);
    }
    fs::remove_file(dest).await?;
    fs::remove_dir(folder).await?;
    Ok(())
}

#[test]
fn download_conflicts_reserve_names_across_tabs() -> Result<()> {
    let folder = std::env::temp_dir().join(Uuid::new_v4().to_string());
    std::fs::create_dir(&folder)?;
    let path = download_target_path("/docs/示例.txt", folder.to_str().unwrap());
    assert_eq!(path, folder.join("示例.txt"));
    std::fs::write(&path, b"original")?;
    let kept = DownloadReservation::acquire(path.clone(), DownloadConflict::KeepBoth);
    assert_ne!(kept.path, path);
    let other = DownloadReservation::acquire(path.clone(), DownloadConflict::KeepBoth);
    assert_ne!(other.path, kept.path);
    let replaced = DownloadReservation::acquire(path.clone(), DownloadConflict::Replace);
    assert_eq!(replaced.path, path);
    let competing = DownloadReservation::acquire(path.clone(), DownloadConflict::Replace);
    assert_ne!(competing.path, path);
    assert_ne!(competing.path, kept.path);
    drop(replaced);
    assert_eq!(
        DownloadReservation::acquire(path.clone(), DownloadConflict::Replace).path,
        path
    );
    assert_eq!(std::fs::read(&path)?, b"original");
    std::fs::remove_file(path)?;
    std::fs::remove_dir(folder)?;
    Ok(())
}

// Exercise selection with a real SFTP directory listing and no shell channel.
#[derive(Default)]
struct SelectionServer {
    listed: HashSet<String>,
}

impl russh_sftp::server::Handler for SelectionServer {
    type Error = StatusCode;

    fn unimplemented(&self) -> StatusCode {
        StatusCode::OpUnsupported
    }

    async fn stat(&mut self, id: u32, path: String) -> Result<Attrs, StatusCode> {
        let mut attrs = FileAttributes::empty();
        attrs.permissions = Some(if path == "/remote/资料" {
            0o040755
        } else {
            0o100644
        });
        Ok(Attrs { id, attrs })
    }

    async fn opendir(&mut self, id: u32, handle: String) -> Result<Handle, StatusCode> {
        Ok(Handle { id, handle })
    }

    async fn readdir(&mut self, id: u32, handle: String) -> Result<Name, StatusCode> {
        if !self.listed.insert(handle.clone()) {
            return Err(StatusCode::Eof);
        }
        let (name, mode) = match handle.as_str() {
            "/remote/资料" => ("子目录", 0o040755),
            "/remote/资料/子目录" => ("two.bin", 0o100644),
            "/remote/资料/空目录" => return Err(StatusCode::Eof),
            _ => return Err(StatusCode::NoSuchFile),
        };
        let mut attrs = FileAttributes::empty();
        attrs.permissions = Some(mode);
        let mut files = vec![File::new(name, attrs.clone())];
        if handle == "/remote/资料" {
            files.push(File::new("空目录", attrs));
        }
        Ok(Name { id, files })
    }

    async fn close(&mut self, _: u32, _: String) -> Result<Status, StatusCode> {
        Err(StatusCode::Ok)
    }
}

#[tokio::test]
async fn multiselect_download_keeps_original_files_and_separate_retry_routes() -> Result<()> {
    let folder = std::env::temp_dir().join(Uuid::new_v4().to_string());
    fs::create_dir(&folder).await?;
    let selected = ["一 号.txt", "two.bin", "资料"];
    let names = ["一 号.txt", "two.bin", "资料/子目录/two.bin"];
    let (client, server) = tokio::io::duplex(64 * 1024);
    russh_sftp::server::run(server, SelectionServer::default()).await;
    let sftp = SftpSession::new(client).await?;
    let mut jobs = Vec::new();
    let mut reserved = Vec::new();
    for name in selected {
        collect_selected_download(
            &sftp,
            &format!("/remote/{name}"),
            folder.to_str().unwrap(),
            DownloadConflict::KeepBoth,
            &mut jobs,
            &mut reserved,
        )
        .await?;
    }
    let (events, mut rows) = mpsc::unbounded_channel();
    let cancels = Arc::new(Mutex::new(HashMap::new()));
    register_queued_jobs(&jobs, &cancels, &events, false);
    assert!(folder.join("资料/空目录").is_dir());
    assert_eq!(jobs.len(), names.len());
    assert_eq!(cancels.lock().unwrap().len(), names.len());
    for (job, filename) in jobs.iter().zip(names) {
        let SessionEvent::SftpTransfer {
            id,
            state: 3,
            is_upload: false,
            route: Some(route),
            ..
        } = rows.try_recv().unwrap()
        else {
            panic!("missing per-file retry route")
        };
        assert_eq!(id, job.id);
        assert_eq!(route.remote, format!("/remote/{filename}"));
        assert_eq!(Path::new(&route.local), folder.join(filename));
    }
    assert!(rows.try_recv().is_err());
    for (job, filename) in jobs.iter().zip(names) {
        let TransferSource::Download { remote, local } = &job.source else {
            panic!("unexpected upload")
        };
        let (client, server) = tokio::io::duplex(64 * 1024);
        let content = Arc::new(filename.as_bytes().to_vec());
        russh_sftp::server::run(
            server,
            TestServer {
                content: content.clone(),
                fail_at: None,
            },
        )
        .await;
        let raw = RawSftpSession::new(client);
        raw.init().await?;
        assert!(
            download_stream(
                &raw,
                "host",
                remote,
                local,
                filename,
                &job.id,
                &events,
                &job.cancel,
                false,
            )
            .await?
        );
        assert_eq!(fs::read(folder.join(filename)).await?, *content);
    }
    assert_eq!(std::fs::read_dir(&folder)?.count(), selected.len());
    fs::remove_dir_all(folder).await?;
    Ok(())
}

#[tokio::test]
async fn cancelled_job_never_takes_an_idle_slot() {
    let slots = Arc::new(tokio::sync::Semaphore::new(1));
    let mut seen = false;
    let permit = wait_for_slot(
        &slots,
        &AtomicBool::new(true),
        || panic!("unexpected queued row"),
        || seen = true,
    )
    .await;
    assert!(permit.is_none());
    assert!(seen);
    assert_eq!(slots.available_permits(), 1);
}
