use super::*;

/// Remote paths copied in the app (#611). `local_snapshot` is the OS clipboard's
/// file list at the moment of the copy: if it has changed by the time the user
/// pastes, they copied local files afterwards and Paste uploads those instead.
#[derive(Clone, Debug)]
pub(super) struct RemoteClip {
    pub tab_id: String,
    pub paths: Vec<String>,
    pub local_snapshot: Vec<std::path::PathBuf>,
}

/// Where a paste takes its payload from (#611).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum PasteSource {
    /// Remote entries copied with the list's Copy, pasted back into the session.
    Remote,
    /// Files and folders copied in the OS file manager (the #508 behaviour).
    LocalFiles,
    /// Neither clipboard holds anything usable.
    Nothing,
}

/// Which clipboard wins a paste. The remote clipboard only survives while the OS
/// clipboard still holds the file list it saw at copy time — a newer local copy
/// is the more recent intent and takes over.
pub(super) fn paste_source(
    clip: Option<&RemoteClip>,
    local_files: &[std::path::PathBuf],
) -> PasteSource {
    match clip {
        Some(clip) if !local_files.is_empty() && local_files != clip.local_snapshot.as_slice() => {
            PasteSource::LocalFiles
        }
        Some(_) => PasteSource::Remote,
        None if !local_files.is_empty() => PasteSource::LocalFiles,
        None => PasteSource::Nothing,
    }
}

fn choose_download_conflict(
    owner: DialogOwner,
    remote: &str,
    local_dir: &str,
) -> Option<DownloadConflict> {
    let target = download_target_path(remote, local_dir);
    if !target.exists() {
        return Some(DownloadConflict::KeepBoth);
    }
    let replace = t("替换", "Replace");
    let keep_both = t("共存", "Keep both");
    let cancel = t("取消", "Cancel");
    let result = owner
        .message()
        .set_title(t("文件已存在", "File already exists"))
        .set_description(format!(
            "{}\n{}",
            target.display(),
            t(
                "请选择替换现有文件，或保留两份文件。",
                "Choose whether to replace the existing file or keep both files."
            )
        ))
        .set_level(rfd::MessageLevel::Warning)
        .set_buttons(rfd::MessageButtons::YesNoCancelCustom(
            replace.to_string(),
            keep_both.to_string(),
            cancel.to_string(),
        ))
        .show();
    match result {
        rfd::MessageDialogResult::Yes => Some(DownloadConflict::Replace),
        rfd::MessageDialogResult::No => Some(DownloadConflict::KeepBoth),
        rfd::MessageDialogResult::Custom(value) if value == replace => {
            Some(DownloadConflict::Replace)
        }
        rfd::MessageDialogResult::Custom(value) if value == keep_both => {
            Some(DownloadConflict::KeepBoth)
        }
        _ => None,
    }
}

/// Ask once for a whole batch of downloads over the same local folder: does the
/// user want the existing files replaced, kept side by side, or the batch
/// cancelled? Returns `None` when the dialog was dismissed / cancelled.
fn choose_batch_download_conflict(
    owner: DialogOwner,
    count: usize,
    local_dir: &str,
) -> Option<DownloadConflict> {
    let replace = t("替换", "Replace");
    let keep_both = t("共存", "Keep both");
    let cancel = t("取消", "Cancel");
    let result = owner
        .message()
        .set_title(t("文件已存在", "File already exists"))
        .set_description(format!(
            "{}\n{}",
            local_dir,
            if count == 1 {
                t(
                    "目标文件夹里已有同名文件。请选择替换现有文件，或保留两份文件。",
                    "A file with the same name already exists in the target folder. Choose whether to replace it or keep both."
                )
                .to_string()
            } else {
                format!(
                    "{} {}",
                    count,
                    t(
                        "项在目标文件夹里已有同名文件。请选择替换现有文件，或保留两份文件。",
                        "items already exist in the target folder. Choose whether to replace them or keep both."
                    )
                )
            }
        ))
        .set_level(rfd::MessageLevel::Warning)
        .set_buttons(rfd::MessageButtons::YesNoCancelCustom(
            replace.to_string(),
            keep_both.to_string(),
            cancel.to_string(),
        ))
        .show();
    match result {
        rfd::MessageDialogResult::Yes => Some(DownloadConflict::Replace),
        rfd::MessageDialogResult::No => Some(DownloadConflict::KeepBoth),
        rfd::MessageDialogResult::Custom(value) if value == replace => {
            Some(DownloadConflict::Replace)
        }
        rfd::MessageDialogResult::Custom(value) if value == keep_both => {
            Some(DownloadConflict::KeepBoth)
        }
        _ => None,
    }
}

/// Top-level collisions in one unfiltered listing.
fn conflicting_names(paths: &[std::path::PathBuf], existing: &[String]) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    let mut existing: std::collections::HashSet<_> = existing.iter().map(String::as_str).collect();
    for path in paths {
        let Some(name) = path.file_name().map(|name| name.to_string_lossy().to_string()) else {
            continue;
        };
        if existing.remove(name.as_str()) {
            names.push(name);
        }
    }
    names
}

/// Probe every destination concurrently on its original worker. No upload can
/// start until all the probes succeeded and the user has accepted the policy.
fn checked_uploads(
    w: &AppWindow,
    handles: &SftpHandles,
    tab: &str,
    dir: &str,
    locals: Vec<std::path::PathBuf>,
    sync: Vec<(String, String)>,
) {
    use crate::sftp::SftpCommand;
    if locals.is_empty() || dir.is_empty() {
        return;
    }
    let error = t(
        "无法确认远端文件，未上传。请检查连接或目录权限。",
        "Could not check the destination. No files uploaded.",
    );
    let mut targets = vec![(tab.to_owned(), dir.to_owned())];
    targets.extend(sync);
    let tabs = w.get_tabs();
    let mut pending = Vec::new();
    for (id, dest) in targets {
        let Some(tx) = handles
            .lock()
            .ok()
            .and_then(|m| m.get(&id).map(|h| h.commands.clone()))
        else {
            set_sftp_status(w, tab, error);
            return;
        };
        let label = tabs
            .iter()
            .find(|t| t.id.as_str() == id)
            .map(|t| t.title.to_string())
            .unwrap_or_else(|| id.clone());
        let (reply, rx) = std::sync::mpsc::channel();
        if tx
            .send(SftpCommand::UploadListing {
                dir: dest.clone(),
                reply,
            })
            .is_err()
        {
            set_sftp_status(w, tab, error);
            return;
        }
        pending.push((id, dest, label, tx, rx));
    }
    let tab = tab.to_string();
    let weak = w.as_weak();
    let handles = handles.clone();
    set_sftp_status(
        w,
        &tab,
        &format!(
            "{} · {}",
            t("正在检查目标文件…", "Checking destinations…"),
            upload_summary(&locals)
        ),
    );
    std::thread::spawn(move || {
        let mut clashes = Vec::new();
        let mut checked = Vec::new();
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(30);
        for (id, dest, label, tx, rx) in pending {
            let result =
                rx.recv_timeout(deadline.saturating_duration_since(std::time::Instant::now()));
            let Ok(Ok(names)) = result else {
                let _ = weak.upgrade_in_event_loop(move |w| {
                    set_sftp_status(&w, &tab, &format!("{label} · {error}"));
                });
                return;
            };
            let collisions = conflicting_names(&locals, &names);
            if !collisions.is_empty() {
                let sample = collisions
                    .iter()
                    .take(3)
                    .cloned()
                    .collect::<Vec<_>>()
                    .join("、");
                let tail = if collisions.len() > 3 { "…" } else { "" };
                clashes.push(format!(
                    "{label} · {dest} ({}) — {sample}{tail}",
                    collisions.len()
                ));
            }
            checked.push((id, dest, tx, collisions));
        }
        let _ = weak.upgrade_in_event_loop(move |w| {
            let policy = if clashes.is_empty() {
                // Also protect files created between the listing and the write.
                UploadConflict::KeepBoth
            } else if let Some(choice) =
                choose_batch_upload_conflict(DialogOwner::of(w.window()), &clashes)
            {
                choice
            } else {
                set_sftp_status(&w, &tab, t("已取消上传", "Upload cancelled"));
                return;
            };
            let synced = upload_sync_targets(&w, &handles, &tab);
            let unchanged = handles.lock().is_ok_and(|m| {
                checked.iter().all(|(id, dest, tx, _)| {
                    m.get(id)
                        .is_some_and(|h| h.commands.same_channel(tx) && !tx.is_closed())
                        && (id == &tab || synced.iter().any(|(other, d)| other == id && d == dest))
                })
            });
            if !unchanged {
                set_sftp_status(
                    &w,
                    &tab,
                    t(
                        "上传目标已变更，请重新选择",
                        "Destinations changed. Select again.",
                    ),
                );
                return;
            }
            for (id, dest, tx, collisions) in checked {
                // A replace decision applies only to destinations the dialog listed.
                for path in &locals {
                    if tx
                        .send(SftpCommand::Upload {
                            local: path.clone(),
                            remote_dir: dest.clone(),
                            cleanup_after: None,
                            conflict: if path
                                .file_name()
                                .and_then(|n| n.to_str())
                                .is_some_and(|n| collisions.iter().any(|c| c == n))
                            {
                                policy
                            } else {
                                UploadConflict::KeepBoth
                            },
                        })
                        .is_err()
                    {
                        set_sftp_status(&w, &tab, &format!("{id} · {error}"));
                        return;
                    }
                }
            }
            w.set_download_open(true);
        });
    });
}

pub(super) fn upload_paths_checked(
    w: &AppWindow,
    handles: &SftpHandles,
    tab: &str,
    dir: &str,
    paths: Vec<std::path::PathBuf>,
) {
    checked_uploads(
        w,
        handles,
        tab,
        dir,
        paths,
        upload_sync_targets(w, handles, tab),
    );
}

/// The dialog itself: replace / keep both / cancel, once per batch.
fn choose_batch_upload_conflict(owner: DialogOwner, clashes: &[String]) -> Option<UploadConflict> {
    let replace = t("替换", "Replace");
    let keep_both = t("保留两份", "Keep both");
    let cancel = t("取消", "Cancel");
    let result = owner
        .message()
        .set_title(t("目标文件夹已有同名项", "Name already exists"))
        .set_description(format!(
            "{}\n\n{}",
            clashes.join("\n"),
            t(
                "“替换”会覆盖同名文件（文件夹则合并）；“保留两份”会以“名称 (1)”上传。",
                "\"Replace\" overwrites the existing files (folders are merged); \"Keep both\" uploads as \"name (1)\"."
            )
        ))
        .set_level(rfd::MessageLevel::Warning)
        .set_buttons(rfd::MessageButtons::YesNoCancelCustom(
            replace.to_string(),
            keep_both.to_string(),
            cancel.to_string(),
        ))
        .show();
    match result {
        rfd::MessageDialogResult::Yes => Some(UploadConflict::Replace),
        rfd::MessageDialogResult::No => Some(UploadConflict::KeepBoth),
        rfd::MessageDialogResult::Custom(value) if value == replace => {
            Some(UploadConflict::Replace)
        }
        rfd::MessageDialogResult::Custom(value) if value == keep_both => {
            Some(UploadConflict::KeepBoth)
        }
        _ => None,
    }
}

/// Copy local paths into the tab's current remote directory.
fn upload_local_paths(
    window: &AppWindow,
    tab_id: &str,
    sftp_handles: &SftpHandles,
    paths: Vec<String>,
) {
    if paths.is_empty() {
        return;
    }
    let remote_dir = active_sftp_path(window, tab_id);
    if remote_dir.is_empty() {
        return;
    }
    let locals: Vec<std::path::PathBuf> = paths.into_iter().map(std::path::PathBuf::from).collect();
    upload_paths_checked(window, sftp_handles, tab_id, &remote_dir, locals);
}

fn begin_download(w: &AppWindow, handles: &SftpHandles, tab: &str, clicked: Option<String>) {
    let terminals = w.get_terminals();
    let Some(tm) = terminals.as_any().downcast_ref::<VecModel<TerminalState>>() else {
        return;
    };
    let mut paths = collect_sftp_selected(tm, tab);
    let use_selection = clicked.is_none() || paths.len() > 1;
    if !use_selection {
        paths = clicked.into_iter().collect();
    }
    if paths.is_empty() {
        return;
    }
    let owner = DialogOwner::of(w.window());
    let local = w.get_download_dir().to_string();
    let pick = local.is_empty() || w.get_download_always_ask();
    let tab = tab.to_owned();
    let weak = w.as_weak();
    let handles = handles.clone();
    let resume = w.get_download_resume();
    // No file picker or blocking native dialog while holding the SFTP map.
    std::thread::spawn(move || {
        let local = if pick {
            let Some(folder) = owner.file().pick_folder() else {
                return;
            };
            folder.to_string_lossy().into_owned()
        } else {
            local
        };
        let conflict = if paths.len() == 1 {
            choose_download_conflict(owner, &paths[0], &local)
        } else {
            let count = paths
                .iter()
                .filter(|p| download_target_path(p, &local).exists())
                .count();
            if count > 0 {
                choose_batch_download_conflict(owner, count, &local)
            } else {
                Some(DownloadConflict::KeepBoth)
            }
        };
        let Some(policy) = conflict else { return };
        {
            let Ok(map) = handles.lock() else { return };
            let Some(h) = map.get(&tab) else { return };
            if paths.len() == 1 {
                h.download(paths[0].clone(), local, policy, resume);
            } else {
                h.download_into(paths.clone(), local, policy, resume);
            }
        }
        let _ = weak.upgrade_in_event_loop(move |w| {
            if use_selection {
                let terminals = w.get_terminals();
                if let Some(model) = terminals.as_any().downcast_ref::<VecModel<TerminalState>>() {
                    if collect_sftp_selected(model, &tab) == paths {
                        clear_sftp_selection(model, &tab);
                    }
                }
            }
            w.set_download_open(true);
        });
    });
}

/// Copy remote entries into the folder the tab's local pane is showing.
fn download_into_local_pane(
    window: &AppWindow,
    tab_id: &str,
    sftp_handles: &SftpHandles,
    remotes: Vec<String>,
) {
    if remotes.is_empty() {
        return;
    }
    let local_dir = current_path(window, tab_id);
    if local_dir.is_empty() {
        return;
    }
    // One conflict prompt for the whole batch — asking per file would be
    // miserable for a multi-selection of a hundred items.
    let overwrites = remotes
        .iter()
        .filter(|remote| download_target_path(remote, &local_dir).exists())
        .count();
    let conflict = if overwrites == 0 {
        DownloadConflict::KeepBoth
    } else {
        match choose_batch_download_conflict(
            DialogOwner::of(window.window()),
            overwrites,
            &local_dir,
        ) {
            Some(conflict) => conflict,
            None => return,
        }
    };
    if let Ok(handles) = sftp_handles.lock() {
        if let Some(handle) = handles.get(tab_id) {
            handle.download_into(remotes, local_dir, conflict, window.get_download_resume());
            window.set_download_open(true);
        }
    }
}

/// Wire the split (dual-pane) SFTP view: local folder browsing plus the two
/// transfer directions. The remote side keeps using the existing SFTP worker.
fn wire_sftp_split_callbacks(window: &AppWindow, sftp_handles: &SftpHandles) {
    // Toggle the split view; the first open reads the local folder.
    {
        let weak = window.as_weak();
        window.on_sftp_toggle_dual(move |tab_id: SharedString| {
            let Some(w) = weak.upgrade() else { return };
            let terminals = w.get_terminals();
            let Some(model) = terminals.as_any().downcast_ref::<VecModel<TerminalState>>() else {
                return;
            };
            let tab = tab_id.to_string();
            let mut enable = false;
            let mut path = String::new();
            let mut loaded = false;
            let mut filtered = false;
            for i in 0..model.row_count() {
                let Some(row) = model.row_data(i) else { continue };
                if row.id.as_str() != tab {
                    continue;
                }
                enable = !row.sftp_dual;
                path = row.sftp_local_path.to_string();
                loaded = row.sftp_local_entries.row_count() > 0;
                filtered = !row.sftp_filter.is_empty();
                break;
            }
            update_terminal_row(model, &tab, |row| row.sftp_dual = enable);
            if !enable && filtered {
                // The remote filter box only exists in the split view; don't
                // leave the classic list silently filtered.
                set_remote_filter(&w, &tab, "");
            }
            // Remember the choice so the next launch opens the same view (#532).
            w.set_sftp_split_enabled(enable);
            if enable {
                refresh_places(&w, &tab);
            }
            if enable && !loaded {
                // `is_dir` used to run here, on the UI thread; a dead network
                // drive would freeze the window. The listing thread decides and
                // falls back to the home folder instead (#532).
                let start = if path.is_empty() {
                    home_dir()
                } else {
                    std::path::PathBuf::from(&path)
                };
                load_dir_or_fallback(&w, &tab, start, home_dir());
            }
        });
    }
    {
        let weak = window.as_weak();
        window.on_sftp_local_navigate(move |tab_id: SharedString, path: SharedString| {
            if let Some(w) = weak.upgrade() {
                navigate(&w, tab_id.as_str(), path.as_str());
            }
        });
    }
    {
        let weak = window.as_weak();
        window.on_sftp_local_up(move |tab_id: SharedString| {
            if let Some(w) = weak.upgrade() {
                navigate_up(&w, tab_id.as_str());
            }
        });
    }
    {
        let weak = window.as_weak();
        window.on_sftp_local_home(move |tab_id: SharedString| {
            if let Some(w) = weak.upgrade() {
                load_dir(&w, tab_id.as_str(), home_dir());
            }
        });
    }
    {
        let weak = window.as_weak();
        window.on_sftp_local_refresh(move |tab_id: SharedString| {
            let Some(w) = weak.upgrade() else { return };
            let path = current_path(&w, tab_id.as_str());
            let dir = if path.is_empty() {
                home_dir()
            } else {
                std::path::PathBuf::from(path)
            };
            load_dir(&w, tab_id.as_str(), dir);
        });
    }
    {
        window.on_sftp_local_open(move |_tab_id: SharedString, path: SharedString| {
            // No shell involved: the path is handed to the OS as one opaque
            // argument (the same helper remote "Open externally" uses).
            crate::sftp::open_with_os(path.as_str());
        });
    }
    {
        let weak = window.as_weak();
        window.on_sftp_local_toggle_select(move |tab_id: SharedString, index: i32| {
            let Some(w) = weak.upgrade() else { return };
            let terminals = w.get_terminals();
            let Some(model) = terminals.as_any().downcast_ref::<VecModel<TerminalState>>() else {
                return;
            };
            toggle_selected(model, tab_id.as_str(), index);
        });
    }
    {
        let weak = window.as_weak();
        window.on_sftp_local_check_all(move |tab_id: SharedString, on: bool| {
            let Some(w) = weak.upgrade() else { return };
            let terminals = w.get_terminals();
            let Some(model) = terminals.as_any().downcast_ref::<VecModel<TerminalState>>() else {
                return;
            };
            check_all(model, tab_id.as_str(), on);
        });
    }
    {
        let weak = window.as_weak();
        window.on_sftp_local_select_range(
            move |tab_id: SharedString, from: i32, to: i32| {
                let Some(w) = weak.upgrade() else { return };
                let terminals = w.get_terminals();
                let Some(model) = terminals.as_any().downcast_ref::<VecModel<TerminalState>>()
                else {
                    return;
                };
                select_range(model, tab_id.as_str(), from, to);
            },
        );
    }
    {
        window.on_sftp_local_copy_path(move |path: SharedString| {
            // Clipboard writes must never run on the UI thread (#sftp-copy-path-freeze).
            std::thread::spawn(move || clipboard_set_text(path.to_string()));
        });
    }
    {
        let sftp_handles = sftp_handles.clone();
        let weak = window.as_weak();
        window.on_sftp_local_upload(move |tab_id: SharedString, path: SharedString| {
            let (weak, sftp_handles) = (weak.clone(), sftp_handles.clone());
            after_pointer_event(move || {
                let Some(w) = weak.upgrade() else { return };
                upload_local_paths(&w, tab_id.as_str(), &sftp_handles, vec![path.to_string()]);
            });
        });
    }
    {
        let sftp_handles = sftp_handles.clone();
        let weak = window.as_weak();
        window.on_sftp_local_upload_selected(move |tab_id: SharedString| {
            let Some(w) = weak.upgrade() else { return };
            let terminals = w.get_terminals();
            let Some(model) = terminals.as_any().downcast_ref::<VecModel<TerminalState>>() else {
                return;
            };
            // The selection as it is when the drag ends; the rest waits.
            let paths = selected_paths(model, tab_id.as_str());
            let (weak, sftp_handles) = (weak.clone(), sftp_handles.clone());
            after_pointer_event(move || {
                let Some(w) = weak.upgrade() else { return };
                upload_local_paths(&w, tab_id.as_str(), &sftp_handles, paths);
            });
        });
    }
    {
        // Divider moved: remember it on the tab so the OS-drop hit test uses the
        // same local/remote boundary the user sees.
        let weak = window.as_weak();
        window.on_persist_sftp_local_pane_width(move |tab_id: SharedString, width: f32| {
            let Some(w) = weak.upgrade() else { return };
            let terminals = w.get_terminals();
            let Some(model) = terminals.as_any().downcast_ref::<VecModel<TerminalState>>() else {
                return;
            };
            update_terminal_row(model, tab_id.as_str(), |row| {
                row.sftp_local_pane_width = width;
            });
        });
    }
    {
        // The share of the panel is also stored globally (0 = even split) so the
        // split view comes back the way it was left (#532).
        let weak = window.as_weak();
        window.on_persist_sftp_local_split(move |ratio: f32| {
            let Some(w) = weak.upgrade() else { return };
            w.set_sftp_local_split(ratio);
        });
    }
    {
        // Places menu opened: re-read drives / user folders off the UI thread.
        let weak = window.as_weak();
        window.on_sftp_local_places_refresh(move |tab_id: SharedString| {
            let Some(w) = weak.upgrade() else { return };
            refresh_places(&w, tab_id.as_str());
        });
    }
    {
        // Local bookmarks / recent folders (#532): machine-wide, mirrored into
        // every tab so the star and the menu stay in sync.
        let weak = window.as_weak();
        window.on_sftp_local_toggle_bookmark(move |tab_id: SharedString| {
            let Some(w) = weak.upgrade() else { return };
            toggle_bookmark(&w, tab_id.as_str());
        });
    }
    {
        let weak = window.as_weak();
        window.on_sftp_local_remove_bookmark(move |_tab: SharedString, path: SharedString| {
            let Some(w) = weak.upgrade() else { return };
            remove_bookmark(&w, path.as_str());
        });
    }
    {
        let weak = window.as_weak();
        window.on_sftp_local_clear_recent(move |_tab: SharedString| {
            let Some(w) = weak.upgrade() else { return };
            clear_recent(&w);
        });
    }
    {
        // Recent list: remove a single folder, reorder bookmarks, reveal the
        // folder in the OS file manager.
        let weak = window.as_weak();
        window.on_sftp_local_remove_recent(move |_tab: SharedString, path: SharedString| {
            let Some(w) = weak.upgrade() else { return };
            remove_recent(&w, path.as_str());
        });
    }
    {
        let weak = window.as_weak();
        window.on_sftp_local_move_bookmark(
            move |_tab: SharedString, path: SharedString, delta: i32| {
                let Some(w) = weak.upgrade() else { return };
                move_bookmark(&w, path.as_str(), delta);
            },
        );
    }
    {
        let weak = window.as_weak();
        window.on_sftp_local_reveal(move |tab_id: SharedString| {
            let Some(w) = weak.upgrade() else { return };
            reveal_current(&w, tab_id.as_str());
        });
    }
    {
        // Local list options (#532 follow-up): hidden files, sort column, filter.
        let weak = window.as_weak();
        window.on_sftp_local_toggle_hidden(move |tab_id: SharedString| {
            let Some(w) = weak.upgrade() else { return };
            toggle_hidden(&w, tab_id.as_str());
        });
    }
    {
        let weak = window.as_weak();
        window.on_sftp_local_sort(move |tab_id: SharedString, key: SharedString| {
            let Some(w) = weak.upgrade() else { return };
            sort_by(&w, tab_id.as_str(), key.as_str());
        });
    }
    {
        let weak = window.as_weak();
        window.on_sftp_local_set_filter(move |tab_id: SharedString, text: SharedString| {
            let Some(w) = weak.upgrade() else { return };
            set_filter(&w, tab_id.as_str(), text.as_str());
        });
    }
    {
        // Remote name filter in the split view: re-filter the listing kept in
        // the tab, so typing costs no SFTP round trip.
        let weak = window.as_weak();
        window.on_sftp_set_filter(move |tab_id: SharedString, text: SharedString| {
            let Some(w) = weak.upgrade() else { return };
            set_remote_filter(&w, tab_id.as_str(), text.as_str());
        });
    }
    {
        // Remote path completion: peek the folder being typed without moving the
        // panel; the answer arrives as `SessionEvent::SftpDirPeek`.
        let sftp_handles = sftp_handles.clone();
        let weak = window.as_weak();
        window.on_sftp_complete_path(move |tab_id: SharedString, text: SharedString| {
            let Some(w) = weak.upgrade() else { return };
            let Ok(handles) = sftp_handles.lock() else { return };
            if let Some(handle) = handles.get(tab_id.as_str()) {
                request_remote(&w, handle, tab_id.as_str(), text.as_str());
            }
        });
    }
    {
        // Local path completion reads the folder on a worker thread.
        let weak = window.as_weak();
        window.on_sftp_local_complete_path(move |tab_id: SharedString, text: SharedString| {
            let Some(w) = weak.upgrade() else { return };
            request_local(&w, tab_id.as_str(), text.as_str());
        });
    }
    {
        let sftp_handles = sftp_handles.clone();
        let weak = window.as_weak();
        window.on_sftp_download_to_local(
            move |tab_id: SharedString, remote: SharedString| {
                let (weak, sftp_handles) = (weak.clone(), sftp_handles.clone());
                after_pointer_event(move || {
                    let Some(w) = weak.upgrade() else { return };
                    download_into_local_pane(
                        &w,
                        tab_id.as_str(),
                        &sftp_handles,
                        vec![remote.to_string()],
                    );
                });
            },
        );
    }
    {
        let sftp_handles = sftp_handles.clone();
        let weak = window.as_weak();
        window.on_sftp_download_selected_to_local(move |tab_id: SharedString| {
            let Some(w) = weak.upgrade() else { return };
            let terminals = w.get_terminals();
            let Some(model) = terminals.as_any().downcast_ref::<VecModel<TerminalState>>() else {
                return;
            };
            // The selection as it is when the drag ends; the rest waits.
            let remotes = collect_sftp_selected(model, tab_id.as_str());
            clear_sftp_selection(model, tab_id.as_str());
            let (weak, sftp_handles) = (weak.clone(), sftp_handles.clone());
            after_pointer_event(move || {
                let Some(w) = weak.upgrade() else { return };
                download_into_local_pane(&w, tab_id.as_str(), &sftp_handles, remotes);
            });
        });
    }
}

/// Run `f` once the current pointer event has been fully handled.
///
/// The split view's drag-to-transfer ends inside the pointer-release handler.
/// A native modal (the "name already exists" question) opened right there,
/// while the window is still processing the release, comes up inactive behind
/// it on Windows: the window looks frozen until Alt or Esc surfaces the
/// dialog, and left alone the app stops responding (#575). Opening it on the
/// next event-loop turn, after the release, avoids that; for actions that
/// need no dialog the delay is imperceptible.
fn after_pointer_event(f: impl FnOnce() + 'static) {
    slint::Timer::single_shot(std::time::Duration::ZERO, f);
}

pub(super) fn wire_sftp_callbacks(
    window: &AppWindow,
    editor: &EditorWindow,
    sftp_handles: SftpHandles,
    sftp_last_cwd: SftpLastCwd,
) {
    window.global::<SftpStats>().on_summary(|entries, count| {
        let total = entries.row_count();
        let bytes = entries
            .iter()
            .filter(|e| !e.is_dir && (count == 0 || e.selected))
            .fold(0u64, |sum, e| sum.saturating_add(e.size_bytes as u64));
        let label = if count > 0 {
            t("选中", "Selected")
        } else {
            t("文件", "Files")
        };
        let size = crate::ssh::format_size(bytes);
        if count > 0 {
            format!("{total} {} · {label} {count} · {size}", t("项", "items")).into()
        } else {
            format!("{total} {} · {label} {size}", t("项", "items")).into()
        }
    });
    {
        let weak = window.as_weak();
        let handles = sftp_handles.clone();
        window.on_transfer_action(move |item| {
            let Some(w) = weak.upgrade() else { return };
            let local = std::path::PathBuf::from(item.local_path.as_str());
            let tab = item.tab_id.as_str();
            if item.state == 1 && !item.is_upload {
                if let Some(dir) = local.parent().filter(|d| d.is_dir()) {
                    crate::sftp::open_with_os(&dir.to_string_lossy());
                } else {
                    DialogOwner::of(w.window())
                        .message()
                        .set_title("Kimi Terminal")
                        .set_description(t(
                            "下载目录已不存在",
                            "The download folder no longer exists.",
                        ))
                        .show();
                }
                return;
            }
            if item.state != 2 {
                return;
            }
            // Reuse the original tab only. Never redirect a retry to whichever
            // session happens to be active now or to its sync targets.
            let Some(tx) = handles
                .lock()
                .ok()
                .and_then(|m| m.get(tab).map(|h| h.commands.clone()))
                .filter(|tx| !tx.is_closed())
            else {
                DialogOwner::of(w.window())
                    .message()
                    .set_title("Kimi Terminal")
                    .set_description(t(
                        "请先重新连接原会话",
                        "Reconnect the original session first.",
                    ))
                    .show();
                return;
            };
            let remote = item.remote_path.to_string();
            if item.is_upload {
                checked_uploads(&w, &handles, tab, &remote, vec![local], vec![]);
                return;
            }
            let Some(dir) = local.parent().map(|p| p.to_string_lossy().into_owned()) else {
                return;
            };
            let Some(conflict) =
                choose_download_conflict(DialogOwner::of(w.window()), &remote, &dir)
            else {
                return;
            };
            let cmd = crate::sftp::SftpCommand::Download {
                remote,
                local_dir: dir,
                conflict,
                resume: w.get_download_resume(),
            };
            if tx.send(cmd).is_err() {
                set_sftp_status(&w, tab, t("原会话已断开", "Original session disconnected"));
            }
        });
    }

    // Remote clipboard (#611): Copy in the file list stashes remote paths here,
    // Paste writes them back into a remote folder instead of uploading local
    // files. Shared by the Copy and Paste callbacks below.
    let remote_clip: Rc<std::cell::RefCell<Option<RemoteClip>>> =
        Rc::new(std::cell::RefCell::new(None));

    // Navigate to a remote path (or ".." to go up one level).
    {
        let sftp_handles = sftp_handles.clone();
        let sftp_last_cwd = sftp_last_cwd.clone();
        let weak = window.as_weak();
        window.on_sftp_navigate(move |tab_id: SharedString, path: SharedString| {
            let tab_id = tab_id.to_string();
            // A pasted path may carry trailing whitespace / newline (#54).
            let path = path.trim();
            let resolved = if path == ".." {
                let current = weak.upgrade().and_then(|w| {
                    let terminals_rc = w.get_terminals();
                    let terminals = terminals_rc
                        .as_any()
                        .downcast_ref::<VecModel<TerminalState>>()?;
                    for i in 0..terminals.row_count() {
                        if let Some(row) = terminals.row_data(i) {
                            if row.id.as_str() == tab_id {
                                return Some(row.sftp_path.to_string());
                            }
                        }
                    }
                    None
                });
                parent_path(&current.unwrap_or_else(|| "/".to_string()))
            } else {
                path.to_string()
            };
            // Forget the followed cwd so the next OSC 7 — even at an unchanged
            // directory — snaps the panel back to the shell's cwd; manual
            // navigation never permanently disables cd-follow.
            sftp_last_cwd.lock().unwrap().remove(&tab_id);
            if let Ok(handles) = sftp_handles.lock() {
                if let Some(h) = handles.get(&tab_id) {
                    h.list_dir(resolved);
                }
            }
        });
    }

    // A checked multi-selection applies to row and toolbar actions alike.
    {
        let handles = sftp_handles.clone();
        let weak = window.as_weak();
        window.on_sftp_download(move |tab, path| {
            if let Some(w) = weak.upgrade() {
                begin_download(&w, &handles, tab.as_str(), Some(path.to_string()));
            }
        });
    }
    // Upload a local file into the current remote directory.
    {
        let sftp_handles = sftp_handles.clone();
        let weak = window.as_weak();
        window.on_sftp_upload_clicked(
            move |tab_id: SharedString, remote_dir: SharedString, folder: bool| {
                let tab_id = tab_id.to_string();
                let remote_dir = remote_dir.to_string();
                let sftp_handles = sftp_handles.clone();
                // Gather sync targets on the UI thread (Slint models aren't Send).
                let sync_targets = weak
                    .upgrade()
                    .map(|w| upload_sync_targets(&w, &sftp_handles, &tab_id))
                    .unwrap_or_default();
                let owner = weak
                    .upgrade()
                    .map(|w| DialogOwner::of(w.window()))
                    .unwrap_or_default();
                // The thread reports the picked paths back to the UI thread,
                // where the overwrite question can read the remote listing.
                let weak = weak.clone();
                std::thread::spawn(move || {
                    // The remote SFTP upload handles a file or a whole directory;
                    // only the local picker differs (#85). Folder uploads one dir;
                    // file mode allows selecting several at once.
                    let locals: Vec<std::path::PathBuf> = if folder {
                        owner
                            .file()
                            .pick_folder()
                            .map(|p| vec![p])
                            .unwrap_or_default()
                    } else {
                        owner
                            .file()
                            .pick_files()
                            .map(|v| v.into_iter().collect())
                            .unwrap_or_default()
                    };
                    if locals.is_empty() {
                        return;
                    }
                    let _ = weak.upgrade_in_event_loop(move |w| {
                        checked_uploads(
                            &w,
                            &sftp_handles,
                            &tab_id,
                            &remote_dir,
                            locals,
                            sync_targets,
                        );
                    });
                });
            },
        );
    }

    // Paste (#508, #611): remote entries copied in the list are written back
    // into the remote directory; otherwise files and folders copied in the OS
    // file manager are uploaded. Right-click › Paste, or the paste chord while
    // the file list has focus.
    {
        let sftp_handles = sftp_handles.clone();
        let remote_clip = remote_clip.clone();
        let weak = window.as_weak();
        window.on_sftp_paste_upload(move |tab_id: SharedString, remote_dir: SharedString| {
            let Some(w) = weak.upgrade() else { return };
            let tab_id = tab_id.to_string();
            let remote_dir = remote_dir.to_string();
            if remote_dir.is_empty() {
                return;
            }
            let locals = clipboard_upload_paths();
            let clip = remote_clip.borrow().clone();
            match paste_source(clip.as_ref(), &locals) {
                PasteSource::Remote => {
                    if let Some(clip) = clip {
                        paste_remote(&w, &sftp_handles, &tab_id, &remote_dir, &clip);
                    }
                    return;
                }
                PasteSource::LocalFiles => {}
                PasteSource::Nothing => {
                    set_sftp_status(
                        &w,
                        &tab_id,
                        t(
                            "剪贴板里没有文件。请先在文件列表或文件管理器中复制，再粘贴到这里。",
                            "Nothing to paste. Copy items in the file list or in your file manager, then paste them here.",
                        ),
                    );
                    return;
                }
            }
            upload_paths_checked(&w, &sftp_handles, &tab_id, &remote_dir, locals);
        });
    }

    // Refresh the current directory listing.
    {
        let sftp_handles = sftp_handles.clone();
        // Added (#sftp-refresh-selection): also need `weak` so we can drop the
        // selection counter back to zero after the file list is rebuilt. Without
        // this, the toolbar kept showing the old `sftp_selected_count` (e.g. "2")
        // even though the freshly loaded entries were all unchecked, and the
        // batch-download / batch-delete buttons stayed visible until the user
        // manually toggled a checkbox to force a recount.
        let weak = window.as_weak();
        window.on_sftp_refresh(move |tab_id: SharedString, path: SharedString| {
            let tab_id = tab_id.to_string();
            let path = path.to_string();
            if let Ok(handles) = sftp_handles.lock() {
                if let Some(h) = handles.get(&tab_id) {
                    h.list_dir(path);
                }
            }
            // Reset the multi-select counter to match the new (empty) selection.
            // The list itself gets replaced by `list_dir` with fresh entries
            // whose `selected=false`, so this only really needs to clamp the
            // cached count, but reusing `clear_sftp_selection` keeps the
            // post-refresh state identical to what other actions (navigate,
            // download-selected, delete-selected, copy-selected-to-target) leave
            // behind — single source of truth (#sftp-refresh-selection).
            if let Some(w) = weak.upgrade() {
                let terminals = w.get_terminals();
                if let Some(tm) = terminals.as_any().downcast_ref::<VecModel<TerminalState>>() {
                    clear_sftp_selection(tm, &tab_id);
                }
            }
        });
    }

    // Context menu → 删除 a remote file. The irreversible-delete confirmation
    // (#28) is handled by the in-app ConfirmDialog in the UI layer, so by the
    // time this fires the user has already confirmed.
    {
        let sftp_handles = sftp_handles.clone();
        window.on_sftp_delete(move |tab_id: SharedString, path: SharedString| {
            if let Ok(handles) = sftp_handles.lock() {
                if let Some(h) = handles.get(tab_id.as_str()) {
                    h.delete(path.to_string());
                }
            }
        });
    }

    // SFTP file-list sorting (#248): click a header to cycle asc -> desc -> default.
    {
        let weak = window.as_weak();
        window.on_sftp_sort_request(move |tab_id: SharedString, key: SharedString| {
            let Some(w) = weak.upgrade() else { return };
            let terminals = w.get_terminals();
            let Some(tm) = terminals.as_any().downcast_ref::<VecModel<TerminalState>>() else {
                return;
            };
            update_terminal_row(tm, tab_id.as_str(), |row| {
                let key = key.to_string();
                let next_dir = if row.sftp_sort_key.as_str() != key || row.sftp_sort_dir == 0 {
                    1
                } else if row.sftp_sort_dir > 0 {
                    -1
                } else {
                    0
                };
                let next_key = if next_dir == 0 { String::new() } else { key };
                row.sftp_entries =
                    sorted_sftp_entries_from_model(&row.sftp_entries, &next_key, next_dir);
                row.sftp_sort_key = next_key.into();
                row.sftp_sort_dir = next_dir;
            });
        });
    }
    {
        let weak = window.as_weak();
        window.on_sftp_clear_sort(move |tab_id: SharedString| {
            let Some(w) = weak.upgrade() else { return };
            let terminals = w.get_terminals();
            let Some(tm) = terminals.as_any().downcast_ref::<VecModel<TerminalState>>() else {
                return;
            };
            update_terminal_row(tm, tab_id.as_str(), |row| {
                row.sftp_entries = sorted_sftp_entries_from_model(&row.sftp_entries, "", 0);
                row.sftp_sort_key = "".into();
                row.sftp_sort_dir = 0;
            });
        });
    }

    // SFTP multi-select: toggle a row's checkbox + recount (#100).
    {
        let weak = window.as_weak();
        window.on_sftp_toggle_select(move |tab_id: SharedString, idx: i32| {
            let Some(w) = weak.upgrade() else { return };
            let terminals = w.get_terminals();
            let Some(tm) = terminals.as_any().downcast_ref::<VecModel<TerminalState>>() else {
                return;
            };
            for ti in 0..tm.row_count() {
                let Some(row) = tm.row_data(ti) else { continue };
                if row.id.as_str() != tab_id.as_str() {
                    continue;
                }
                if let Some(em) = row
                    .sftp_entries
                    .as_any()
                    .downcast_ref::<VecModel<SftpEntry>>()
                {
                    let i = idx as usize;
                    if let Some(mut e) = em.row_data(i) {
                        e.selected = !e.selected;
                        em.set_row_data(i, e);
                    }
                    let mut n = 0;
                    for ei in 0..em.row_count() {
                        if em.row_data(ei).map(|x| x.selected).unwrap_or(false) {
                            n += 1;
                        }
                    }
                    let mut r = row.clone();
                    r.sftp_selected_count = n;
                    tm.set_row_data(ti, r);
                }
                break;
            }
        });
    }
    // SFTP multi-select: the header's select-all box / Ctrl+A (#566).
    {
        let weak = window.as_weak();
        window.on_sftp_check_all(move |tab_id: SharedString, on: bool| {
            let Some(w) = weak.upgrade() else { return };
            let terminals = w.get_terminals();
            let Some(tm) = terminals.as_any().downcast_ref::<VecModel<TerminalState>>() else {
                return;
            };
            for ti in 0..tm.row_count() {
                let Some(row) = tm.row_data(ti) else { continue };
                if row.id.as_str() != tab_id.as_str() {
                    continue;
                }
                if let Some(em) = row
                    .sftp_entries
                    .as_any()
                    .downcast_ref::<VecModel<SftpEntry>>()
                {
                    let n = set_all_selection(em, on);
                    let mut r = row.clone();
                    r.sftp_selected_count = n as i32;
                    tm.set_row_data(ti, r);
                }
                break;
            }
        });
    }
    // SFTP multi-select: Shift+click range. Like a file manager, the checked
    // set becomes exactly rows `from..=to` (either order); everything else is
    // unchecked.
    {
        let weak = window.as_weak();
        window.on_sftp_select_range(move |tab_id: SharedString, from: i32, to: i32| {
            let Some(w) = weak.upgrade() else { return };
            let terminals = w.get_terminals();
            let Some(tm) = terminals.as_any().downcast_ref::<VecModel<TerminalState>>() else {
                return;
            };
            for ti in 0..tm.row_count() {
                let Some(row) = tm.row_data(ti) else { continue };
                if row.id.as_str() != tab_id.as_str() {
                    continue;
                }
                if let Some(em) = row
                    .sftp_entries
                    .as_any()
                    .downcast_ref::<VecModel<SftpEntry>>()
                {
                    let n = apply_range_selection(em, from, to);
                    let mut r = row.clone();
                    r.sftp_selected_count = n as i32;
                    tm.set_row_data(ti, r);
                }
                break;
            }
        });
    }
    // Drag rows out of the file list into the OS file manager (#504).
    // Windows and macOS; on Linux the gesture is ignored.
    if super::drag_out::SUPPORTED {
        let sftp_handles = sftp_handles.clone();
        let weak = window.as_weak();
        window.on_sftp_drag_out(move |tab_id: SharedString, row: i32| {
            let Some(w) = weak.upgrade() else { return };
            let items = drag_out_items(&w, tab_id.as_str(), row);
            let commands = sftp_handles
                .lock()
                .ok()
                .and_then(|h| h.get(tab_id.as_str()).map(|h| h.commands.clone()));
            let Some(commands) = commands.filter(|_| !items.is_empty()) else {
                return;
            };
            // The OS drag consumed the button-up; release Slint's pointer
            // grab so the row doesn't stay "pressed". Off-window, so it
            // never counts as a click.
            let release = |weak: slint::Weak<AppWindow>| {
                if let Some(w) = weak.upgrade() {
                    w.window().dispatch_event(slint::platform::WindowEvent::PointerReleased {
                        position: slint::LogicalPosition::new(-1.0, -1.0),
                        button: slint::platform::PointerEventButton::Left,
                    });
                }
            };
            let weak = w.as_weak();
            if cfg!(target_os = "macos") {
                // AppKit starts the session from the mouse event being
                // handled right now and returns at once; the drag then runs
                // on its own.
                if super::drag_out::start(w.window(), commands, items) {
                    slint::Timer::single_shot(std::time::Duration::ZERO, move || release(weak));
                }
            } else {
                // Start on a fresh event-loop turn rather than inside Slint's
                // pointer-move dispatch: DoDragDrop runs its own modal loop.
                slint::Timer::single_shot(std::time::Duration::ZERO, move || {
                    if let Some(w) = weak.upgrade() {
                        super::drag_out::start(w.window(), commands, items);
                    }
                    release(weak);
                });
            }
        });
    }
    {
        let handles = sftp_handles.clone();
        let weak = window.as_weak();
        window.on_sftp_download_selected(move |tab| {
            if let Some(w) = weak.upgrade() {
                begin_download(&w, &handles, tab.as_str(), None);
            }
        });
    }
    // SFTP multi-select: delete all checked entries (confirmed in the UI) (#100).
    {
        let sftp_handles = sftp_handles.clone();
        let weak = window.as_weak();
        window.on_sftp_delete_selected(move |tab_id: SharedString| {
            let Some(w) = weak.upgrade() else { return };
            let terminals = w.get_terminals();
            let Some(tm) = terminals.as_any().downcast_ref::<VecModel<TerminalState>>() else {
                return;
            };
            let paths = collect_sftp_selected(tm, tab_id.as_str());
            if paths.is_empty() {
                return;
            }
            if let Ok(handles) = sftp_handles.lock() {
                if let Some(h) = handles.get(tab_id.as_str()) {
                    for p in &paths {
                        h.delete(p.clone());
                    }
                }
            }
            clear_sftp_selection(tm, tab_id.as_str());
        });
    }

    // Context menu → 查看 (read-only) / 编辑 (editable). Both load the file's
    // text into the built-in editor instead of an external app (#70).
    // SFTP remote-to-remote copy (#203): stage through a local temp directory,
    // then upload into the target session's current SFTP directory.
    {
        let sftp_handles = sftp_handles.clone();
        let weak = window.as_weak();
        window.on_sftp_copy_to_target(
            move |tab_id: SharedString, remote_path: SharedString, target_id: SharedString| {
                let Some(w) = weak.upgrade() else { return };
                let paths = vec![remote_path.to_string()];
                let dirs = terminal_sftp_paths(&w);
                let target_dir = dirs
                    .get(target_id.as_str())
                    .cloned()
                    .filter(|d| !d.is_empty())
                    .unwrap_or_else(|| "/".to_string());
                if let Ok(handles) = sftp_handles.lock() {
                    let Some(src) = handles.get(tab_id.as_str()) else {
                        return;
                    };
                    let Some(dst) = handles.get(target_id.as_str()) else {
                        return;
                    };
                    src.copy_to(paths, dst.commands.clone(), target_dir);
                    w.set_download_open(true);
                }
            },
        );
    }
    {
        let sftp_handles = sftp_handles.clone();
        let weak = window.as_weak();
        window.on_sftp_copy_selected_to_target(
            move |tab_id: SharedString, target_id: SharedString| {
                let Some(w) = weak.upgrade() else { return };
                let terminals = w.get_terminals();
                let Some(tm) = terminals.as_any().downcast_ref::<VecModel<TerminalState>>() else {
                    return;
                };
                let paths = collect_sftp_selected(tm, tab_id.as_str());
                if paths.is_empty() {
                    return;
                }
                let dirs = terminal_sftp_paths(&w);
                let target_dir = dirs
                    .get(target_id.as_str())
                    .cloned()
                    .filter(|d| !d.is_empty())
                    .unwrap_or_else(|| "/".to_string());
                if let Ok(handles) = sftp_handles.lock() {
                    let Some(src) = handles.get(tab_id.as_str()) else {
                        return;
                    };
                    let Some(dst) = handles.get(target_id.as_str()) else {
                        return;
                    };
                    src.copy_to(paths, dst.commands.clone(), target_dir);
                    w.set_download_open(true);
                }
                clear_sftp_selection(tm, tab_id.as_str());
            },
        );
    }

    // Remote copy / move inside one session (#611).
    {
        let remote_clip = remote_clip.clone();
        let weak = window.as_weak();
        window.on_sftp_copy_remote(move |tab_id: SharedString, path: SharedString| {
            let Some(w) = weak.upgrade() else { return };
            let path = path.to_string();
            if path.is_empty() {
                return;
            }
            // Snapshot the OS clipboard so a later local copy takes precedence
            // over this remote one (see `paste_source`).
            *remote_clip.borrow_mut() = Some(RemoteClip {
                tab_id: tab_id.to_string(),
                paths: vec![path.clone()],
                local_snapshot: clipboard_upload_paths(),
            });
            set_sftp_status(
                &w,
                &tab_id,
                &format!(
                    "{}: {} — {}",
                    t("已复制", "Copied"),
                    remote_name(&path),
                    t("可在远端目录粘贴", "paste it into a remote folder")
                ),
            );
        });
    }
    {
        let remote_clip = remote_clip.clone();
        let weak = window.as_weak();
        window.on_sftp_copy_remote_selected(move |tab_id: SharedString| {
            let Some(w) = weak.upgrade() else { return };
            let terminals = w.get_terminals();
            let Some(tm) = terminals.as_any().downcast_ref::<VecModel<TerminalState>>() else {
                return;
            };
            let paths = collect_sftp_selected(tm, tab_id.as_str());
            if paths.is_empty() {
                return;
            }
            let count = paths.len();
            *remote_clip.borrow_mut() = Some(RemoteClip {
                tab_id: tab_id.to_string(),
                paths,
                local_snapshot: clipboard_upload_paths(),
            });
            set_sftp_status(
                &w,
                &tab_id,
                &format!(
                    "{} {count} {} — {}",
                    t("已复制", "Copied"),
                    t("项", "items"),
                    t("可在远端目录粘贴", "paste them into a remote folder")
                ),
            );
        });
    }
    // A row dropped on a folder row: move it there (#611).
    {
        let sftp_handles = sftp_handles.clone();
        window.on_sftp_move_into(
            move |tab_id: SharedString, path: SharedString, dir: SharedString| {
                let (path, dir) = (path.to_string(), dir.to_string());
                if path.is_empty() || dir.is_empty() || path == dir {
                    return;
                }
                if let Ok(handles) = sftp_handles.lock() {
                    if let Some(h) = handles.get(tab_id.as_str()) {
                        h.move_into(vec![path], dir);
                    }
                }
            },
        );
    }
    {
        let sftp_handles = sftp_handles.clone();
        let weak = window.as_weak();
        window.on_sftp_move_selected_into(move |tab_id: SharedString, dir: SharedString| {
            let Some(w) = weak.upgrade() else { return };
            let dir = dir.to_string();
            if dir.is_empty() {
                return;
            }
            let terminals = w.get_terminals();
            let Some(tm) = terminals.as_any().downcast_ref::<VecModel<TerminalState>>() else {
                return;
            };
            let paths = collect_sftp_selected(tm, tab_id.as_str());
            if paths.is_empty() {
                return;
            }
            if let Ok(handles) = sftp_handles.lock() {
                if let Some(h) = handles.get(tab_id.as_str()) {
                    h.move_into(paths, dir);
                }
            }
            clear_sftp_selection(tm, tab_id.as_str());
        });
    }
    {
        let sftp_handles = sftp_handles.clone();
        window.on_sftp_view(move |tab_id: SharedString, path: SharedString| {
            if let Ok(handles) = sftp_handles.lock() {
                if let Some(h) = handles.get(tab_id.as_str()) {
                    h.read_text(path.to_string(), false);
                }
            }
        });
    }
    // Double-click on a file (#493): edit it if it is text, else download.
    {
        let sftp_handles = sftp_handles.clone();
        window.on_sftp_open_file(move |tab_id: SharedString, path: SharedString| {
            if let Ok(handles) = sftp_handles.lock() {
                if let Some(h) = handles.get(tab_id.as_str()) {
                    h.open_or_download(path.to_string());
                }
            }
        });
    }
    {
        let sftp_handles = sftp_handles.clone();
        window.on_sftp_edit(move |tab_id: SharedString, path: SharedString| {
            if let Ok(handles) = sftp_handles.lock() {
                if let Some(h) = handles.get(tab_id.as_str()) {
                    h.read_text(path.to_string(), true);
                }
            }
        });
    }
    // Open / edit with an external program (#81): download to a temp file and
    // hand it to the OS default app. Edit mode watches the temp copy and
    // re-uploads on every change.
    {
        let sftp_handles = sftp_handles.clone();
        window.on_sftp_open_external(move |tab_id: SharedString, path: SharedString| {
            if let Ok(handles) = sftp_handles.lock() {
                if let Some(h) = handles.get(tab_id.as_str()) {
                    h.open_temp(path.to_string(), false);
                }
            }
        });
    }
    {
        let sftp_handles = sftp_handles.clone();
        window.on_sftp_edit_external(move |tab_id: SharedString, path: SharedString| {
            if let Ok(handles) = sftp_handles.lock() {
                if let Some(h) = handles.get(tab_id.as_str()) {
                    h.open_temp(path.to_string(), true);
                }
            }
        });
    }
    // "Choose program…" (#553): the program for this file only. Windows shows
    // its own "Open with" list for the file's extension once the copy is
    // downloaded; elsewhere a program is picked here first. Settings › SFTP
    // keeps the default editor; this never changes it.
    {
        let sftp_handles = sftp_handles.clone();
        let weak = window.as_weak();
        window.on_sftp_open_with(move |tab_id: SharedString, path: SharedString, edit: bool| {
            let with = if cfg!(windows) {
                crate::sftp::OpenWith::Choose
            } else {
                let Some(program) = super::DialogOwner::of_weak(&weak).file().pick_file() else {
                    return;
                };
                crate::sftp::OpenWith::Program(program.to_string_lossy().to_string())
            };
            if let Ok(handles) = sftp_handles.lock() {
                if let Some(h) = handles.get(tab_id.as_str()) {
                    h.open_temp_with(path.to_string(), edit, with);
                }
            }
        });
    }

    // Context-menu extensions (#69): one prompt dialog covers rename / chmod /
    // mkdir / touch; copy-path goes straight to the system clipboard.
    {
        let sftp_handles = sftp_handles.clone();
        window.on_sftp_prompt_submit(
            move |tab_id: SharedString,
                  kind: SharedString,
                  target: SharedString,
                  value: SharedString| {
                let value = value.to_string();
                let value = value.trim();
                if value.is_empty() {
                    return;
                }
                let target = target.to_string();
                let handles = match sftp_handles.lock() {
                    Ok(h) => h,
                    Err(_) => return,
                };
                let Some(h) = handles.get(tab_id.as_str()) else {
                    return;
                };
                match kind.as_str() {
                    "rename" => {
                        let to =
                            format!("{}/{}", parent_path(&target).trim_end_matches('/'), value);
                        h.rename(target, to);
                    }
                    "mkdir" => {
                        h.mkdir(format!("{}/{}", target.trim_end_matches('/'), value));
                    }
                    "touch" => {
                        h.touch(format!("{}/{}", target.trim_end_matches('/'), value));
                    }
                    _ => {}
                }
            },
        );
    }
    {
        // Run on a spawned thread, NOT the Slint UI thread. clipboard_set_text
        // (arboard) can block when the OS clipboard is held by another process
        // (Windows OpenClipboard / Wayland wait()); doing it synchronously here
        // freezes the whole UI event loop (#sftp-copy-path-freeze). Every other
        // caller in app.rs wraps clipboard writes in std::thread::spawn — this
        // one was the only outlier.
        window.on_sftp_copy_path(move |path: SharedString| {
            std::thread::spawn(move || clipboard_set_text(path.to_string()));
        });
    }

    // Visual chmod dialog (#84): decompose the current mode into nine bools on
    // open, recompose on apply (Slint has no bitwise ops).
    {
        let weak = window.as_weak();
        window.on_sftp_chmod_open(
            move |tab: SharedString, path: SharedString, name: SharedString, mode: i32| {
                let Some(w) = weak.upgrade() else { return };
                let m = mode as u32;
                w.set_chmod_tab(tab);
                w.set_chmod_path(path);
                w.set_chmod_name(name);
                w.set_chmod_or(m & 0o400 != 0);
                w.set_chmod_ow(m & 0o200 != 0);
                w.set_chmod_ox(m & 0o100 != 0);
                w.set_chmod_gr(m & 0o040 != 0);
                w.set_chmod_gw(m & 0o020 != 0);
                w.set_chmod_gx(m & 0o010 != 0);
                w.set_chmod_tr(m & 0o004 != 0);
                w.set_chmod_tw(m & 0o002 != 0);
                w.set_chmod_tx(m & 0o001 != 0);
                w.set_chmod_open(true);
            },
        );
    }
    {
        let sftp_handles = sftp_handles.clone();
        let weak = window.as_weak();
        window.on_sftp_chmod_apply(move || {
            let Some(w) = weak.upgrade() else { return };
            let mode = (w.get_chmod_or() as u32) << 8
                | (w.get_chmod_ow() as u32) << 7
                | (w.get_chmod_ox() as u32) << 6
                | (w.get_chmod_gr() as u32) << 5
                | (w.get_chmod_gw() as u32) << 4
                | (w.get_chmod_gx() as u32) << 3
                | (w.get_chmod_tr() as u32) << 2
                | (w.get_chmod_tw() as u32) << 1
                | (w.get_chmod_tx() as u32);
            let path = w.get_chmod_path().to_string();
            let tab = w.get_chmod_tab().to_string();
            if let Ok(handles) = sftp_handles.lock() {
                if let Some(h) = handles.get(&tab) {
                    h.chmod(path, mode);
                }
            }
        });
    }

    // Split (dual-pane) view: local browsing + two-way transfers.
    wire_sftp_split_callbacks(window, &sftp_handles);

    // Built-in editor (#70), detached-window mode. Editor tabs (#494) are
    // wired in editor_tabs::wire_editor_tabs.
    wire_editor_window(editor, sftp_handles);
}

// ---------------------------------------------------------------------------
// Raw keystroke forwarding and PTY resize
// ---------------------------------------------------------------------------

// ---------------------------------------------------------------------------
// Upload helpers shared by the upload button and paste-to-upload (#508)
// ---------------------------------------------------------------------------

/// Session-sync upload (#sync): when both the sync toggle and the "sync
/// upload" setting are on, every other online session also receives the
/// upload, each into *its own* current SFTP directory (paths differ between
/// sessions, e.g. /home/jeff vs /home/root). Empty otherwise.
fn upload_sync_targets(
    w: &AppWindow,
    sftp_handles: &SftpHandles,
    tab_id: &str,
) -> Vec<(String, String)> {
    if w.invoke_excluded(tab_id.into()) || !(w.get_sync_input() && w.get_sync_upload_enabled()) {
        return Vec::new();
    }
    let paths = terminal_sftp_paths(w);
    let Ok(handles) = sftp_handles.lock() else {
        return Vec::new();
    };
    handles
        .keys()
        .filter(|id| id.as_str() != tab_id && !w.invoke_excluded(id.as_str().into()))
        .filter_map(|id| paths.get(id).map(|dir| (id.clone(), dir.clone())))
        .filter(|(_, dir)| !dir.is_empty())
        .collect()
}

/// The files and folders on the OS clipboard (Explorer / Finder / an IDE's
/// "Copy"), or nothing when it holds no file list.
fn clipboard_upload_paths() -> Vec<std::path::PathBuf> {
    let listed = arboard::Clipboard::new()
        .and_then(|mut clipboard| clipboard.get().file_list())
        .unwrap_or_default();
    upload_candidates(listed, |path| path.exists())
}

/// Keep the paths that still exist, in order, without duplicates.
fn upload_candidates(
    paths: Vec<std::path::PathBuf>,
    exists: impl Fn(&std::path::Path) -> bool,
) -> Vec<std::path::PathBuf> {
    let mut seen = std::collections::HashSet::new();
    paths
        .into_iter()
        .filter(|path| exists(path) && seen.insert(path.clone()))
        .collect()
}

/// The first path's name and how many more paths follow.
fn upload_summary_parts(paths: &[std::path::PathBuf]) -> Option<(String, usize)> {
    let first = paths.first()?;
    let name = first
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| first.to_string_lossy().into_owned());
    Some((name, paths.len() - 1))
}

/// "app.jar" for one path; "app.jar and 2 more" / "app.jar 等 3 项" for several.
fn upload_summary(paths: &[std::path::PathBuf]) -> String {
    match upload_summary_parts(paths) {
        None => String::new(),
        Some((name, 0)) => name,
        Some((name, more)) if crate::i18n::is_en() => format!("{name} and {more} more"),
        Some((name, more)) => format!("{name} 等 {} 项", more + 1),
    }
}

/// Last path component of a remote path, for status messages.
pub(super) fn remote_name(path: &str) -> &str {
    path.trim_end_matches('/').rsplit('/').next().unwrap_or(path)
}

/// Paste remote entries that were copied with the list's Copy (#611). Same
/// session → `CopyWithin`; a tab that copied into this one → the existing
/// cross-session `CopyTo`.
fn paste_remote(w: &AppWindow, handles: &SftpHandles, tab_id: &str, dir: &str, clip: &RemoteClip) {
    let Ok(handles) = handles.lock() else { return };
    let Some(src) = handles.get(clip.tab_id.as_str()) else {
        set_sftp_status(
            w,
            tab_id,
            t(
                "复制来源的会话已关闭，请重新复制后再粘贴。",
                "The session those items were copied from is closed; copy them again.",
            ),
        );
        return;
    };
    let count = clip.paths.len();
    if clip.tab_id == tab_id {
        src.copy_within(clip.paths.clone(), dir.to_string());
    } else {
        let Some(dst) = handles.get(tab_id) else { return };
        src.copy_to(clip.paths.clone(), dst.commands.clone(), dir.to_string());
    }
    w.set_download_open(true);
    set_sftp_status(
        w,
        tab_id,
        &format!(
            "{} {} {} → {dir}",
            t("正在粘贴", "Pasting"),
            count,
            t("项", "items")
        ),
    );
}


/// Show `message` in the SFTP status line of `tab_id`.
pub(super) fn set_sftp_status(w: &AppWindow, tab_id: &str, message: &str) {
    use slint::Model as _;
    let terminals = w.get_terminals();
    for i in 0..terminals.row_count() {
        if let Some(mut row) = terminals.row_data(i) {
            if row.id.as_str() == tab_id {
                row.sftp_status = message.into();
                terminals.set_row_data(i, row);
                return;
            }
        }
    }
}

/// Remote name filter edited (split view): republish the matches from the full
/// listing kept in the tab, re-applying the current sort order. The checked set
/// is cleared, because a hidden checked row would otherwise keep the toolbar
/// count alive without being part of the batch actions.
pub(super) fn set_remote_filter(w: &AppWindow, tab_id: &str, text: &str) {
    let terminals = w.get_terminals();
    let Some(model) = terminals.as_any().downcast_ref::<VecModel<TerminalState>>() else {
        return;
    };
    update_terminal_row(model, tab_id, |row| {
        let mut all: Vec<SftpEntry> = (0..row.sftp_all_entries.row_count())
            .filter_map(|i| row.sftp_all_entries.row_data(i))
            .collect();
        let key = row.sftp_sort_key.to_string();
        for entry in &mut all {
            entry.selected = false;
        }
        let shown = filtered_sftp_entries(&all, &key, row.sftp_sort_dir, text);
        row.sftp_filter = text.to_string().into();
        row.sftp_all_entries = ModelRc::from(Rc::new(VecModel::from(all)));
        row.sftp_entries = ModelRc::from(Rc::new(VecModel::from(shown)));
        row.sftp_selected_count = 0;
    });
}


#[cfg(test)]
mod paste_upload_tests {
    use super::{
        conflicting_names, paste_source, remote_name, upload_candidates, upload_summary_parts,
        PasteSource, RemoteClip,
    };
    use std::path::PathBuf;

    fn clip(paths: &[&str], snapshot: &[&str]) -> RemoteClip {
        RemoteClip {
            tab_id: "tab".into(),
            paths: paths.iter().map(|p| p.to_string()).collect(),
            local_snapshot: snapshot.iter().map(PathBuf::from).collect(),
        }
    }

    /// #611: a remote copy is pasted back, unless the OS clipboard moved on.
    #[test]
    fn paste_prefers_the_newest_clipboard() {
        let remote = clip(&["/srv/a.txt"], &[]);
        // Nothing copied locally before or since: the remote entries win.
        assert_eq!(paste_source(Some(&remote), &[]), PasteSource::Remote);
        // Same local file list as at copy time: still the remote entries.
        let with_snapshot = clip(&["/srv/a.txt"], &["/tmp/local.txt"]);
        assert_eq!(
            paste_source(Some(&with_snapshot), &[PathBuf::from("/tmp/local.txt")]),
            PasteSource::Remote
        );
        // A different (newer) local copy takes over.
        assert_eq!(
            paste_source(Some(&with_snapshot), &[PathBuf::from("/tmp/other.txt")]),
            PasteSource::LocalFiles
        );
        // No remote copy: behave like #508.
        assert_eq!(
            paste_source(None, &[PathBuf::from("/tmp/local.txt")]),
            PasteSource::LocalFiles
        );
        assert_eq!(paste_source(None, &[]), PasteSource::Nothing);
    }

    #[test]
    fn remote_names_drop_the_directory_and_trailing_slash() {
        assert_eq!(remote_name("/srv/app/logs"), "logs");
        assert_eq!(remote_name("/srv/app/logs/"), "logs");
        assert_eq!(remote_name("/logs"), "logs");
        assert_eq!(remote_name("logs"), "logs");
    }

    /// Real OS clipboard: copy two files as a file list (what Explorer /
    /// Finder do) and read them back. Touches the clipboard, so ignored by
    /// default: `cargo test -- --ignored clipboard_file_list_round_trip`.
    #[test]
    #[ignore]
    fn clipboard_file_list_round_trip() {
        let dir = std::env::temp_dir().join(format!("kimi-terminal-paste-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let a = dir.join("app.jar");
        let b = dir.join("conf");
        std::fs::write(&a, b"jar").unwrap();
        std::fs::create_dir_all(&b).unwrap();
        let mut clipboard = arboard::Clipboard::new().unwrap();
        let saved_text = clipboard.get_text().ok();
        clipboard.set().file_list(&[&a, &b]).unwrap();
        let read = super::clipboard_upload_paths();
        // Put the user's clipboard text back before asserting.
        if let Some(text) = saved_text {
            let _ = clipboard.set_text(text);
        }
        let _ = std::fs::remove_dir_all(&dir);
        let names: Vec<_> = read.iter().filter_map(|p| p.file_name()).collect();
        assert_eq!(names, ["app.jar", "conf"], "{read:?}");
    }

    #[test]
    fn candidates_keep_existing_paths_in_order_without_duplicates() {
        let paths = vec![
            PathBuf::from("C:/build/app.jar"),
            PathBuf::from("C:/gone.txt"),
            PathBuf::from("C:/build/conf"),
            PathBuf::from("C:/build/app.jar"),
        ];
        let kept = upload_candidates(paths, |p| !p.ends_with("gone.txt"));
        assert_eq!(
            kept,
            [PathBuf::from("C:/build/app.jar"), PathBuf::from("C:/build/conf")]
        );
        assert!(upload_candidates(Vec::new(), |_| true).is_empty());
    }

    #[test]
    fn summary_names_the_first_file_and_counts_the_rest() {
        assert_eq!(upload_summary_parts(&[]), None);
        assert_eq!(
            upload_summary_parts(&[PathBuf::from("/a/app.jar")]),
            Some(("app.jar".to_string(), 0))
        );
        assert_eq!(
            upload_summary_parts(&[
                PathBuf::from("/a/app.jar"),
                PathBuf::from("/a/b"),
                PathBuf::from("c"),
            ]),
            Some(("app.jar".to_string(), 2))
        );
    }

    #[test]
    fn upload_clashes_only_match_existing_top_level_names() {
        let existing = vec!["a.txt".to_string(), "docs".to_string()];
        // A file or a folder with the same name both count.
        assert_eq!(
            conflicting_names(
                &[PathBuf::from("/x/a.txt"), PathBuf::from("/x/docs")],
                &existing
            ),
            ["a.txt".to_string(), "docs".to_string()]
        );
        // A single file picked from a subfolder still lands under its own name,
        // so that is what the clash check compares.
        assert_eq!(
            conflicting_names(&[PathBuf::from("/x/nested/a.txt")], &existing),
            ["a.txt".to_string()]
        );
        assert!(conflicting_names(&[PathBuf::from("/x/b.txt")], &existing).is_empty());
        // The server may be case-sensitive, so the check stays exact.
        assert!(conflicting_names(&[PathBuf::from("/x/A.TXT")], &existing).is_empty());
        // The same name twice asks once.
        assert_eq!(
            conflicting_names(
                &[PathBuf::from("/x/a.txt"), PathBuf::from("/y/a.txt")],
                &existing
            ),
            ["a.txt".to_string()]
        );
    }
}
