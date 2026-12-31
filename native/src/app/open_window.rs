//! Building one application window and wiring its UI callbacks.

use super::*;

/// Window activity, for idle-CPU throttling (#127): the winit event hook
/// updates it and the resource sampler / cursor blink read it.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum WinActivity {
    Active,     // focused & visible → full rate
    Background, // visible but unfocused → throttled
    Hidden,     // minimized / occluded → paused
}

/// Shared per-window state handed to the `wire_*` helpers that
/// `open_window` calls; every field is a cheap handle clone.
pub(super) struct WinCtx {
    pub(super) core: Rc<AppCore>,
    pub(super) store: Rc<RefCell<ConfigStore>>,
    pub(super) registry: Rc<WindowRegistry<slint::Weak<AppWindow>>>,
    pub(super) handles: Rc<RefCell<HashMap<String, SessionHandle>>>,
    pub(super) sftp_handles: SftpHandles,
    pub(super) bufs: TermBuffers,
    pub(super) window: Rc<AppWindow>,
    pub(super) editor_win: Rc<EditorWindow>,
    pub(super) window_id: u64,
    pub(super) pending_window_size_restore: Rc<Cell<Option<(f32, f32)>>>,
    pub(super) window_size_tracking_ready: Rc<Cell<bool>>,
}

/// Build and wire one application window. Called for the first window by
/// `run()` and for every subsequent window by the new-window entry points.
/// `at` pins the window to a physical screen position (tab detach); without
/// it the window cascades from the newest one or centers.
/// Returns the registry id used to unregister on close.
pub(super) fn open_window(
    core: Rc<AppCore>,
    cascade: bool,
    at: Option<slint::PhysicalPosition>,
) -> Result<u64> {
    let runtime = core.runtime.clone();
    let store = core.store.clone();
    let restore_maximized = !cascade && at.is_none() && store.borrow().window_maximized();
    let registry = core.registry.clone();

    // Per-tab SSH handles (shell only; lives on Slint thread via Rc).
    let handles: Rc<RefCell<HashMap<String, SessionHandle>>> =
        Rc::new(RefCell::new(HashMap::new()));

    // Per-tab SFTP handles — Arc<Mutex> so the event-pump OS thread and the
    // Slint UI thread can both post SftpCommands.
    let sftp_handles: SftpHandles = Arc::new(Mutex::new(HashMap::new()));
    // Per-tab cwd the SFTP panel last followed (see SftpLastCwd).
    let sftp_last_cwd: SftpLastCwd = Arc::new(Mutex::new(HashMap::new()));

    // Per-tab vt100 parsers + history logs (Arc<Mutex> so they can be cloned
    // into the thread that pumps session events into invoke_from_event_loop).
    let bufs: TermBuffers = Arc::new(Mutex::new(HashMap::new()));
    let render_gates: RenderGates = Arc::new(Mutex::new(HashMap::new()));

    // Last-known terminal pixel dimensions, updated by every terminal-resize
    // callback.  Shared so on_connect_session can pass a sensible initial PTY
    // size to spawn_session before the first resize callback fires.
    // Default: 80 cols × 24 rows (SSH spec minimum).
    let last_term_size: Arc<Mutex<(u32, u32)>> = Arc::new(Mutex::new((80, 24)));

    // --- Build window + models ------------------------------------------
    let window = Rc::new(AppWindow::new().context("failed to build Slint window")?);
    // Cascade origin must be captured *before* registering: once registered,
    // registry.newest() is this window itself. Registration itself is deferred
    // until after the last fallible construction below, so a failed monitor
    // window never leaves a stale registry entry.
    let cascade_origin = if cascade { registry.newest() } else { None };
    // Slint applies preferred-width/height while the native window is being
    // created. Do not treat those startup Resized events as user adjustments;
    // otherwise they overwrite the persisted size before restoration (#278).
    let window_size_tracking_ready = Rc::new(Cell::new(false));
    let pending_window_size_restore = Rc::new(Cell::new(None::<(f32, f32)>));

    // Show the crate version (from Cargo.toml at compile time) in the sidebar,
    // so the footer never drifts out of sync with the actual build.
    window.set_app_version(env!("CARGO_PKG_VERSION").into());
    {
        let store = store.clone();
        let weak = window.as_weak();
        window.on_retry_profile_save(move || {
            let result = store.borrow().save();
            if let Some(w) = weak.upgrade() { w.set_profile_unsaved(result.is_err()); }
        });
    }

    // Set the window icon from the PNG embedded in the binary so the dock
    // shows the correct icon even without a system-installed .desktop entry
    // (e.g. AppImage without AppImageLauncher, or plain binary in ~/bin).
    #[cfg(target_os = "linux")]
    set_window_icon(&window);

    // The window defaults to frameless + custom title bar (#119). macOS keeps
    // its native decorations, so turn the custom bar off there.
    #[cfg(target_os = "macos")]
    window.set_custom_titlebar(false);

    // --- Detachable process monitor window (#23) -----------------------------
    // The process table is its own top-level OS window so it can be dragged
    // outside the main window (or onto a second monitor). Both windows render
    // the *same* VecModel, so the table stays live wherever it's parked; closing
    // it just hides it, so reopening is instant.
    let editor_win = Rc::new(EditorWindow::new().context("failed to build editor window")?);
    editor_win.set_custom_titlebar(cfg!(not(target_os = "macos")));
    editor_win.set_is_mac(cfg!(target_os = "macos"));
    sync_editor_theme(&window, &editor_win);
    // Every fallible construction has now succeeded — register the window.
    // (cascade_origin above was captured before this point, as required.)
    let window_id = registry.register(window.as_weak());
    let ctx = WinCtx {
        core: core.clone(),
        store: store.clone(),
        registry: registry.clone(),
        handles: handles.clone(),
        sftp_handles: sftp_handles.clone(),
        bufs: bufs.clone(),
        window: window.clone(),
        editor_win: editor_win.clone(),
        window_id,
        pending_window_size_restore: pending_window_size_restore.clone(),
        window_size_tracking_ready: window_size_tracking_ready.clone(),
    };

    apply_saved_appearance(&ctx);

    // Interface setting: SFTP follows the terminal's cd. The shell event pumps
    // read this AtomicBool on every CwdChanged, so toggling applies live to
    // already-open sessions too.
    let sftp_follow_cd = Arc::new(std::sync::atomic::AtomicBool::new(
        store.borrow().sftp_follow_cd(),
    ));
    wire_interface_toggles(&ctx, &sftp_follow_cd);
    super::shortcuts::wire_shortcuts(&ctx);
    wire_session_log_settings(&ctx);

    // Interface setting: collapse the sidebars by default (#78). Seed the
    wire_layout_prefs(&ctx);

    wire_terminal_settings(&ctx);
    wire_ui_scale_and_wallpaper(&ctx);
    super::color_theme::wire(&ctx);
    super::terminal_scheme::wire(&ctx);
    super::settings_search::wire(&window);

    let sessions_model: Rc<VecModel<SessionInfo>> = Rc::new(VecModel::default());
    window.set_sessions(ModelRc::from(sessions_model.clone()));
    sync_sessions_to_model(&store.borrow(), &sessions_model);
    window.set_wsl_profiles(wsl_profile_model(&store.borrow()));
    window.set_launch_shells(launch_shell_model(&store.borrow()));
    super::recents::publish(&window, &store.borrow());
    super::recents::wire(&window, store.clone());
    super::local_shells::wire_custom_shells(&ctx);
    super::credentials::wire(&ctx);
    super::agents::wire_agent_launchers(&ctx, &sessions_model);
    listen_for_config_changes(&ctx, &sessions_model);
    wire_wsl_profiles(&ctx, &sessions_model);
    super::backup::wire_backup(&ctx);

    let tabs_model: Rc<VecModel<TabInfo>> = Rc::new(VecModel::default());
    tabs_model.push(TabInfo {
        id: "welcome".into(),
        title_len: tab_title_len(&t("新标签页", "New tab")),
        title: t("新标签页", "New tab").into(),
        kind: "welcome".into(),
        connecting: false,
        connected: false,
        local: false,
        ..Default::default()
    });
    window.set_tabs(ModelRc::from(tabs_model.clone()));
    window.set_active_tab_id("welcome".into());

    let terminals_model: Rc<VecModel<TerminalState>> = Rc::new(VecModel::default());
    window.set_terminals(ModelRc::from(terminals_model.clone()));
    // Files open as editor tabs (#494); see editor_tabs.rs.
    let editor_docs_model: Rc<VecModel<EditorDoc>> = Rc::new(VecModel::default());
    window.set_editor_docs(ModelRc::from(editor_docs_model.clone()));
    // RDP tabs (#558): one card per remote desktop session, see rdp_tabs.rs.
    let rdp_tabs_model: Rc<VecModel<RdpTabState>> = Rc::new(VecModel::default());
    window.set_rdp_tabs(ModelRc::from(rdp_tabs_model.clone()));
    let rdp_host: Arc<Mutex<RdpHost>> = Arc::new(Mutex::new(RdpHost::default()));
    super::rdp_tabs::wire(&window, rdp_host.clone());

    // Split-pane layout tree (v0.5). Starts as a single pane owning the welcome
    // tab; tab opens/closes/moves mutate it and re-flatten into the `panes`
    // model. `content_size` is the pane-area px size reported from Slint.
    // In welcome-as-sidebar mode the session list lives in a left panel, so the
    // layout starts empty (no "welcome" tab); otherwise it owns the welcome tab.
    let welcome_sidebar = store.borrow().welcome_as_sidebar();
    let layout: Rc<RefCell<crate::layout::Layout>> = Rc::new(RefCell::new(if welcome_sidebar {
        crate::layout::Layout::new(Vec::new(), String::new())
    } else {
        crate::layout::Layout::new(vec!["welcome".into()], "welcome".into())
    }));
    let content_size: Rc<std::cell::Cell<(f32, f32)>> =
        Rc::new(std::cell::Cell::new((1200.0, 800.0)));

    // Docked-panel edge stacks (#dock-stack): which window panels share an edge
    // at the same time. Restored from config and applied to the panel dock /
    // collapse state below, so a persisted stacked layout survives restart
    // even before the stacked renderer lights up.
    let dock_stacks: Rc<RefCell<DockStacks>> = Rc::new(RefCell::new(DockStacks::default()));
    {
        let saved = store.borrow().dock_stacks();
        {
            let mut ds = dock_stacks.borrow_mut();
            ds.from_saved(&saved);
        }
        for e in &saved {
            for s in &e.slots {
                let edge: slint::SharedString = e.edge.clone().into();
                match s.kind.as_str() {
                    "welcome" => {
                        window.set_welcome_sidebar_dock(edge.clone());
                        window.set_welcome_collapsed(false);
                    }
                    "quick" => {
                        window.set_quick_panel_dock(edge.clone());
                        window.set_quick_panel_collapsed(false);
                    }
                    _ => {}
                }
            }
        }
    }
    // Persistent pane / splitter models. refresh_panes updates these IN PLACE so
    // the rendered `for pane` / `for sp` elements are reused (terminals survive,
    // and the splitter keeps its pointer-grab during a drag).
    let panes_model: Rc<VecModel<PaneInfo>> = Rc::new(VecModel::default());
    window.set_panes(ModelRc::from(panes_model.clone()));
    let splitters_model: Rc<VecModel<SplitterInfo>> = Rc::new(VecModel::default());
    window.set_splitters(ModelRc::from(splitters_model.clone()));
    // The dock-area frame in logical px (window minus title bar), reported by
    // Slint via dock-area-resized. Rust must lay panels out in THIS frame; the
    // default matches the legacy dock-central-w/h defaults so the very first
    // pre-show pass already yields sane geometry.
    let da_size: Rc<std::cell::Cell<(f32, f32)>> = Rc::new(std::cell::Cell::new((1200.0, 800.0)));
    // Docked-panel stack models (#dock-stack): absolute rects for every
    // expanded panel + the dividers between stacked ones. Kept IN PLACE so the
    // panel components reuse their instances (draft/scroll state survives).
    let dock_panels_model: Rc<VecModel<PanelGeomInfo>> = Rc::new(VecModel::default());
    window.set_dock_panels(ModelRc::from(dock_panels_model.clone()));
    let dock_dividers_model: Rc<VecModel<DividerGeomInfo>> = Rc::new(VecModel::default());
    window.set_dock_dividers(ModelRc::from(dock_dividers_model.clone()));
    // First dock-geometry pass after restore; `dock-layout-changed()` keeps it
    // fresh whenever a panel docks, resizes or collapses.
    refresh_dock(
        &window,
        &dock_stacks,
        &dock_panels_model,
        &dock_dividers_model,
        da_size.get(),
    );
    // Any dock/collapse/size change anywhere wants the geometry recomputed.
    {
        let weak = window.as_weak();
        let ds = dock_stacks.clone();
        let pm = dock_panels_model.clone();
        let dm = dock_dividers_model.clone();
        let da = da_size.clone();
        window.on_dock_layout_changed(move || {
            if let Some(w) = weak.upgrade() {
                refresh_dock(&w, &ds, &pm, &dm, da.get());
            }
        });
        // The dock-area frame itself: window resizes change it without any
        // panel event, and `rest` no longer tracks parent sizes, so this is
        // the trigger that keeps the whole layout following the window. (Zen
        // toggles come through `dock-layout-changed` instead — the frame does
        // not resize there.)
        let weak4 = window.as_weak();
        let ds4 = dock_stacks.clone();
        let pm4 = dock_panels_model.clone();
        let dm4 = dock_dividers_model.clone();
        let da4 = da_size.clone();
        window.on_dock_area_resized(move |w: f32, h: f32| {
            let next = (w.max(1.0), h.max(1.0));
            if da4.get() == next {
                return;
            }
            da4.set(next);
            if let Some(win) = weak4.upgrade() {
                refresh_dock(&win, &ds4, &pm4, &dm4, next);
            }
        });
        // Dragging a divider between two stacked panels updates their ratio.
        let weak2 = window.as_weak();
        let ds2 = dock_stacks.clone();
        let pm2 = dock_panels_model.clone();
        let dm2 = dock_dividers_model.clone();
        let da2 = da_size.clone();
        window.on_stack_split_drag(move |edge: SharedString, index: i32, pos: f32| {
            let edge = edge.to_string();
            // Slint reports divider drags in dock-area coordinates, so the
            // axis must be the dock-area extent, not the window's.
            let (w, h) = da2.get();
            let side = matches!(edge.as_str(), "left" | "right");
            // A stack only divides its own span of the edge (#582): the side
            // stacks run between the end strips, the top/bottom stacks between
            // the side stacks. Its panels' rects cover exactly that span.
            let span = (0..pm2.row_count())
                .filter_map(|i| pm2.row_data(i))
                .filter(|p| p.edge.as_str() == edge)
                .map(|p| if side { (p.y, p.y + p.h) } else { (p.x, p.x + p.w) })
                .reduce(|(a0, a1), (b0, b1)| (a0.min(b0), a1.max(b1)))
                .map(|(start, end)| (start, end - start));
            let ratio = crate::app::dock_stacks::split_ratio_at(pos, span, if side { h } else { w });
            {
                let mut lay = ds2.borrow_mut();
                lay.set_ratio(&edge, index as usize, ratio);
            }
            if let Some(w) = weak2.upgrade() {
                refresh_dock(&w, &ds2, &pm2, &dm2, da2.get());
            }
        });
        // Dragging a stacked panel's in-edge handle resizes it along the dock
        // normal and re-runs the geometry pass.
        let weak3 = window.as_weak();
        let ds3 = dock_stacks.clone();
        let pm3 = dock_panels_model.clone();
        let dm3 = dock_dividers_model.clone();
        let da3 = da_size.clone();
        let panels_model_for_extent = dock_panels_model.clone();
        window.on_panel_extent_drag(move |_panel_index: i32, pos: f32| {
            let panel = panels_model_for_extent.row_data(_panel_index as usize);
            if let Some(p) = panel {
                let kind = p.kind.to_string();
                let edge = p.edge.to_string();
                let horizontal_edge = matches!(edge.as_str(), "left" | "right");
                let thickness = pos.clamp(MIN_THICK, 2600.0);
                if let Some(w) = weak3.upgrade() {
                    match (kind.as_str(), horizontal_edge) {
                        ("welcome", _) => w.set_welcome_sidebar_width(thickness),
                        ("quick", true) => w.set_quick_panel_width(thickness),
                        ("quick", false) => w.set_quick_panel_height(thickness),
                        _ => {}
                    }
                    refresh_dock(&w, &ds3, &pm3, &dm3, da3.get());
                }
            }
        });
    }
    // Snapshot the layout and drop the RefCell guard before mutating Slint
    // models: a model change can synchronously run binding callbacks, and one
    // of those re-entering `layout.borrow*()` while this shared guard is still
    // alive would panic (RefCell already borrowed) → abort in release.
    let lay = (*layout.borrow()).clone();
    refresh_panes(
        &window,
        &lay,
        content_size.get(),
        &tabs_model,
        &panes_model,
        &splitters_model,
    );
    {
        let weak = window.as_weak();
        let layout = layout.clone();
        let content_size = content_size.clone();
        let tabs_model = tabs_model.clone();
        let panes_model = panes_model.clone();
        let splitters_model = splitters_model.clone();
        let cr_dock = dock_stacks.clone();
        let cr_pm = dock_panels_model.clone();
        let cr_dm = dock_dividers_model.clone();
        let cr_da = da_size.clone();
        window.on_content_resized(move |w: f32, h: f32| {
            let next = (w.max(1.0), h.max(1.0));
            if content_size.get() == next {
                return;
            }
            content_size.set(next);
            if let Some(win) = weak.upgrade() {
                let lay = (*layout.borrow()).clone();
                refresh_panes(
                    &win,
                    &lay,
                    content_size.get(),
                    &tabs_model,
                    &panes_model,
                    &splitters_model,
                );
                refresh_dock(&win, &cr_dock, &cr_pm, &cr_dm, cr_da.get());
            }
        });
    }
    // Toggle welcome-as-sidebar at runtime: persist, then move the welcome tab in
    // or out of the split-tree (sidebar mode = no welcome tab) and re-flatten.
    {
        let weak = window.as_weak();
        let store = store.clone();
        let layout = layout.clone();
        let content_size = content_size.clone();
        let tabs_model = tabs_model.clone();
        let panes_model = panes_model.clone();
        let splitters_model = splitters_model.clone();
        let wds_dock = dock_stacks.clone();
        let wds_pm = dock_panels_model.clone();
        let wds_dm = dock_dividers_model.clone();
        let wds_da = da_size.clone();
        window.on_set_welcome_as_sidebar(move |v| {
            // The property is two-way-bound through InterfacePanel and changing
            // it destroys/recreates the Welcome subtree that owns the Switch.
            // Persist first: saving config does not touch the Slint tree, and
            // doing it synchronously means an immediate window close cannot
            // lose the preference. Only the property/layout transition needs
            // to wait until this Switch callback has returned (#323).
            {
                let mut s = store.borrow_mut();
                s.set_welcome_as_sidebar(v);
                if let Err(error) = s.save() {
                    tracing::warn!("failed to persist welcome sidebar preference: {error:#}");
                }
            }
            let weak = weak.clone();
            let layout = layout.clone();
            let content_size = content_size.clone();
            let tabs_model = tabs_model.clone();
            let panes_model = panes_model.clone();
            let splitters_model = splitters_model.clone();
            let wds_dock = wds_dock.clone();
            let wds_pm = wds_pm.clone();
            let wds_dm = wds_dm.clone();
            let wds_da = wds_da.clone();
            slint::Timer::single_shot(std::time::Duration::ZERO, move || {
                if let Some(w) = weak.upgrade() {
                    w.set_welcome_as_sidebar(v);
                    {
                        let mut lay = layout.borrow_mut();
                        update_welcome_tab(&mut lay, v);
                    }
                    refresh_panes(
                        &w,
                        &layout.borrow(),
                        content_size.get(),
                        &tabs_model,
                        &panes_model,
                        &splitters_model,
                    );
                    refresh_dock(&w, &wds_dock, &wds_pm, &wds_dm, wds_da.get());
                }
            });
        });
    }
    wire_pane_sftp_and_font_zoom(&ctx, &terminals_model);

    // Per-tab connection status + remote resources, the latest local sample,
    // and the local machine's network history (bottom sparkline).
    let tab_statuses: TabStatuses = Arc::new(Mutex::new(HashMap::new()));
    // RDP tabs feed this store from their own sampler (frame rate, stream
    // throughput); the panel reads it like any other tab's figures.
    super::rdp_tabs::attach_statuses(&rdp_host, tab_statuses.clone());

    // Per-tab display-name overrides set via "Rename session" (tab context
    // menu). Display only — the saved session keeps its own name.
    let tab_titles: Rc<RefCell<HashMap<String, String>>> = Rc::new(RefCell::new(HashMap::new()));

    // Repeated timers created below (system sampler). Parked in WindowState
    // so closing the window stops them instead of leaking.
    let window_timers: Rc<RefCell<Vec<slint::Timer>>> = Rc::new(RefCell::new(Vec::new()));
    let transfer_speeds = super::transfer_speeds::TransferSpeeds::new(&window);
    let transfer_row_index: Rc<RefCell<HashMap<String, usize>>> =
        Rc::new(RefCell::new(HashMap::new()));

    // Expose this window's state to the rest of the process so tabs can be
    // dragged out into a new window or merged into another one (#tab-detach).
    core.window_states.borrow_mut().insert(
        window_id,
        WindowState {
            main_win: window.clone(),
            weak: window.as_weak(),
            handles: handles.clone(),
            bufs: bufs.clone(),
            gates: render_gates.clone(),
            statuses: tab_statuses.clone(),
            sftp_handles: sftp_handles.clone(),
            sftp_last_cwd: sftp_last_cwd.clone(),
            follow_cd: sftp_follow_cd.clone(),
            layout: layout.clone(),
            dock_stacks: dock_stacks.clone(),
            tabs_model: tabs_model.clone(),
            terminals_model: terminals_model.clone(),
            rdp: rdp_host.clone(),
            panes_model: panes_model.clone(),
            splitters_model: splitters_model.clone(),
            timers: window_timers.clone(),
            transfer_speeds: transfer_speeds.clone(),
            transfer_row_index: transfer_row_index.clone(),
            content_size: content_size.clone(),
            editor_win: editor_win.clone(),
        },
    );

    wire_editor_window_chrome(&ctx);
    wire_pin_on_top(&ctx);

    // --- Wire callbacks --------------------------------------------------
    wire_session_callbacks(
        &window,
        window_id,
        store.clone(),
        registry.clone(),
        sessions_model.clone(),
        tabs_model.clone(),
        terminals_model.clone(),
        layout.clone(),
        content_size.clone(),
        panes_model.clone(),
        splitters_model.clone(),
        handles.clone(),
        bufs.clone(),
        render_gates.clone(),
        runtime.clone(),
        last_term_size.clone(),
        sftp_handles.clone(),
        sftp_last_cwd.clone(),
        tab_statuses.clone(),
        sftp_follow_cd.clone(),
        core.tab_routes.clone(),
        tab_titles.clone(),
        editor_win.clone(),
        rdp_host.clone(),
    );
    super::save_tab_session::wire(
        &window,
        store.clone(),
        registry.clone(),
        sessions_model.clone(),
    );
    super::tab_session_log::wire(&window, store.clone(), bufs.clone());

    wire_sidebar_refresh_and_theme(
        &ctx,
        &tabs_model,
    );

    wire_auth_prompts(&ctx);

    wire_downloads_and_links(&ctx);

    // Transfer records (download/upload progress + history) shown in the popup.
    let transfers_model: Rc<VecModel<TransferInfo>> = Rc::new(VecModel::default());
    window.set_transfers(ModelRc::from(transfers_model.clone()));
    window.set_transfer_history(ModelRc::from(Rc::new(slint::ReverseModel::new(
        transfers_model.clone(),
    ))));
    {
        let tm = transfers_model.clone();
        let row_index = transfer_row_index.clone();
        window.on_clear_transfers(move || {
            transfer_speeds.clear();
            // Clearing history must not hide running jobs or lose their cancel/retry handles.
            let active: Vec<_> = tm.iter().filter(|r| matches!(r.state, 0 | 3)).collect();
            let mut ids = row_index.borrow_mut();
            ids.clear();
            for (idx, row) in active.iter().enumerate() {
                ids.insert(row.id.to_string(), idx);
            }
            drop(ids);
            tm.set_vec(active);
        });
    }
    {
        // Cancel a transfer by id. The id is a UUID unique across sessions, so we
        // broadcast to every SFTP handle — only the owning one has it registered
        // and will act on it (#100).
        let sftp_handles = sftp_handles.clone();
        window.on_cancel_transfer(move |id: SharedString| {
            if let Ok(handles) = sftp_handles.lock() {
                for h in handles.values() {
                    h.cancel_transfer(id.to_string());
                }
            }
        });
    }

    set_about_libraries(&ctx);

    // New-window entry points: the TabBar button and the Ctrl+Shift+N /
    // ⌘⇧N shortcut both route here. Runs on the UI thread (Slint callback),
    // so open_window can build the window directly. A failed open must not
    // be silent — the click/keystroke already consumed (#multi-window).
    {
        let core = core.clone();
        window.on_new_window_clicked(move || {
            if let Err(e) = open_window(core.clone(), true, None) {
                tracing::warn!("failed to open new window: {e:#}");
            }
        });
    }

    wire_tab_callbacks(
        &window,
        window_id,
        core.clone(),
        tabs_model.clone(),
        terminals_model.clone(),
        layout.clone(),
        content_size.clone(),
        panes_model.clone(),
        splitters_model.clone(),
        handles.clone(),
        bufs.clone(),
        tab_statuses.clone(),
        render_gates.clone(),
        sftp_handles.clone(),
        sftp_last_cwd.clone(),
        tab_titles.clone(),
        rdp_host.clone(),
    );
    wire_sftp_callbacks(
        &window,
        &editor_win,
        sftp_handles.clone(),
        sftp_last_cwd.clone(),
    );
    super::sftp_places::wire_sftp_places(&window, store.clone(), tab_statuses.clone());
    wire_editor_tabs(
        &window,
        EditorTabModels {
            docs: editor_docs_model.clone(),
            tabs: tabs_model.clone(),
            layout: layout.clone(),
            content_size: content_size.clone(),
            panes: panes_model.clone(),
            splitters: splitters_model.clone(),
        },
        sftp_handles.clone(),
    );
    let connect_ctx = Rc::new(ConnectCtx {
        weak: window.as_weak(),
        editor: editor_win.as_weak(),
        window_id,
        runtime: runtime.clone(),
        handles: handles.clone(),
        sftp_handles: sftp_handles.clone(),
        sftp_last_cwd: sftp_last_cwd.clone(),
        bufs: bufs.clone(),
        render_gates: render_gates.clone(),
        tab_statuses: tab_statuses.clone(),
        last_term_size: last_term_size.clone(),
        sftp_follow_cd: sftp_follow_cd.clone(),
        store: store.clone(),
        tab_routes: core.tab_routes.clone(),
    });
    wire_serial_tab_actions(&window, connect_ctx.clone());
    wire_key_input(
        &window,
        handles.clone(),
        bufs.clone(),
        last_term_size.clone(),
        store.clone(),
        connect_ctx,
    );

    // --- Window activity, for idle-CPU throttling (#127) ----------------
    // Idle terminals shouldn't burn CPU: pause the sampler when the window is
    // minimized / occluded, throttle it when it's merely unfocused, and stop the
    // cursor blink whenever the window isn't focused (mirrors what Tabby / Windows
    // Terminal do). The winit event handler below updates this; the blink reads
    // Theme.window-focused.
    let activity = Rc::new(std::cell::Cell::new(WinActivity::Active));
    // Once the user confirms shutdown, every subsequent native/custom close
    // request must pass through without reopening the modal. Windows Installer
    // and Restart Manager may issue more than one close request while replacing
    // the executable (#267).
    let exit_confirmed = Rc::new(Cell::new(false));

    // Wait for a live HWND before measuring the desktop on first launch.
    let center_on_first_event = cfg!(windows)
        && !cascade
        && at.is_none()
        && !restore_maximized
        && pending_window_size_restore.get().is_none();
    install_window_event_hook(
        &ctx,
        &dock_stacks,
        &activity,
        &exit_confirmed,
        center_on_first_event,
    );
    wire_window_controls(&ctx, &dock_stacks, &exit_confirmed);

    // Fresh Windows profiles are placed on the first native event. Keep
    // restored, cascaded and detached windows on their existing paths.
    if !center_on_first_event {
        let weak = window.as_weak();
        let origin = cascade_origin
            .and_then(|w| w.upgrade())
            .map(|w| w.window().position());
        slint::Timer::single_shot(std::time::Duration::from_millis(30), move || {
            let Some(w) = weak.upgrade() else { return };
            if let Some(pos) = at {
                // Tab detach pinned the window under the cursor (#tab-detach).
                w.window().set_position(pos);
                return;
            }
            match origin {
                Some(pos) => {
                    w.window()
                        .set_position(slint::PhysicalPosition::new(pos.x + 40, pos.y + 40));
                }
                None => center_window(&w),
            }
            if restore_maximized {
                w.window().set_maximized(true);
                w.set_window_maximized(true);
            }
        });
    }

    // The old entry point was window.run(), which shows the window before
    // spinning the loop. run_event_loop() does not, so display it here —
    // without this the app starts but no window ever appears (#multi-window).
    window.show().context("failed to show window")?;

    #[cfg(any(windows, test))]
    if std::env::var_os("KIMI_NATIVE_SMOKE").is_some() {
        let buffers = ctx.bufs.clone();
        let previews = std::env::var_os("KIMI_SMOKE_PREVIEWS").map(std::path::PathBuf::from);
        if let Some(folder) = &previews {
            // Isolated CI profile only. Render each style after transitions settle.
            assert_eq!(window.get_term_font_size(), 14.0);
            assert!(window.get_welcome_as_sidebar() && !window.get_welcome_collapsed());
            assert!(window.get_auto_collapse_home());
            for (query, page) in [("会话同步", "sftp"), ("下载", "sftp"), ("渲染", "wallpaper")] {
                assert!(super::settings_search::search(query, false).iter().any(|hit| hit.page == page));
            }
            let photo = std::env::var("KIMI_SMOKE_WALLPAPER")?;
            for (i, name) in ["home-dark", "home-light", "about-light", "about-wallpaper", "settings-sftp", "settings-wallpaper", "new-session", "transfers"].into_iter().enumerate() {
                let weak = window.as_weak();
                let file = folder.join(format!("{name}.png"));
                let photo = photo.clone();
                slint::Timer::single_shot(std::time::Duration::from_millis(250 + 900 * i as u64), move || {
                    let w = weak.upgrade().expect("preview window");
                    w.set_dark_mode(matches!(i, 0 | 3 | 4 | 6 | 7));
                    w.set_about_open(i == 2 || i == 3);
                    if i == 7 {
                        w.set_download_open(true);
                    }
                    if i == 4 || i == 5 {
                        w.set_interface_start_page(if i == 4 { "sftp" } else { "wallpaper" }.into());
                        w.set_interface_open(true);
                    }
                    if i == 6 {
                        w.invoke_new_session_clicked();
                        assert!(w.get_dialog_open() && w.get_dialog_allow_secret_reveal());
                        assert!(w.get_dialog_password().is_empty());
                    }
                    if i == 3 {
                        let wallpaper = crate::wallpaper::load(&photo).expect("custom wallpaper");
                        w.set_wallpaper_img(wallpaper.image);
                        w.set_wallpaper_blurred(wallpaper.blurred);
                        w.set_wallpaper_active(true);
                    }
                    slint::Timer::single_shot(std::time::Duration::from_millis(550), move || {
                        let w = weak.upgrade().expect("preview window");
                        let shot = w.window().take_snapshot().expect("render theme");
                        image::save_buffer(file, shot.as_bytes(), shot.width(), shot.height(), image::ColorType::Rgba8)
                            .expect("save preview");
                        if i == 7 {
                            w.set_download_open(false);
                        }
                        if i == 3 {
                            w.set_about_open(false);
                            w.set_wallpaper_active(false);
                        }
                        if i == 4 || i == 5 {
                            w.set_interface_open(false);
                        }
                        if i == 6 {
                            w.invoke_session_dialog_cancel();
                            w.invoke_connect_session("system:cmd".into());
                        }
                    });
                });
            }
            // Exercise the same expand action a user takes before starting a second shell.
            let weak = window.as_weak();
            slint::Timer::single_shot(std::time::Duration::from_secs(10), move || {
                let w = weak.upgrade().expect("first terminal");
                assert!(w.get_welcome_collapsed() && !w.get_home_auto_collapse_pending());
                w.set_welcome_collapsed(false);
                w.invoke_set_welcome_collapsed(false);
                w.invoke_dock_layout_changed();
                w.invoke_connect_session("system:cmd".into());
            });
            let weak = window.as_weak();
            slint::Timer::single_shot(std::time::Duration::from_secs(13), move || {
                let w = weak.upgrade().expect("second terminal");
                let live = w.get_tabs().iter().filter(|t| t.local && t.connected && !t.connecting).count();
                assert_eq!(live, 2);
                assert!(!w.get_welcome_collapsed());
                w.set_sync_input(true);
                w.invoke_set_sync_input(true);
                assert_eq!(w.get_broadcast_count(), 2);
                assert!(!w.get_broadcast_guard());
                w.invoke_set_broadcast_guard(true);
                assert!(w.get_broadcast_guard());
                w.invoke_set_broadcast_guard(false);
                assert!(!w.get_broadcast_guard());
                for (action, group, expected) in [
                    ("none", "", 0), ("invert", "", 2), ("none", "", 0),
                    ("group", "system", 2), ("all", "", 2),
                ] {
                    w.invoke_broadcast_select(action.into(), group.into());
                    assert_eq!(w.get_broadcast_count(), expected, "broadcast {action}");
                }
                w.set_excluded_current(w.invoke_toggle_participation(w.get_active_tab_id()));
                assert!(w.get_excluded_current());
                assert_eq!(w.get_broadcast_count(), 1);
                w.set_broadcast_open(true);
                w.invoke_broadcast_refresh();
            });
            let weak = window.as_weak();
            let panel = folder.join("broadcast-selection.png");
            slint::Timer::single_shot(std::time::Duration::from_secs(14), move || {
                let w = weak.upgrade().unwrap();
                let shot = w.window().take_snapshot().expect("broadcast panel");
                image::save_buffer(panel, shot.as_bytes(), shot.width(), shot.height(), image::ColorType::Rgba8).unwrap();
                w.set_broadcast_open(false);
            });
            let weak = window.as_weak();
            let folder = folder.clone();
            let shells = ctx.handles.clone();
            slint::Timer::single_shot(std::time::Duration::from_secs(15), move || {
                let w = weak.upgrade().unwrap();
                let shot = w.window().take_snapshot().expect("two terminals");
                image::save_buffer(folder.join("two-terminals.png"), shot.as_bytes(), shot.width(), shot.height(), image::ColorType::Rgba8).unwrap();
                let id = w.get_active_tab_id();
                assert!(w.get_tabs().iter().any(|t| t.local && t.connected && t.id == id));
                let peer = w.get_tabs().iter()
                    .find(|t| t.local && t.connected && t.id != id).expect("second CMD").id;
                w.invoke_tab_decorate(id.clone(), "pin".into());
                assert!(w.get_tabs().iter().any(|t| t.id == id && t.pinned));
                w.invoke_broadcast_select("all".into(), "".into());
                assert_eq!(w.get_broadcast_count(), 2);
                assert!(!w.get_paste_confirm_enabled());
                let smoke = SmokeShells {
                    weak: w.as_weak(), folder, buffers, shells, id, peer, center_on_first_event,
                    step: SmokeStep::PasteBoth, since: std::time::Instant::now(),
                };
                smoke.paste("BOTH");
                smoke.check();
            });
        } else {
            window.invoke_connect_session("system:cmd".into());
            let weak = window.as_weak();
            slint::Timer::single_shot(std::time::Duration::from_secs(8), move || {
                let ok = weak.upgrade().is_some_and(|w| {
                    let output = term_buf(&buffers, w.get_active_tab_id().as_str())
                        .is_some_and(|b| !b.lock().unwrap().parser.screen().contents().trim().is_empty());
                    #[cfg(windows)]
                    if center_on_first_event && !startup_window_is_centered(&w) {
                        std::process::exit(3);
                    }
                    output && w.window().take_snapshot().is_ok_and(|p| p.width() > 0 && p.height() > 0)
                });
                std::process::exit(if ok {0} else {2});
            });
        }
    }
    Ok(window_id)
}


// The runner can take different amounts of time to deliver the last PTY
// chunk, complete a resize, or start PowerShell. Verify each transition in
// order on the event loop, always following the original tab by id.
#[cfg(any(windows, test))]
#[derive(Debug)]
enum SmokeStep { PasteBoth, PasteOne, ReviewPaste, ConfirmedPaste, Exit, Reconnect, Batch }

#[cfg(any(windows, test))]
struct SmokeShells {
    weak: slint::Weak<AppWindow>,
    folder: std::path::PathBuf,
    buffers: TermBuffers,
    shells: Rc<RefCell<HashMap<String, SessionHandle>>>,
    id: SharedString,
    peer: SharedString,
    center_on_first_event: bool,
    step: SmokeStep,
    since: std::time::Instant,
}

#[cfg(any(windows, test))]
impl SmokeShells {
    fn paste(&self, marker: &str) {
        let weak = self.weak.clone();
        let id = self.id.to_string();
        let text = format!("echo KIMI-{marker}-A\r\necho KIMI-{marker}-B\r\n");
        // As with real copy/paste, keep clipboard access off the UI thread.
        std::thread::spawn(move || {
            let written = arboard::Clipboard::new().and_then(|mut cb| cb.set_text(text));
            slint::invoke_from_event_loop(move || {
                written.expect("write smoke clipboard");
                weak.upgrade().expect("paste window").invoke_paste_from_clipboard(id.into());
            }).expect("schedule smoke paste");
        });
    }

    fn check(mut self) {
        let w = self.weak.upgrade().expect("smoke window closed");
        let tab = w.get_tabs().iter().find(|t| t.id == self.id).expect("lost pinned CMD");
        assert!(tab.local && tab.pinned, "CMD pin lost during {:?}", self.step);
        let live = w.get_tabs().iter().filter(|t| t.local && t.connected && !t.connecting).count();
        let screen = |id: &str| term_buf(&self.buffers, id)
            .map(|b| b.lock().unwrap().parser.screen().contents()).unwrap_or_default();
        // Match the two output lines in order, not the commands echoed by CMD.
        let echoed = |id: &SharedString, marker: &str| {
            let prefix = format!("KIMI-{marker}-");
            let text = screen(id.as_str());
            text.lines().map(str::trim).filter(|line| line.starts_with(&prefix))
                .eq([format!("{prefix}A"), format!("{prefix}B")])
        };
        let save = |name: &str| {
            let shot = w.window().take_snapshot().expect("render shell preview");
            assert!(shot.width() > 0 && shot.height() > 0);
            image::save_buffer(self.folder.join(name), shot.as_bytes(), shot.width(), shot.height(),
                image::ColorType::Rgba8).expect("save shell preview");
        };
        match self.step {
            SmokeStep::PasteBoth if echoed(&self.id, "BOTH") && echoed(&self.peer, "BOTH") => {
                assert!(w.invoke_toggle_participation(self.peer.clone()));
                assert!(!w.get_excluded_current());
                assert_eq!(w.get_broadcast_count(), 1);
                self.paste("ONLY");
                self.step = SmokeStep::PasteOne;
                self.since = std::time::Instant::now();
            }
            SmokeStep::PasteOne if echoed(&self.id, "ONLY") => {
                w.invoke_broadcast_select("all".into(), "".into());
                w.set_paste_confirm_enabled(true);
                self.paste("REVIEW");
                self.step = SmokeStep::ReviewPaste;
                self.since = std::time::Instant::now();
            }
            SmokeStep::ReviewPaste if w.get_paste_confirm_open() => {
                assert_eq!(w.get_paste_confirm_tab(), self.id);
                assert_eq!(w.get_paste_confirm_count(), 2);
                assert!(w.get_paste_confirm_preview().contains("KIMI-REVIEW-B"));
                for id in [&self.id, &self.peer] {
                    assert!(!screen(id.as_str()).contains("KIMI-REVIEW"), "paste before review");
                }
                save("broadcast-paste.png");
                w.invoke_paste_confirmed(w.get_paste_confirm_tab());
                assert!(!w.get_paste_confirm_open());
                self.step = SmokeStep::ConfirmedPaste;
                self.since = std::time::Instant::now();
            }
            SmokeStep::ConfirmedPaste if echoed(&self.id, "REVIEW") && echoed(&self.peer, "REVIEW") => {
                // The later paste has reached both PTYs: a slow reader can't
                // accidentally make the exclusion check pass early.
                assert!(!screen(self.peer.as_str()).contains("KIMI-ONLY"), "paste leaked to excluded CMD");
                w.set_paste_confirm_enabled(false);
                w.set_sync_input(false);
                w.invoke_set_sync_input(false);
                self.shells.borrow().get(self.id.as_str()).expect("local CMD")
                    .send_raw(b"echo KIMI-CMD-TAIL & exit\r".to_vec());
                self.step = SmokeStep::Exit;
                self.since = std::time::Instant::now();
            }
            SmokeStep::Exit if !tab.connected && !tab.connecting => {
                assert_eq!(live, 1);
                assert!(screen(self.id.as_str()).contains("KIMI-CMD-TAIL"), "missing final CMD output");
                save("cmd-exited.png");
                w.invoke_send_key(self.id.clone(), "\n".into(), false, false, false);
                self.step = SmokeStep::Reconnect;
                self.since = std::time::Instant::now();
            }
            SmokeStep::Reconnect if tab.connected && !tab.connecting && live == 2
                && !screen(self.id.as_str()).trim().is_empty() => {
                assert!(!screen(self.id.as_str()).contains("KIMI-CMD-TAIL"), "stale CMD screen");
                save("cmd-reconnected.png");
                w.set_batch_mode(true);
                for id in ["system:cmd", "system:powershell"] {
                    w.invoke_toggle_pick(id.into());
                }
                assert_eq!(w.get_batch_count(), 2);
                w.invoke_connect_picked("".into());
                self.step = SmokeStep::Batch;
                self.since = std::time::Instant::now();
            }
            SmokeStep::Batch if !w.get_batch_running() && live == 4
                && !screen(w.get_active_tab_id().as_str()).trim().is_empty() => {
                assert!(!w.get_welcome_collapsed(), "batch collapsed Quick Connect");
                #[cfg(windows)]
                if self.center_on_first_event && !startup_window_is_centered(&w) {
                    std::process::exit(3);
                }
                save("batch-terminals.png");
                std::process::exit(0);
            }
            _ => assert!(self.since.elapsed() < std::time::Duration::from_secs(10),
                "smoke {:?} timed out, CMD connected={} connecting={} live={live}",
                self.step, tab.connected, tab.connecting),
        }
        slint::Timer::single_shot(std::time::Duration::from_millis(150), move || self.check());
    }
}
