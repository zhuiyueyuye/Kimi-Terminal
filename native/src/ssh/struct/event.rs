use tokio::sync::mpsc::UnboundedSender;
use tokio::task::JoinHandle;

use crate::config::PortForward;

use super::{
    CredentialResponder, HostKeyResponder, MfaResponder,
    RemoteEntry, RuntimeTunnelInfo, SessionCommand,
};

/// Events emitted back to the UI thread.
#[derive(Debug, Clone)]
pub enum SessionEvent {
    /// Free-form status text for the tab header / status line.
    Status(String),
    /// A chunk of stdout/stderr output from the remote shell.
    Output(String),
    /// Fence emitted by a session worker right after writing an interrupt
    /// (`Ctrl+C`, `0x03`) to the PTY. Output queued before this fence belongs to
    /// an earlier epoch, so any terminal-query reply (`CSI 6n` CPR, etc.)
    /// produced from that pre-interrupt output is dropped instead of being sent
    /// after `0x03` and echoed by the shell.
    InterruptEpoch(u64),
    /// Connection is up.
    Connected,
    /// Connection closed (either cleanly or after an error).
    Closed(String),
    /// The server presented a host key that is unknown or has changed; the UI
    /// must show a confirmation dialog and answer via `responder` (#109-5). The
    /// handler is blocked awaiting that answer.
    HostKeyPrompt {
        host: String,
        port: u16,
        key_type: String,
        fingerprint: String,
        /// True when a *different* key was previously stored (possible MITM).
        changed: bool,
        responder: HostKeyResponder,
    },
    /// The session is missing a username and/or password; the UI must prompt for
    /// them and answer via `responder`. The auth flow is blocked meanwhile (#110).
    CredentialPrompt {
        session_id: String,
        host: String,
        user: String,
        need_user: bool,
        need_password: bool,
        responder: CredentialResponder,
    },
    /// A keyboard-interactive challenge that isn't the account password —
    /// typically an MFA / OTP / verification-code prompt from a bastion such as
    /// JumpServer. The UI shows `prompt` and answers via `responder`; the auth
    /// flow is blocked meanwhile (#86-MFA).
    MfaPrompt {
        session_id: String,
        host: String,
        /// The server's prompt text, e.g. "MFA code: " / "Verification code:".
        prompt: String,
        /// Whether typed input should be visible (false = hide, like a password).
        echo: bool,
        responder: MfaResponder,
    },

    /// A command the user ran in the terminal, captured via the shell hook
    /// (OSC 697) so it can join the command-box history (#113).
    CommandRan(String),

    /// Runtime tunnel state changed (#206).
    TunnelUpdate(Vec<RuntimeTunnelInfo>),

    // --- SFTP events -------------------------------------------------------
    /// The shell's current working directory changed (parsed from OSC 7).
    CwdChanged(String),
    /// SFTP directory listing arrived.
    SftpEntries {
        path: String,
        entries: Vec<RemoteEntry>,
    },
    /// Folder names of one directory, for path completion. A peek never
    /// navigates the panel; a stale answer is dropped by its `path`.
    SftpDirPeek {
        path: String,
        names: Vec<String>,
    },
    /// Free-form SFTP status message (progress, errors, etc.).
    SftpStatus(String),
    /// A directory listing failed (e.g. permission denied): show the message and
    /// stop the panel's loading spinner without disturbing the current view (#112).
    SftpError(String),
    /// File-transfer progress / completion (download or upload).
    SftpTransfer {
        id: String,
        name: String,
        is_upload: bool,
        transferred: u64,
        total: u64,
        /// Source time for cumulative SFTP bytes; None for ZMODEM file offsets.
        sampled_at: Option<std::time::Instant>,
        /// Supplied once, with the initial queued row. Never contains credentials.
        route: Option<Box<crate::sftp::TransferRoute>>,
        state: u8, // 0 = active, 1 = done, 2 = error
        msg: String,
    },
    /// A remote text file loaded for the built-in viewer/editor (#70). On
    /// failure (too large, binary, non-UTF-8, I/O error) `error` is non-empty
    /// and `content` is empty.
    SftpFileText {
        path: String,
        name: String,
        content: String,
        edit: bool,
        error: String,
    },
    /// A double-clicked file could not be opened as text (#493): download it
    /// the usual way instead (download folder, conflict prompt and all).
    SftpDownloadInstead { path: String },
    /// A download finished writing into the local directory `path`. The
    /// dual-pane view refreshes its local browser when it shows that folder,
    /// so freshly downloaded files appear without a manual refresh.
    LocalFilesChanged { path: String },
}

/// Handle retained by the UI layer to talk to a running session.
pub struct SessionHandle {
    #[allow(dead_code)] // used by future resize / reconnect flows
    pub tab_id: String,
    pub commands: UnboundedSender<SessionCommand>,
    #[allow(dead_code)] // keep alive; detach on Drop is fine for v0.1
    pub join: JoinHandle<()>,
}

impl SessionHandle {
    pub fn send_raw(&self, bytes: Vec<u8>) {
        let _ = self.commands.send(SessionCommand::RawInput(bytes));
    }

    pub fn resize(&self, cols: u32, rows: u32) {
        let _ = self.commands.send(SessionCommand::Resize(cols, rows));
    }


    pub fn add_tunnel(&self, id: String, forward: PortForward) {
        let _ = self
            .commands
            .send(SessionCommand::AddTunnel { id, forward });
    }

    pub fn stop_tunnel(&self, id: String) {
        let _ = self.commands.send(SessionCommand::StopTunnel(id));
    }

    pub fn start_tunnel(&self, id: String) {
        let _ = self.commands.send(SessionCommand::StartTunnel(id));
    }

    pub fn delete_tunnel(&self, id: String) {
        let _ = self.commands.send(SessionCommand::DeleteTunnel(id));
    }


    pub fn close(&self) {
        let _ = self.commands.send(SessionCommand::Close);
    }
}
