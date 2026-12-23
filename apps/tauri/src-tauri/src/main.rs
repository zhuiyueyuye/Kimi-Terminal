#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]


fn main() {
    #[cfg(target_os = "windows")]
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--kimiterminal-scheduler-diagnostic")
    {
        kimiterminal_lib::services::logging::run_scheduler_helper();
        return;
    }
    #[cfg(target_os = "windows")]
    if std::env::args_os()
        .nth(1)
        .is_some_and(|arg| arg == "--kimiterminal-portable-update")
    {
        if kimiterminal_lib::services::updates::portable::run_helper().is_err() {
            std::process::exit(1);
        }
        return;
    }
    #[cfg(target_os = "windows")]
    kimiterminal_lib::services::updates::portable::cleanup_completed();
    // The intranet edition has no external Agent/CLI or MCP transport.
    if std::env::args_os().nth(1).is_some() {
        eprintln!("External automation is unavailable in Kimi Terminal");
        std::process::exit(2);
    }

    kimiterminal_lib::run()
}
