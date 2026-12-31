//! The transport helpers used by SSH automation, without terminal UI rendering.
//! Both build modes compile the same implementations.
#[path = "impls/args.rs"]
pub(crate) mod args;
#[path = "impls/encoding.rs"]
mod encoding;
#[path = "impls/zmodem.rs"]
pub(crate) mod zmodem;
pub(crate) use encoding::TerminalEncoding;

// Exercise real PTY lifetime and tail delivery before the desktop build.
#[cfg(test)]
#[path = "impls/local.rs"]
pub(crate) mod local;
