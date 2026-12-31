use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use crate::config::Session;
#[derive(Clone, Default)]
pub(crate) struct TabStatus {
    pub(crate) host: String,
    pub(crate) user: String,
    pub(crate) session_id: String,
    pub(crate) state: u8,
    /// Original serial settings, independent of edits to the saved session.
    pub(crate) serial_session: Option<Arc<Session>>,
    /// Close was requested, but the worker has not acknowledged port release.
    pub(crate) serial_stopping: bool,
    /// True for built-in local shell tabs (system:*). Those should show the
    /// local machine's resource panel, not the (empty) remote stats fields.
    pub(crate) is_local: bool,
    /// True for an RDP tab. A remote desktop carries no CPU, memory or disk
    /// figures — there is nothing on the far side to ask — so the panel shows
    /// the session's own telemetry (`resolution`, `fps`, `net`) instead of
    /// reporting zeros as if they were measurements.
    pub(crate) is_rdp: bool,
}

pub(crate) type TabStatuses = Arc<Mutex<HashMap<String, TabStatus>>>;
