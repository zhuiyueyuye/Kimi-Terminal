# Intranet beta: settings and daily workflow

Completed locally as 2.3.5-beta.3. Installer and checksums are in `release/`; see `release/FileTerm-2.3.5-beta.3-verification.md` for validation and limits. No Git metadata was present, so no branch, commit, PR or public release was created.

Implement tab closing without confirmation, remembered window close choices, language under Interface & Overview, GitHub Gist configuration sync, and a working shortcut editor. Preserve the existing installation-local data layout and no-WebView2 installer.

Shortcut ownership: OS window actions (Alt+F4, Alt+Tab), native macOS menu accelerators, clipboard, terminal zoom, file operations and remote shell control keys remain fixed. Application tab selection/navigation and terminal split/find shortcuts are customizable on Windows/Linux. Bindings use exact modifiers, reject reserved/duplicate combinations, ignore IME and shortcut capture fields, and capture tab navigation before xterm. Native macOS bindings remain fixed where the menu owns them.

Gist is manual only: token and Gist ID, secret Gist creation, encrypted upload and download; no startup requests. Keep local tokens out of export. Validate payload and HTTP errors before import. Use the existing backup password from Security settings and encrypted connection/key bundle.

Validate with repository gates, behavior tests for close choices and shortcut conflicts, mocked Gist HTTP tests, browser settings checks, and a Windows x64 NSIS build without embedded WebView2. Record unavailable checks honestly.

## Implementation and validation

- Removed the obsolete tab-confirm state, callbacks and modal binding; single tab/pane closing uses the workspace close actions directly.
- Stored closeBehavior and keyboardShortcuts in UiPreferences. Language and close behavior are interface sections. Shortcut recording shares the same definitions and matcher as tab capture and xterm.
- Added dedicated Rust Gist transport/config modules, commands, bridge contracts and settings controller. Reused existing encrypted backup format with optional portable UI configuration. Token stays local; remote settings pass a field allowlist.
- No modified business source exceeded 1,000 lines. New services and settings controls are separate responsibility modules. Existing core type aggregation and localization dictionaries are size-exempt; no mechanical splitting was required.
- Typecheck, lint, formatting, Clippy and 792 Rust/contract tests passed (1 ignored). Renderer 254 passed with the pre-existing missing-Git-Bash failure. Added workflow tests, mocked HTTP/encryption tests and real React browser integration checks passed.
- Built and hashed the unsigned x64 NSIS installer without WebView2. Verified the current native development process and installation-local WebView2 data; native interactive terminal automation was not performed under the computer-use restriction. No live Gist account or remote SSH server was used.
