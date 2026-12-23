use std::sync::Arc;
use std::time::{Duration, Instant};

use serde::Serialize;
use serde_json::Value;
use tauri::{AppHandle, Emitter, Manager};
use tokio::sync::oneshot;
use tokio::time::{sleep, timeout};
use tokio_util::sync::CancellationToken;

use crate::sessions::WorkerCmd;
use crate::AppError;

/// Keep the foreground credential dialog alive long enough for a user to
/// switch back to Kimi Terminal, enter the password, and submit it. This is still
/// bounded so an abandoned request cannot wait forever.
pub const PRIVILEGED_PASSWORD_PROMPT_TIMEOUT: Duration = Duration::from_secs(300);
const MAX_REMOTE_EXEC_COMMAND_BYTES: usize = 64 * 1024;
const MAX_REMOTE_EXEC_CWD_BYTES: usize = 4 * 1024;
const MAX_REMOTE_EXEC_TAB_ID_BYTES: usize = 256;
pub const DEFAULT_REMOTE_EXEC_TIMEOUT_MS: u64 = 60_000;
pub const MIN_REMOTE_EXEC_TIMEOUT_MS: u64 = 1_000;
pub const MAX_REMOTE_EXEC_TIMEOUT_MS: u64 = 120_000;
const MAX_REMOTE_EXEC_SECRET_BYTES: usize = 4 * 1024;
const NETWORK_DEVICE_RAW_OUTPUT_BYTES: usize = 64 * 1024;
const NETWORK_DEVICE_RAW_IDLE_SETTLE: Duration = Duration::from_millis(200);
const NETWORK_DEVICE_RAW_POLL_INTERVAL: Duration = Duration::from_millis(50);
pub const SUDO_PASSWORD_NEEDED: &str = "SUDO_PASSWORD_NEEDED";
pub const SU_PASSWORD_NEEDED: &str = "SU_PASSWORD_NEEDED";
pub const SUDO_PASSWORD_CANCELLED: &str = "SUDO_PASSWORD_CANCELLED";
pub const SU_PASSWORD_CANCELLED: &str = "SU_PASSWORD_CANCELLED";
pub const SUDO_AUTH_FAILURE: &str = "SUDO_AUTH_FAILURE";
pub const SU_AUTH_FAILURE: &str = "SU_AUTH_FAILURE";
/// Stable result code returned when a background exec command needs input
/// that cannot be collected on the independent channel. The user must finish
/// that operation in the visible SSH terminal and retry the non-interactive
/// command afterwards.
pub const REMOTE_INTERACTIVE_INPUT_REQUIRED: &str = "REMOTE_INTERACTIVE_INPUT_REQUIRED";
/// Network-device sessions do not have a POSIX working directory. Callers
/// must send the native CLI command without a `cd` context.
pub const NETWORK_DEVICE_CWD_UNSUPPORTED: &str = "NETWORK_DEVICE_CWD_UNSUPPORTED";
/// sudo/su credentials are meaningful only for a server shell and must never
/// be routed into a network-device terminal command.
pub const NETWORK_DEVICE_PRIVILEGE_UNSUPPORTED: &str = "NETWORK_DEVICE_PRIVILEGE_UNSUPPORTED";
/// Raw network-device commands must stay single-line so one tool call cannot
/// smuggle a second command through the visible terminal.
pub const NETWORK_DEVICE_COMMAND_INVALID: &str = "NETWORK_DEVICE_COMMAND_INVALID";
/// Writing to a terminal is allowed only after the caller explicitly makes it
/// the active workspace session.
pub const VISIBLE_TERMINAL_SESSION_NOT_ACTIVE: &str = "VISIBLE_TERMINAL_SESSION_NOT_ACTIVE";
pub const REMOTE_REQUEST_CANCELLED: &str = "REMOTE_REQUEST_CANCELLED";

/// Local-only prompt lifecycle (credential kind code, status); never includes input.
pub type PrivilegedPromptNotice = Arc<dyn Fn(&str, &str) + Send + Sync>;

#[derive(Clone)]
pub struct RemoteExecRequest {
    pub tab_id: String,
    pub command: String,
    pub cwd: Option<String>,
    pub timeout_ms: Option<u64>,
    /// Optional identity binding. Local callers may leave it
    /// unset; a bound request is rejected if the SSH target changes before
    /// the isolated exec channel starts.
    pub expected_session_revision: Option<String>,
    /// One-shot values supplied by a trusted local caller. They are never
    /// logged, persisted, or returned to the caller.
    pub sudo_password: Option<String>,
    pub su_password: Option<String>,
    pub save_sudo_password: bool,
    pub save_su_password: bool,
    /// Whether a missing privileged credential may be resolved through the
    /// local Kimi Terminal password prompt.
    pub allow_local_privileged_prompt: bool,
    /// Optional progress hook to show
    /// that the tool call is waiting for the user in the foreground Kimi Terminal
    /// window.
    pub privileged_prompt_notice: Option<PrivilegedPromptNotice>,
}

include!("remote_exec.rs");
include!("privileged_exec.rs");
include!("validation.rs");
include!("tests.rs");
