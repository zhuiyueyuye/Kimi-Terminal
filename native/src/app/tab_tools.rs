//! Tab decorations follow the tab row between panes and windows. Only the
//! server label is persistent. Pins and local colour overrides die with a tab.
use super::*;
use std::time::Instant;

pub(super) fn now() -> i32 {
    static START: std::sync::OnceLock<Instant> = std::sync::OnceLock::new();
    START
        .get_or_init(Instant::now)
        .elapsed()
        .as_secs()
        .min(i32::MAX as u64) as i32
}

pub(super) fn endpoint(session: &Session) -> SharedString {
    match session.kind {
        SessionKind::Local => session.name.clone().into(),
        SessionKind::Serial => {
            format!("{} · {} baud", session.serial_port, session.baud_rate).into()
        }
        _ => {
            let host = if session.host.contains(':') && !session.host.starts_with('[') {
                format!("[{}]", session.host)
            } else {
                session.host.clone()
            };
            let user = if session.user.is_empty() {
                String::new()
            } else {
                format!("{}@", session.user)
            };
            format!("{user}{host}:{}", session.port).into()
        }
    }
}

pub(super) fn initial_color(store: &ConfigStore, session: &Session) -> slint::Color {
    let colors = store.session_group_colors();
    let group = if session.group.is_empty() {
        "default"
    } else {
        &session.group
    };
    let color = |name: &str| {
        colors
            .get(name)
            .and_then(|hex| session_models::label_color(hex))
    };
    session_models::label_color(&session.color)
        .or_else(|| color(group))
        .or_else(|| group_ancestors(group).find_map(color))
        .unwrap_or_default()
}

/// Tab strips render per-pane snapshots, including copies in other windows.
/// The saved server (or its nearest labelled group) owns the persistent colour.
pub(super) fn refresh_colors(window: &AppWindow, store: &ConfigStore) {
    let refresh = |tabs: ModelRc<TabInfo>| {
        for i in 0..tabs.row_count() {
            let Some(mut tab) = tabs.row_data(i) else {
                continue;
            };
            if tab.saved_id.is_empty() {
                continue;
            }
            if let Some(server) = store.get(tab.saved_id.as_str()) {
                let color = initial_color(store, server);
                if color == tab.badge_color {
                    continue;
                }
                tab.badge_color = color;
            } else {
                // Detached connection after its saved entry was removed.
                tab.saved_id = SharedString::new();
            }
            tabs.set_row_data(i, tab);
        }
    };
    refresh(window.get_tabs());
    for pane in window.get_panes().iter() {
        refresh(pane.tabs);
    }
}

pub(super) fn pinned_first(layout: &mut crate::layout::Layout, tabs: &VecModel<TabInfo>) {
    let pinned: std::collections::HashSet<_> = tabs
        .iter()
        .filter(|tab| tab.pinned)
        .map(|tab| tab.id.to_string())
        .collect();
    if pinned.is_empty() {
        return;
    }
    let leaves: std::collections::HashSet<_> = pinned
        .iter()
        .filter_map(|id| layout.leaf_of_tab(id))
        .collect();
    for pane in leaves {
        if let Some(leaf) = layout.leaf_mut(pane) {
            // Stable sort keeps drag order within each section, including merged panes.
            leaf.tabs.sort_by_key(|id| !pinned.contains(id));
        }
    }
}

pub(super) fn wire(
    window: &AppWindow,
    tabs: Rc<VecModel<TabInfo>>,
    layout: Rc<RefCell<crate::layout::Layout>>,
    content: Rc<std::cell::Cell<(f32, f32)>>,
    panes: Rc<VecModel<PaneInfo>>,
    splits: Rc<VecModel<SplitterInfo>>,
    statuses: TabStatuses,
) {
    let weak = window.as_weak();
    window.on_tab_detail(|row| {
        let state = if row.connecting {
            t("连接中", "Connecting").to_owned()
        } else if row.connected {
            let seconds = now().saturating_sub(row.connected_at).max(0);
            format!(
                "{} {:02}:{:02}:{:02}",
                t("已连接", "Connected"),
                seconds / 3600,
                (seconds / 60) % 60,
                seconds % 60
            )
        } else {
            t("已断开", "Disconnected").to_owned()
        };
        format!("{} · {}", row.endpoint, state).into()
    });
    window.on_reconnect_all(move || {
        let Some(w) = weak.upgrade() else { return };
        // Snapshot IDs first: individual reconnects mutate the tab models.
        let pending: Vec<_> = w
            .get_tabs()
            .iter()
            .filter(|tab| {
                !tab.connected && !tab.connecting && matches!(tab.kind.as_str(), "terminal" | "rdp")
            })
            .collect();
        for tab in pending {
            if tab.kind == "rdp" {
                w.invoke_rdp_reconnect(tab.id);
            } else if statuses.lock().ok().is_some_and(|s| {
                s.get(tab.id.as_str())
                    .is_some_and(|st| st.state == 2 && !st.serial_stopping)
            }) {
                w.invoke_reconnect_tab_only(tab.id);
            }
        }
    });
    let weak = window.as_weak();
    window.on_tab_decorate(move |id, option| {
        let Some(w) = weak.upgrade() else { return };
        let Some(i) = tabs.iter().position(|tab| tab.id == id) else {
            return;
        };
        let Some(mut row) = tabs.row_data(i) else {
            return;
        };
        if option == "pin" {
            row.pinned = !row.pinned;
        } else if !row.saved_id.is_empty() {
            w.invoke_set_session_color(row.saved_id, option);
            return;
        } else {
            row.badge_color = session_models::label_color(option.as_str()).unwrap_or_default();
        }
        tabs.set_row_data(i, row);
        pinned_first(&mut layout.borrow_mut(), &tabs);
        refresh_panes(&w, &layout.borrow(), content.get(), &tabs, &panes, &splits);
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn pins_keep_relative_order_and_active_tab() {
        let mut lay =
            crate::layout::Layout::new(vec!["a".into(), "b".into(), "c".into()], "a".into());
        let tabs = VecModel::from(vec![
            TabInfo {
                id: "a".into(),
                ..Default::default()
            },
            TabInfo {
                id: "b".into(),
                pinned: true,
                ..Default::default()
            },
            TabInfo {
                id: "c".into(),
                pinned: true,
                ..Default::default()
            },
        ]);
        pinned_first(&mut lay, &tabs);
        let leaf = lay.leaf(lay.focused).unwrap();
        assert_eq!(leaf.tabs, ["b", "c", "a"]);
        assert_eq!(leaf.active, "a");
    }
}
