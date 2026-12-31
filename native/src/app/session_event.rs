use super::*;

pub(super) enum TabConnection {
    Connecting,
    Connected,
    Disconnected,
}

/// Keep the live tab and each split pane's snapshot in sync, including on
/// reconnect. A pending connection is distinct from a closed session.
pub(super) fn set_tab_connection(win: &AppWindow, tab_id: &str, state: TabConnection) {
    let (connecting, connected) = match state {
        TabConnection::Connecting => (true, false),
        TabConnection::Connected => (false, true),
        TabConnection::Disconnected => (false, false),
    };
    let apply = |model: &VecModel<TabInfo>| {
        for i in 0..model.row_count() {
            if let Some(mut row) = model.row_data(i) {
                if row.id.as_str() == tab_id {
                    if row.connected != connected || row.connecting != connecting {
                        row.connecting = connecting;
                        row.connected = connected;
                        if connected {
                            row.connected_at = super::tab_tools::now();
                        }
                        model.set_row_data(i, row);
                    }
                    return;
                }
            }
        }
    };
    if let Some(model) = win
        .get_tabs()
        .as_any()
        .downcast_ref::<VecModel<TabInfo>>()
    {
        apply(model);
    }
    if let Some(panes) = win
        .get_panes()
        .as_any()
        .downcast_ref::<VecModel<PaneInfo>>()
    {
        for i in 0..panes.row_count() {
            let Some(pane) = panes.row_data(i) else {
                continue;
            };
            if let Some(tabs) = pane.tabs.as_any().downcast_ref::<VecModel<TabInfo>>() {
                apply(tabs);
            }
        }
    }
    if win.get_sync_input() {
        win.invoke_broadcast_refresh();
    }
}

pub(super) fn apply_session_event_to_window(
    win: &AppWindow,
    editor: &EditorWindow,
    window_id: u64,
    tab_id: &str,
    event: SessionEvent,
    bufs: &TermBuffers,
    gates: &RenderGates,
    statuses: &TabStatuses,
) {
    let terminals_rc = win.get_terminals();
    let terminals = terminals_rc
        .as_any()
        .downcast_ref::<VecModel<TerminalState>>()
        .expect("terminals model must be a VecModel");

    let update_terminal = |mutator: &dyn Fn(&mut TerminalState)| {
        for i in 0..terminals.row_count() {
            if let Some(mut row) = terminals.row_data(i) {
                if row.id.as_str() == tab_id {
                    mutator(&mut row);
                    terminals.set_row_data(i, row);
                    break;
                }
            }
        }
    };

    match event {
        SessionEvent::Status(status) => {
            update_terminal(&|t| { t.connect_failed = false; t.status = status.clone().into(); });
        }
        SessionEvent::Output(chunk) => {
            // Synthetic Output (disconnect hint, editor error, …) — rare, already
            // on the UI thread. Live shell output is ingested on the pump thread.
            ingest_local_terminal_output(bufs, tab_id, chunk.as_bytes());
            request_tab_render_from_ui(win.as_weak(), tab_id, bufs, gates);
        }
        SessionEvent::InterruptEpoch(_) => {}
        SessionEvent::Connected => {
            collapse_home_after_connect(win, tab_id);
            set_tab_connection(win, tab_id, TabConnection::Connected);
            update_terminal(&|t| { t.connect_failed = false; t.status = crate::i18n::t("已连接", "Connected").into(); });
            if let Some(st) = statuses.lock().unwrap().get_mut(tab_id) {
                st.state = 1;
            }
        }
        SessionEvent::Closed(reason) => {
            let failed_to_connect = statuses.lock().unwrap().get(tab_id).is_some_and(|s| s.state == 0);
            let is_serial = statuses
                .lock()
                .unwrap()
                .get(tab_id)
                .is_some_and(|status| status.serial_session.is_some());
            if let Some(h) = crate::app::term_buf(bufs, tab_id) {
                let mut b = h.lock().unwrap();
                if let Some(log) = b.session_log.as_mut() {
                    log.note(&format!("disconnected: {reason}"));
                }
            }
            // Keep a serial capture untouched, including its viewport. Report
            // the disconnect in the status strip, not in the device's output.
            if !is_serial {
                // Print the hint into the terminal itself (FinalShell-style), via a
                // synthetic Output event so it reuses the normal render path (#79).
                apply_session_event_to_window(
                    win,
                    editor,
                    window_id,
                    tab_id,
                    SessionEvent::Output(format!(
                        "\r\n\x1b[31m{}{}\x1b[0m\r\n",
                        if failed_to_connect {
                            format!("{}\r\n{}\r\n", crate::i18n::t("连不上，本耄也很烦", "Hiss! Connection failed"),
                                reason.chars().filter(|c| !c.is_control()).take(512).collect::<String>())
                        } else { String::new() },
                        crate::i18n::t(
                            "连接已断开,按 Enter 重新连接",
                            "Disconnected — press Enter to reconnect"
                        )
                    )),
                    bufs,
                    gates,
                    statuses,
                );
            }
            set_tab_connection(win, tab_id, TabConnection::Disconnected);
            update_terminal(&|t| {
                t.connect_failed = failed_to_connect;
                let label = if failed_to_connect {
                    crate::i18n::t("连不上，本耄也很烦", "Hiss! Connection failed")
                } else { crate::i18n::t("已断开", "Disconnected") };
                t.status = format!("{label} — {reason}").into()
            });
            if let Some(st) = statuses.lock().unwrap().get_mut(tab_id) {
                st.state = 2;
                st.serial_stopping = false;
            }
        }
        SessionEvent::TunnelUpdate(rows) => {
            let items = rows
                .into_iter()
                .map(|r| TunnelInfo {
                    id: r.id.into(),
                    name: r.name.into(),
                    kind: r.kind.clone().into(),
                    bind: format!("{}:{}", r.bind_addr, r.bind_port).into(),
                    target: if r.kind == "dynamic" {
                        "SOCKS5".into()
                    } else if r.host.is_empty() || r.host_port == 0 {
                        "".into()
                    } else {
                        format!("{}:{}", r.host, r.host_port).into()
                    },
                    status: r.status.into(),
                    active: r.active,
                })
                .collect::<Vec<_>>();
            update_terminal(&|t| {
                t.tunnels = ModelRc::from(std::rc::Rc::new(VecModel::from(items.clone())));
            });
        }

        // --- SFTP events ---------------------------------------------------
        SessionEvent::CwdChanged(path) => {
            // Just update the displayed path; the pump thread already sent
            // SftpCommand::ListDir so a SftpEntries event is inbound.
            update_terminal(&|t| {
                t.sftp_path = path.clone().into();
                t.sftp_loading = true;
            });
        }
        SessionEvent::SftpEntries { path, entries } => {
            let mut slint_entries: Vec<SftpEntry> = entries
                .iter()
                .map(|e| SftpEntry {
                    name: e.name.clone().into(),
                    full_path: e.full_path.clone().into(),
                    is_dir: e.is_dir,
                    size: if e.is_dir {
                        "".into()
                    } else {
                        format_size(e.size).into()
                    },
                    size_bytes: e.size as f32,
                    modified: format_mtime(e.modified).into(),
                    modified_ts: e.modified as f32,
                    mode: (e.mode & 0o7777) as i32,
                    file_type: match e.file_type.as_str() {
                        "directory" => crate::i18n::t("文件夹", "Folder"),
                        "symlink" => crate::i18n::t("符号链接", "Symbolic link"),
                        "socket" => crate::i18n::t("套接字", "Socket"),
                        "block-device" => crate::i18n::t("块设备", "Block device"),
                        "character-device" => crate::i18n::t("字符设备", "Character device"),
                        "fifo" => crate::i18n::t("管道", "FIFO"),
                        _ => crate::i18n::t("文件", "File"),
                    }
                    .into(),
                    permissions: crate::ssh::format_permissions(e.permissions_mode).into(),
                    permissions_mode: e.permissions_mode as i32,
                    // Unresolved owner/group stay blank instead of flashing the
                    // raw uid/gid numbers — names land on the follow-up paint.
                    owner: e.owner.clone().unwrap_or_default().into(),
                    group: e.group.clone().unwrap_or_default().into(),
                    selected: false,
                })
                .collect();
            let (sort_key, sort_dir, filter) = (0..terminals.row_count())
                .find_map(|i| {
                    let row = terminals.row_data(i)?;
                    (row.id.as_str() == tab_id).then(|| {
                        (
                            row.sftp_sort_key.to_string(),
                            row.sftp_sort_dir,
                            row.sftp_filter.to_string(),
                        )
                    })
                })
                .unwrap_or_default();
            sort_sftp_entries(&mut slint_entries, &sort_key, sort_dir);
            // Keep the full listing so the name filter can be edited without
            // another round trip to the server.
            let all_entries =
                ModelRc::from(std::rc::Rc::new(VecModel::from(slint_entries.clone())));
            let shown = filter_entries(&slint_entries, &filter);
            let model = ModelRc::from(std::rc::Rc::new(VecModel::from(shown)));
            update_terminal(&|t| {
                t.sftp_path = path.clone().into();
                t.sftp_all_entries = all_entries.clone();
                t.sftp_entries = model.clone();
                t.sftp_loading = false;
                // Reset the multi-select counter (#sftp-entries-selection).
                // Every entry above is built with `selected: false`, so the
                // rebuilt list is visually unchecked — but `sftp_selected_count`
                // is a *separate* field on the tab row and is NOT derived from
                // the entries, so it silently kept its stale value (e.g. "2")
                // and the toolbar's count label plus the batch download/delete
                // buttons stayed on screen until the user ticked a checkbox to
                // force a recount.
                // Clearing it here — where the list is actually rebuilt — fixes
                // every path that reloads a directory at once: upload (both the
                // SFTP panel button and shell drag-and-drop end in a `list_dir`
                // + `SftpEntries` once the transfer finishes), download, delete,
                // rename, mkdir, navigate and manual refresh. Future reload
                // paths are covered automatically instead of needing another
                // per-callback patch like the earlier `on_sftp_refresh` fix.
                // NOTE: sorting is deliberately unaffected — it goes through
                // `sorted_sftp_entries_from_model` in sftp_callbacks.rs, which
                // re-sorts the existing rows and must preserve the selection.
                t.sftp_selected_count = 0;
            });
            // The folder really opened: record it in this session's recent
            // folders and update the bookmark star for the new path (#500).
            win.invoke_sftp_record_visit(tab_id.into(), path.clone().into());
        }
        SessionEvent::SftpDirPeek { path, names } => {
            // Path completion: only the popup changes; the panel stays put.
            update_terminal(&|t| apply_remote_peek(t, &path, &names));
        }
        SessionEvent::SftpStatus(msg) => {
            update_terminal(&|t| t.sftp_status = msg.clone().into());
        }
        SessionEvent::SftpError(msg) => {
            // Show the reason and stop the spinner; leave the current listing in
            // place so a failed navigation doesn't blank the panel (#112).
            update_terminal(&|t| {
                t.sftp_status = msg.clone().into();
                t.sftp_loading = false;
            });
        }
        SessionEvent::SftpFileText {
            path,
            name,
            content,
            edit,
            error,
        } => {
            if error.is_empty() {
                // Open the built-in viewer/editor (#70): as an editor tab in
                // this window or in the detached editor window, per
                // Settings → SFTP (#494).
                if win.get_editor_embedded() {
                    win.invoke_open_editor_tab(
                        tab_id.into(),
                        path.into(),
                        name.into(),
                        content.into(),
                        !edit,
                    );
                } else {
                    open_document(editor, tab_id, path, name, content, edit);
                }
            } else {
                // Couldn't open as text. The SFTP status line alone is easy to
                // miss (looks like "nothing happened"), so also print the reason
                // into the terminal via a synthetic Output event (#70).
                apply_session_event_to_window(
                    win,
                    editor,
                    window_id,
                    tab_id,
                    SessionEvent::Output(format!(
                        "\r\n[kimi-terminal] {} {}: {}\r\n",
                        crate::i18n::t("无法打开", "Cannot open"),
                        name,
                        error
                    )),
                    bufs,
                    gates,
                    statuses,
                );
                update_terminal(&|t| t.sftp_status = error.clone().into());
            }
        }
        SessionEvent::SftpDownloadInstead { path } => {
            // Double-clicked file that isn't editable text (#493): run the
            // regular download, exactly as the Download menu entry would.
            win.invoke_sftp_download(tab_id.into(), path.into());
        }
        SessionEvent::LocalFilesChanged { path } => {
            // A download finished writing into a local folder. If the split
            // view's local pane is showing that folder, re-read it so the new
            // files appear without a manual refresh.
            let showing = (0..terminals.row_count()).any(|i| {
                terminals
                    .row_data(i)
                    .is_some_and(|row| {
                        row.id.as_str() == tab_id && same_dir(row.sftp_local_path.as_str(), &path)
                    })
            });
            if showing {
                load_dir(win, tab_id, std::path::PathBuf::from(&path));
            }
        }
        SessionEvent::SftpTransfer {
            id,
            name,
            is_upload,
            transferred,
            total,
            state,
            msg,
            sampled_at,
            route,
        } => {
            let speeds = NEW_WINDOW_CORE.with(|slot| {
                slot.borrow().as_ref().and_then(|core| {
                    core.window_states
                        .borrow()
                        .get(&window_id)
                        .map(|state| state.transfer_speeds.clone())
                })
            });
            // O(1) id → row lookup; folder batches emit thousands of these
            // events, so a linear scan per event would be quadratic.
            let row_index = NEW_WINDOW_CORE.with(|slot| {
                slot.borrow().as_ref().and_then(|core| {
                    core.window_states
                        .borrow()
                        .get(&window_id)
                        .map(|state| state.transfer_row_index.clone())
                })
            });
            let speed = speeds
                .map(|speeds| speeds.observe(&id, transferred, state, sampled_at))
                .unwrap_or_default();
            let detail = match state {
                // On error, show the actual message when we have one.
                2 => {
                    if msg.is_empty() {
                        t("失败", "Failed").to_string()
                    } else {
                        msg
                    }
                }
                1 => t("本耄已经帮你搬完了", "Done").to_string(),
                3 => t("排队等待中", "Queued").to_string(),
                // User-cancelled transfer (#100).
                4 => t("已取消", "Cancelled").to_string(),
                _ => {
                    if total > 0 {
                        format!("{}/{}", format_size(transferred), format_size(total))
                    } else {
                        format_size(transferred)
                    }
                }
            };
            let percent = if state == 1 {
                1.0
            } else if total > 0 {
                (transferred as f32 / total as f32).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let mut rec = TransferInfo {
                id: id.clone().into(),
                name: name.into(),
                detail: detail.into(),
                speed,
                percent,
                state: state as i32,
                is_upload,
                ..Default::default()
            };
            if let Some(model) = win
                .get_transfers()
                .as_any()
                .downcast_ref::<VecModel<TransferInfo>>()
            {
                // Trust the index only while it still points at this id.
                let located = row_index.as_ref().and_then(|m| {
                    let idx = *m.borrow().get(&id)?;
                    model
                        .row_data(idx)
                        .map(|r| r.id.as_str() == id.as_str())
                        .unwrap_or(false)
                        .then_some(idx)
                });
                // Track state transitions instead of scanning the full history on each chunk.
                let previous = located.and_then(|i| model.row_data(i));
                let delta = i32::from(matches!(state, 0 | 3))
                    - i32::from(previous.as_ref().is_some_and(|r| matches!(r.state, 0 | 3)));
                if delta != 0 {
                    let count = (win.get_active_transfer_count() + delta).max(0);
                    win.set_active_transfer_count(count);
                    win.set_has_active_transfers(count > 0);
                }
                if let Some(route) = route {
                    rec.local_path = route.local.into();
                    rec.remote_path = route.remote.into();
                    rec.tab_id = tab_id.into();
                } else if let Some(prev) = previous {
                    rec.local_path = prev.local_path;
                    rec.remote_path = prev.remote_path;
                    rec.tab_id = prev.tab_id;
                }
                match located {
                    Some(i) => model.set_row_data(i, rec),
                    None => {
                        // ReverseModel presents newest-first without shifting the index.
                        if let Some(m) = &row_index {
                            index_new_row(&mut m.borrow_mut(), &id);
                        }
                        model.push(rec);
                    }
                }
            }
        }
        SessionEvent::HostKeyPrompt {
            host,
            port,
            key_type,
            fingerprint,
            changed,
            responder,
        } => {
            enqueue_hostkey_prompt(
                win,
                window_id,
                host,
                port,
                key_type,
                fingerprint,
                changed,
                responder,
            );
        }
        SessionEvent::CredentialPrompt {
            session_id,
            host,
            user,
            need_user,
            need_password,
            responder,
        } => {
            enqueue_cred_prompt(
                win,
                window_id,
                session_id,
                host,
                user,
                need_user,
                need_password,
                responder,
            );
        }
        SessionEvent::MfaPrompt {
            session_id,
            host,
            prompt,
            echo,
            responder,
        } => {
            enqueue_mfa_prompt(win, window_id, session_id, host, prompt, echo, responder);
        }
        SessionEvent::CommandRan(cmd) => {
            // A command typed directly in the terminal, captured via the shell
            // hook (#113). Record it in the same command-box history, reusing the
            // de-dup/move-to-end logic, and refresh the model.
            HISTORY_STORE.with(|s| {
                if let Some(store) = s.borrow().as_ref() {
                    {
                        let mut st = store.borrow_mut();
                        st.push_command_history(cmd);
                        let _ = st.save();
                    }
                }
            });
        }
    }
}

thread_local! {
    /// The config store, made reachable from the Slint-thread event handler so
    /// terminal-captured commands (#113) can be appended to history. Set once at
    /// startup; only touched on the Slint event-loop thread.
    pub(super) static HISTORY_STORE: RefCell<Option<Rc<RefCell<ConfigStore>>>> = const { RefCell::new(None) };
}

// ---------------------------------------------------------------------------
// Host-key confirmation (#109-5)
// ---------------------------------------------------------------------------

thread_local! {
    /// Prompts awaiting a decision; the front one is shown. Lives on the Slint
    /// event-loop thread (all access is from there).
    pub(super) static HOSTKEY_QUEUE: RefCell<VecDeque<PendingHostKey>> = RefCell::new(VecDeque::new());
    /// host:port → decision, remembered for this run so a duplicate prompt
    /// (second connection to the same host) is answered without a new dialog.
    pub(super) static HOSTKEY_DECIDED: RefCell<HashMap<String, bool>> = RefCell::new(HashMap::new());
}

/// Store append positions, independent of the newest-first display order.
fn index_new_row(index: &mut HashMap<String, usize>, id: &str) {
    index.insert(id.to_string(), index.len());
}

#[cfg(test)]
mod transfer_row_index_tests {
    use super::*;

    #[test]
    fn new_rows_preserve_indices_and_render_newest_first() {
        let mut index = HashMap::new();
        index_new_row(&mut index, "a");
        index_new_row(&mut index, "b");
        index_new_row(&mut index, "c");
        assert_eq!(index.get("c"), Some(&2));
        assert_eq!(index.get("b"), Some(&1));
        assert_eq!(index.get("a"), Some(&0));
        let backing = Rc::new(VecModel::from(vec!["a", "b", "c"]));
        let view = slint::ReverseModel::new(backing);
        assert_eq!(view.row_data(0), Some("c"));
        assert_eq!(view.row_data(2), Some("a"));
    }

    #[test]
    fn clearing_drops_every_index() {
        let mut index = HashMap::new();
        index_new_row(&mut index, "a");
        index_new_row(&mut index, "b");
        index.clear();
        assert!(index.is_empty());
    }
}
