//! View-only sorting, per-window selection, and saved favorites for Quick Connect.
use super::*;

pub(super) fn sort_rows(rows: &mut [SessionInfo], mode: i32) {
    if !matches!(mode, 1 | 2) {
        return;
    }
    // A header lives on the first session of each folder. Keep it there
    // without touching folder order, manual order on disk, or generated rows.
    for group in rows.chunk_by_mut(|a, b| a.group == b.group) {
        if group.len() < 2 || group[0].builtin {
            continue;
        }
        let header = std::mem::take(&mut group[0].group_header);
        group.sort_by_cached_key(|row| {
            if mode == 1 {
                (row.name.to_lowercase(), 0)
            } else {
                (row.host.to_lowercase(), row.port)
            }
        });
        group[0].group_header = header;
    }
}

fn selected_group(rows: impl Iterator<Item = SessionInfo>, path: &str) -> VecDeque<SharedString> {
    rows.filter(|row| !row.builtin && row.pickable && group_in_subtree(row.group.as_str(), path))
        .map(|row| row.id)
        .collect()
}

fn open_next(weak: slint::Weak<AppWindow>, mut ids: VecDeque<SharedString>) {
    let Some(w) = weak.upgrade() else { return };
    // Keep the normal login, key verification and duplicate-click checks.
    // Leave space for the UI to paint between launches and wait for prompts.
    if !w.get_hostkey_prompt_open() && !w.get_cred_prompt_open() && !w.get_mfa_prompt_open() {
        if let Some(id) = ids.pop_front() {
            w.invoke_connect_session(id);
        }
    }
    if ids.is_empty() {
        w.set_batch_running(false);
    } else {
        slint::Timer::single_shot(std::time::Duration::from_millis(120), move || {
            open_next(weak, ids)
        });
    }
}

pub(super) fn wire(
    window: &AppWindow,
    store: Rc<RefCell<ConfigStore>>,
    registry: Rc<WindowRegistry<slint::Weak<AppWindow>>>,
    model: Rc<VecModel<SessionInfo>>,
) {
    let selected = Rc::new(RefCell::new(Vec::<SharedString>::new()));
    let pick = selected.clone();
    window.on_is_picked(move |id, _count| pick.borrow().contains(&id));
    let weak = window.as_weak();
    let pick = selected.clone();
    window.on_toggle_pick(move |id| {
        let Some(w) = weak.upgrade() else { return };
        let mut ids = pick.borrow_mut();
        if id.is_empty() {
            ids.clear();
        } else if let Some(pos) = ids.iter().position(|key| key == &id) {
            ids.remove(pos);
        } else if !super::agents::is_detected_agent(id.as_str()) {
            ids.push(id);
        }
        let count = ids.len();
        drop(ids);
        w.set_batch_count(count as i32);
    });
    let weak = window.as_weak();
    window.on_connect_picked(move |path| {
        let Some(w) = weak.upgrade() else { return };
        if w.get_batch_running() {
            return;
        }
        let ids = if path.is_empty() {
            std::mem::take(&mut *selected.borrow_mut()).into()
        } else {
            if w.get_batch_mode() || !w.get_host_search_query().is_empty() {
                return;
            }
            selected_group(w.get_sessions().iter(), path.as_str())
        };
        w.set_batch_count(0);
        w.set_batch_mode(false);
        if !ids.is_empty() {
            w.set_home_auto_collapse_pending(false);
            w.set_batch_running(true);
            open_next(w.as_weak(), ids);
        }
    });
    let weak = window.as_weak();
    window.on_toggle_favorite(move |id| {
        let Some(w) = weak.upgrade() else { return };
        {
            let mut config = store.borrow_mut();
            if !config.toggle_favorite(id.as_str()) {
                return;
            }
            if let Err(error) = config.save() {
                config.toggle_favorite(id.as_str());
                tracing::warn!("saving favorites failed: {error:#}");
                w.set_ssh_import_hint(t("常用会话保存失败", "Could not save favorite").into());
                return;
            }
        }
        sync_sessions_for_window(&weak, &store.borrow(), &model);
        registry.broadcast_config_changed();
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    fn row(id: &str, group: &str) -> SessionInfo {
        SessionInfo {
            id: id.into(),
            name: id.into(),
            group: group.into(),
            pickable: true,
            ..Default::default()
        }
    }
    #[test]
    fn sorting_keeps_headers_and_folder_boundaries() {
        let mut rows = [row("z", "prod"), row("a", "prod"), row("b", "qa")];
        rows[0].group_header = "prod".into();
        rows[2].group_header = "qa".into();
        sort_rows(&mut rows, 0);
        assert_eq!(rows[0].name.as_str(), "z");
        sort_rows(&mut rows, 1);
        assert_eq!(rows[0].name.as_str(), "a");
        assert_eq!(rows[0].group_header.as_str(), "prod");
        assert!(rows[1].group_header.is_empty());
        assert_eq!(rows[2].group_header.as_str(), "qa");
    }
    #[test]
    fn folder_batch_excludes_similar_names_and_placeholders() {
        let mut rows = [
            row("a", "prod"),
            row("b", "prod/db"),
            row("c", "production"),
            row("", "prod"),
        ];
        rows[3].pickable = false;
        let ids = selected_group(rows.into_iter(), "prod");
        assert_eq!(
            ids.iter().map(|s| s.as_str()).collect::<Vec<_>>(),
            ["a", "b"]
        );
    }
}
