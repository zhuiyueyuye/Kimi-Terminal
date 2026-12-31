//! Per-window recipients and optional review of the Enter key. Clipboard
//! handling is deliberately independent of this path.
use super::*;
use std::collections::BTreeMap;

#[path = "broadcast_policy.rs"]
mod policy;
use policy::Recipients;

type Sender = tokio::sync::mpsc::UnboundedSender<SessionCommand>;

struct Pending {
    // Only the pending Return sequence and the exact channels it would reach.
    // Neither command lines nor passwords are copied into the dialog.
    enter: Vec<u8>,
    targets: Vec<(String, Sender)>,
}

#[derive(Default)]
pub(super) struct Broadcast {
    recipients: RefCell<Recipients>,
    enabled: Cell<bool>,
    pending: RefCell<Option<Pending>>,
}

impl Broadcast {
    pub(super) fn wire(win: &AppWindow, ctx: &Rc<ConnectCtx>) -> Rc<Self> {
        let state = Rc::new(Self::default());
        win.set_broadcast_guard(ctx.store.borrow().broadcast_guard());
        {
            let state = state.clone();
            let weak = win.as_weak();
            win.on_set_sync_input(move |enabled| {
                state.enabled.set(enabled);
                *state.recipients.borrow_mut() = Recipients::default();
                state.pending.borrow_mut().take();
                if let Some(w) = weak.upgrade() {
                    w.set_sync_input(enabled);
                    w.set_broadcast_open(false);
                    w.set_broadcast_pending(0);
                    w.invoke_broadcast_refresh();
                }
            });
        }
        {
            let state = state.clone();
            let weak = win.as_weak();
            win.on_toggle_participation(move |id| {
                let blocked = state.recipients.borrow_mut().toggle(id.as_str());
                if let Some(w) = weak.upgrade() {
                    w.invoke_broadcast_refresh();
                }
                blocked
            });
        }
        {
            let state = state.clone();
            win.on_excluded(move |id| state.recipients.borrow().blocked(id.as_str()));
        }
        {
            let state = state.clone();
            let ctx = ctx.clone();
            win.on_broadcast_refresh(move || {
                if let Some(w) = ctx.weak.upgrade() {
                    state.refresh(&w, &ctx);
                }
            });
        }
        {
            let state = state.clone();
            let ctx = ctx.clone();
            win.on_broadcast_select(move |action, group| {
                let Some(w) = ctx.weak.upgrade() else { return };
                let mut selected = state.recipients.borrow_mut();
                match action.as_str() {
                    "all" => *selected = Recipients::default(),
                    "none" => selected.only(std::iter::empty()),
                    "invert" => {
                        let ids: Vec<_> = connected(&w)
                            .filter(|t| selected.blocked(t.id.as_str()))
                            .map(|t| t.id.to_string())
                            .collect();
                        selected.only(ids);
                    }
                    "group" => {
                        let Some(rows) = session_rows(&w, &ctx) else {
                            return;
                        };
                        selected.only(
                            rows.into_iter()
                                .filter(|(g, _)| group_in_subtree(g, group.as_str()))
                                .flat_map(|(_, members)| {
                                    members.into_iter().map(|t| t.id.to_string())
                                }),
                        );
                    }
                    _ => return,
                }
                drop(selected);
                state.refresh(&w, &ctx);
            });
        }
        {
            let ctx = ctx.clone();
            win.on_set_broadcast_guard(move |on| {
                let Some(w) = ctx.weak.upgrade() else { return };
                let mut store = ctx.store.borrow_mut();
                let before = store.broadcast_guard();
                store.set_broadcast_guard(on);
                if let Err(err) = store.save() {
                    store.set_broadcast_guard(before);
                    w.set_broadcast_guard(before);
                    w.set_broadcast_error(
                        t(
                            "设置未保存，请检查配置目录后重试。",
                            "Could not save. Check the profile folder and retry.",
                        )
                        .into(),
                    );
                    tracing::warn!("saving broadcast setting failed: {err}");
                } else {
                    w.set_broadcast_error("".into());
                    w.set_broadcast_guard(on);
                }
            });
        }
        {
            let state = state.clone();
            let ctx = ctx.clone();
            win.on_broadcast_decide(move |accept| {
                let Some(w) = ctx.weak.upgrade() else { return };
                let pending = state.pending.borrow_mut().take();
                w.set_broadcast_pending(0);
                let Some(pending) = pending else { return };
                if !accept || !state.enabled.get() {
                    return;
                }
                // Never redirect a confirmed Enter to a reconnected/new shell.
                // If the reviewed set changed, send nothing and ask for review.
                let handles = ctx.handles.borrow();
                let selected = state.recipients.borrow();
                let live: HashSet<_> = connected(&w)
                    .filter(|t| !selected.blocked(t.id.as_str()))
                    .map(|t| t.id.to_string())
                    .collect();
                if live.len() != pending.targets.len()
                    || !pending.targets.iter().all(|(id, tx)| {
                        live.contains(id)
                            && handles
                                .get(id)
                                .is_some_and(|h| !tx.is_closed() && h.commands.same_channel(tx))
                    })
                {
                    w.set_broadcast_error(
                        t(
                            "会话已变化，未发送回车。请重新核对。",
                            "Sessions changed. Enter was not sent.",
                        )
                        .into(),
                    );
                    w.set_broadcast_open(true);
                    state.refresh(&w, &ctx);
                    return;
                }
                for (_, tx) in pending.targets {
                    let _ = tx.send(SessionCommand::RawInput(pending.enter.clone()));
                }
            });
        }
        state
    }

    fn refresh(&self, w: &AppWindow, ctx: &ConnectCtx) {
        let selection = self.recipients.borrow();
        let active = w.get_active_tab_id();
        let (mut current, mut count, mut total) = (false, 0, 0);
        for tab in connected(w) {
            current |= tab.id == active;
            count += i32::from(!selection.blocked(tab.id.as_str()));
            total += 1;
        }
        w.set_excluded_current(selection.blocked(active.as_str()));
        w.set_broadcast_current(current);
        w.set_broadcast_count(count);
        w.set_broadcast_total(total);
        if !w.get_broadcast_open() {
            return;
        }
        if let Ok(store) = ctx.store.try_borrow() {
            w.set_broadcast_guard(store.broadcast_guard());
        }
        let Some(groups) = session_rows(w, ctx) else {
            return;
        };
        let mut list = Vec::new();
        for (group, tabs) in groups {
            list.push(BroadcastMember {
                heading: true,
                label: if group.is_empty() {
                    t("未分组", "Ungrouped").into()
                } else {
                    group.as_str().into()
                },
                id: group.into(),
                ..Default::default()
            });
            for tab in tabs {
                list.push(BroadcastMember {
                    heading: false,
                    included: !selection.blocked(tab.id.as_str()),
                    label: tab.title,
                    id: tab.id,
                });
            }
        }
        w.set_broadcast_members(ModelRc::from(Rc::new(VecModel::from(list))));
    }

    pub(super) fn enabled_for(&self, id: &str) -> bool {
        self.enabled.get() && !self.recipients.borrow().blocked(id)
    }

    pub(super) fn blocked_in(&self, online: &HashSet<String>) -> HashSet<String> {
        self.recipients.borrow().blocked_in(online)
    }

    pub(super) fn reviewing(&self) -> bool {
        self.pending.borrow().is_some()
    }

    pub(super) fn review_return(
        &self,
        ctx: &ConnectCtx,
        handles: &HashMap<String, SessionHandle>,
        online: &HashSet<String>,
        blocked: &HashSet<String>,
        source: &str,
        bytes: &[u8],
    ) -> bool {
        if !online.contains(source) {
            return false;
        }
        let Some(w) = ctx.weak.upgrade() else {
            return false;
        };
        let guard = ctx
            .store
            .try_borrow()
            .map(|store| store.broadcast_guard())
            .unwrap_or_else(|_| w.get_broadcast_guard());
        if !guard {
            return false;
        }
        let targets: Vec<_> = handles
            .iter()
            .filter(|(id, _)| crate::kimi::deliver(source, id, online, blocked))
            .map(|(id, h)| (id.clone(), h.commands.clone()))
            .collect();
        if targets.len() < 2 || !targets.iter().any(|(id, _)| risk_at_cursor(&ctx.bufs, id)) {
            return false;
        }
        let count = targets.len() as i32;
        *self.pending.borrow_mut() = Some(Pending {
            enter: bytes.to_vec(),
            targets,
        });
        w.set_broadcast_pending(count);
        true
    }
}

fn connected(w: &AppWindow) -> impl Iterator<Item = TabInfo> {
    let tabs = w.get_tabs();
    (0..tabs.row_count())
        .filter_map(move |i| tabs.row_data(i))
        .filter(|tab| tab.kind.as_str() == "terminal" && tab.connected && !tab.connecting)
}

fn session_rows(w: &AppWindow, ctx: &ConnectCtx) -> Option<BTreeMap<String, Vec<TabInfo>>> {
    let store = ctx.store.try_borrow().ok()?;
    let statuses = ctx.tab_statuses.try_lock().ok()?;
    let mut groups: BTreeMap<String, Vec<TabInfo>> = BTreeMap::new();
    for tab in connected(w) {
        let id = statuses
            .get(tab.id.as_str())
            .map(|s| s.session_id.as_str())
            .unwrap_or("");
        let group = if id.starts_with("system:") {
            "system"
        } else if id.starts_with(crate::app::agents::AGENT_ID_PREFIX) {
            crate::app::agents::AGENTS_GROUP
        } else {
            store.get(id).map(|s| s.group.as_str()).unwrap_or_default()
        };
        for ancestor in group_ancestors(group) {
            groups.entry(ancestor.to_string()).or_default();
        }
        groups.entry(group.to_string()).or_default().push(tab);
    }
    Some(groups)
}

// Only consult text the shell has actually echoed. No raw keystroke history,
// no clipboard interception and no reading from the alternate screen.
fn risk_at_cursor(bufs: &TermBuffers, id: &str) -> bool {
    let Some(b) = term_buf(bufs, id) else {
        return false;
    };
    let Ok(b) = b.lock() else { return false };
    let screen = b.parser.screen();
    if screen.alternate_screen() {
        return false;
    }
    let (row, _) = screen.cursor_position();
    let mut first = row;
    while first > 0 && row - first < 8 && screen.row_wrapped(first - 1) {
        first -= 1;
    }
    let mut line = String::new();
    for y in first..=row {
        for x in 0..screen.size().1.get() {
            if let Some(c) = screen.cell(y, x) {
                if c.is_wide_continuation() {
                    continue;
                }
                if c.contents().is_empty() {
                    line.push(' ');
                } else {
                    line.push_str(c.contents());
                }
            }
        }
    }
    drop(b);
    policy::looks_risky(&line)
}
