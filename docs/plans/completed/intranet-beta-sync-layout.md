# Intranet beta: Gist layout and removal of session security

Completed locally as 2.3.5-beta.4. Installer, checksum and verification report are in `release/`. No Git metadata was available; no branch, commit or public release was created. Space and group connection settings, sync encryption, upload and download; use responsive layouts and existing controls/theme tokens. Remove the Session Security category, startup/idle lock and manual lock entry points.

Keep Gist backups encrypted. Store the sync password in the encrypted installation-local Gist config and migrate only the old backup password, without applying lock settings or changing the legacy file. Public bridge responses return presence flags only.

Validate migration and encryption, settings interactions, responsive theme layouts and repository gates; build and verify a new unsigned Windows x64 installer without WebView2. Preserve prior artifacts and report unavailable native/live-service checks.

## Implementation and validation

- Dedicated Gist layout and password components use shared buttons, dropdowns, feedback and confirmation dialogs. Scoped CSS supplies responsive spacing and semantic colors.
- Removed the session-security controller/state/category, shell hook, lock overlay/button props and native command registrations. Kept unrelated connection/key encryption intact.
- Gist password migration and retrieval live in `services/gist/password.rs`; the existing service remains below 400 lines. No modified business source exceeded 1,000 lines. Core types and i18n dictionaries are exempt; no mandatory large-file split was needed.
- Typecheck, lint, formatting and Clippy passed. Rust/contract: 794 passed, 1 ignored. Renderer: 254 passed with the existing missing-Git-Bash CSS contract failure. Real-component browser interactions and four-theme responsive checks passed.
- Built, hashed and checked the unsigned x64 NSIS package without WebView2. Native interactive and live external-service testing was not performed. See the verification report for limits.
