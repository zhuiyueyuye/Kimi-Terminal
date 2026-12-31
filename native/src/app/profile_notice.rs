use super::*;

pub(super) fn load_profile() -> Result<ConfigStore> {
    let error = match ConfigStore::load() {
        Ok(store) => return Ok(store),
        Err(error) => error,
    };
    let path = crate::config::data_dir().join("sessions.json");
    if crate::config::recovery_available(&path) {
        let answer = rfd::MessageDialog::new()
            .set_level(rfd::MessageLevel::Warning)
            .set_title("Kimi Terminal · 配置恢复")
            .set_description(format!("{} 无法读取。\n\n已验证同目录的自动备份。是否恢复？损坏的文件会保留为 sessions.json.corrupt。选择“否”将退出，不修改配置。", path.display()))
            .set_buttons(rfd::MessageButtons::YesNo).show();
        if answer == rfd::MessageDialogResult::Yes {
            let restored = crate::config::recover_snapshot(&path).and_then(|_| ConfigStore::load());
            if restored.is_err() {
                rfd::MessageDialog::new()
                    .set_level(rfd::MessageLevel::Error)
                    .set_title("Kimi Terminal · 恢复未完成")
                    .set_description("请检查目录写入权限、可用空间和备份。不要删除 secret.key。")
                    .show();
            }
            return restored;
        }
    } else {
        rfd::MessageDialog::new().set_level(rfd::MessageLevel::Error)
            .set_title("Kimi Terminal · 无法加载配置")
            .set_description(format!("请检查配置目录是否可读写、sessions.json 是否完整，以及 secret.key 是否与其匹配。\n请勿删除原文件。\n\n{}", path.display()))
            .show();
    }
    Err(error)
}

// Called by the UI-thread store. Defer until the callback releases its borrow.
pub(super) fn save_notice(saved: bool) {
    thread_local! { static SHOWING: Cell<bool> = const { Cell::new(false) }; }
    if !SHOWING.with(|flag| flag.replace(!saved)) && saved {
        return;
    }
    slint::Timer::single_shot(std::time::Duration::ZERO, move || {
        NEW_WINDOW_CORE.with(|slot| {
            if let Some(core) = slot.borrow().as_ref() {
                for state in core.window_states.borrow().values() {
                    if let Some(w) = state.weak.upgrade() {
                        w.set_profile_unsaved(!saved);
                    }
                }
            }
        });
    });
}
