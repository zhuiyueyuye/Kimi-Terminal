// 本项目由 fileterm 二开而来
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

#[cfg(target_os = "macos")]
fn set_macos_process_name() {
    use objc2_foundation::{NSProcessInfo, NSString};

    NSProcessInfo::processInfo().setProcessName(&NSString::from_str("Kimi Terminal"));
}

fn main() {
    #[cfg(target_os = "windows")]
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--fileterm-scheduler-diagnostic")
    {
        fileterm_lib::services::logging::run_scheduler_helper();
        return;
    }
    #[cfg(target_os = "windows")]
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--fileterm-portable-update")
    {
        if fileterm_lib::services::updates::portable::run_helper().is_err() {
            std::process::exit(1);
        }
        return;
    }
    #[cfg(target_os = "windows")]
    fileterm_lib::services::updates::portable::cleanup_completed();
    // The intranet edition has no external Agent/CLI or MCP transport.
    if std::env::args_os().nth(1).is_some() {
        eprintln!("External automation is unavailable in Kimi Terminal Intranet Beta");
        std::process::exit(2);
    }
    #[cfg(target_os = "macos")]
    set_macos_process_name();
    fileterm_lib::run()
}
