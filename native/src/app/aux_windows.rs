//! Process, system-info and editor auxiliary window callbacks.

use super::*;
pub(super) fn wire_editor_window_chrome(ctx: &WinCtx) {
    let WinCtx { editor_win, .. } = ctx;
    {
        // The OS close button goes through the unsaved-changes check; the
        // actual close (`close-editor`) is wired with the other editor logic
        // in `editor_host::wire_editor_host`.
        let close_request = editor_win.as_weak();
        editor_win.window().on_close_requested(move || {
            if let Some(editor) = close_request.upgrade() {
                editor.invoke_request_close();
            }
            slint::CloseRequestResponse::KeepWindowShown
        });
    }
    {
        let weak = editor_win.as_weak();
        editor_win.on_win_drag(move || {
            if let Some(w) = weak.upgrade() {
                w.window().with_winit_window(|ww| {
                    let _ = ww.drag_window();
                });
                schedule_slint_pointer_ungrab(weak.clone());
            }
        });
    }
    {
        use i_slint_backend_winit::winit::window::ResizeDirection;
        let weak = editor_win.as_weak();
        editor_win.on_win_resize_se(move || {
            if let Some(w) = weak.upgrade() {
                w.window().with_winit_window(|ww| {
                    let _ = ww.drag_resize_window(ResizeDirection::SouthEast);
                });
                schedule_slint_pointer_ungrab(weak.clone());
            }
        });
    }
}

/// Always-on-top pin (#450): a pinned main window would otherwise cover its own
/// editor and monitor windows, so they follow its pin state.
pub(super) fn wire_pin_on_top(ctx: &WinCtx) {
    let WinCtx {
        window,
        editor_win,
        ..
    } = ctx;
    let editor_weak = editor_win.as_weak();
    window.on_pinned_changed(move |pinned| {
        if let Some(w) = editor_weak.upgrade() {
            w.set_pinned(pinned);
        }
    });
}
