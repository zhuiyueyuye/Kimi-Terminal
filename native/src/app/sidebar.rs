use super::*;
pub(super) fn wire_sidebar_refresh_and_theme(
    ctx: &WinCtx,
    tabs_model: &Rc<VecModel<TabInfo>>,
) {
    let WinCtx {
        store,
        registry,
        bufs,
        handles,
        window,
        editor_win,
        ..
    } = ctx;

    // Switch UI language at runtime.  Static `@tr(...)` text updates live via
    // select_bundled_translation; we additionally refresh the Rust-driven
    // dynamic strings (sidebar status + the welcome tab title).
    {
        let weak = window.as_weak();
        let store = store.clone();
        let tabs_model = tabs_model.clone();
        let registry = registry.clone();
        window.on_set_language(move |code| {
            crate::i18n::set_language(&code.to_string());
            {
                let mut s = store.borrow_mut();
                s.set_language(crate::i18n::current_code().to_string());
                let _ = s.save();
            }
            registry.broadcast_config_changed();
            // Re-translate the welcome tab's dynamic title.
            for i in 0..tabs_model.row_count() {
                if let Some(mut row) = tabs_model.row_data(i) {
                    if row.id.as_str() == "welcome" {
                        row.title_len = tab_title_len(&t("新标签页", "New tab"));
                        row.title = t("新标签页", "New tab").into();
                        tabs_model.set_row_data(i, row);
                    }
                }
            }
            if let Some(w) = weak.upgrade() {
                w.set_lang_en(crate::i18n::is_en());
            }
        });
    }

    // Theme toggle: flip dark ↔ light, persist the preference, and re-render
    // every open terminal with the new ANSI palette so historical output is
    // also recoloured (not just new output).
    {
        let weak = window.as_weak();
        let store = store.clone();
        let bufs_theme = bufs.clone();
        let editor_weak = editor_win.as_weak();
        let registry = registry.clone();
        window.on_toggle_theme(move || {
            let Some(w) = weak.upgrade() else { return };
            let next_dark = !w.get_dark_mode();
            // Flip theme + every terminal buffer + re-render (shared with wallpaper).
            apply_dark_mode(&w, &bufs_theme, next_dark);
            // Mirror the flip onto the detached process window (its Theme global
            // is a separate instance) so an open process window follows.
            if let Some(editor) = editor_weak.upgrade() {
                sync_editor_theme(&w, &editor);
                if editor.get_editor_open() {
                    let content = editor.get_editor_content();
                    editor_syntax::refresh(&editor, content.as_str());
                }
            }
            let pref = if next_dark { "dark" } else { "light" };
            // A manual flip pins the theme, so the settings choice follows.
            w.set_theme_pref(pref.into());
            {
                let mut s = store.borrow_mut();
                s.set_theme_pref(pref.to_string());
                let _ = s.save();
            }
            registry.broadcast_config_changed();
        });
    }

    // Follow the OS appearance (#646). `dark-light` has no subscription API, so
    // while the saved preference is "system" a two-second poll compares the OS
    // mode; a flip re-renders the window exactly like the manual toggle.
    {
        let weak = window.as_weak();
        let store_theme = store.clone();
        let bufs_theme = bufs.clone();
        let editor_weak = editor_win.as_weak();
        window.on_apply_system_theme(move |dark: bool| {
            let Some(w) = weak.upgrade() else { return };
            if store_theme.borrow().theme_pref() != "system" {
                return; // the user pinned a theme meanwhile
            }
            apply_dark_mode(&w, &bufs_theme, dark);
            if let Some(editor) = editor_weak.upgrade() {
                sync_editor_theme(&w, &editor);
                if editor.get_editor_open() {
                    let content = editor.get_editor_content();
                    editor_syntax::refresh(&editor, content.as_str());
                }
            }
        });
        let weak = window.as_weak();
        // `Weak::upgrade` may only run on the UI thread, so the worker never
        // touches it: the event-loop closure upgrades, probes AppKit and flags
        // a closed window back through this flag.
        let closed = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        std::thread::spawn(move || loop {
            std::thread::sleep(std::time::Duration::from_secs(2));
            let weak_ui = weak.clone();
            let closed_ui = closed.clone();
            let dead = slint::invoke_from_event_loop(move || {
                let Some(w) = weak_ui.upgrade() else {
                    closed_ui.store(true, std::sync::atomic::Ordering::SeqCst);
                    return;
                };
                let Some(dark) = system_is_dark() else {
                    return; // OS could not tell; keep what is on screen
                };
                if w.get_theme_pref() == "system" && w.get_dark_mode() != dark {
                    w.invoke_apply_system_theme(dark);
                }
            })
            .is_err();
            if dead || closed.load(std::sync::atomic::Ordering::SeqCst) {
                break;
            }
        });
    }
}
