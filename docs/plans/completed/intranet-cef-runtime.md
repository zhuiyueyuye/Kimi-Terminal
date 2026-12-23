# FileTerm Windows CEF experiment

Status: abandoned by the user on 2026-12-08. Continue with the existing Tauri 2 / WebView2 beta.4 application. Do not resume the CEF migration unless the user requests it again.

The experimental scripts and installer artifacts were removed from `apps/tauri/experiments/cef/` and `release/` and archived under `apps/tauri/build/abandoned/cef-2026-12-08/`. Generated build caches remain inactive under the ignored build directory. The record below describes the previous experiment, not the active application.

The user authorizes replacing WebView2 while preserving the existing features. Try the official Tauri 3 alpha CEF runtime in a generated staging tree under `apps/tauri/build/cef-source`; keep the beta.4 production sources, lockfiles and installers intact. Do not introduce Electron.

Reuse the full React/xterm/Monaco frontend and Rust protocol/storage services. Adapt runtime selection, CEF subprocess startup, native webview integration, installation-local cache, IPC and packaging. Pin the official alpha dependency versions. Ship Chromium with the installer; never require a preinstalled WebView2 or download it at installation.

Build and check the full application, test protocol contracts and renderer behavior, inspect linked/runtime dependencies and local storage, and clearly distinguish an experimental build from verified feature parity. Do not substitute a mock UI or silently drop unsupported features. Record concrete blockers if the alpha cannot preserve required behavior.

Sources: [Tauri CEF](https://v3.tauri.app/develop/cef/), [Tauri 3 migration](https://v3.tauri.app/start/migrate/from-tauri-2/).

Completed as an explicitly experimental Windows x64 build on 2026-12-08. Reproducible staging, pinned dependencies, CEF/NSIS downloads, packaging and verification live in `apps/tauri/experiments/cef/`. The installer is `release/FileTerm-2.3.5-beta.4.cef.1-windows-x64-cef-setup.exe`. It contains CEF and removes the WebView2 installation section. The original beta.4 installer remains unchanged.

The full native suite passed (794 tests, one ignored), Clippy and TypeScript checks passed, and real CEF integration checks exercised native IPC, local PTYs, Alt+2/Alt+3, settings and a separate connection editor. Renderer tests have one existing environment-dependent CSS script failure; 254 passed. Source lint and formatting passed after excluding generated build/tool directories. The broad Prettier directory command cannot enumerate a local Visual Studio cache directory, so equivalent source-file enumeration was used for formatting verification.

The final package was regenerated after an interrupted compression and verified against 237 payload hashes. Packaging now replaces the delivery file only after NSIS finishes. This is not a claim of complete parity: upstream CEF on Windows lacks Chromium sandboxing, this host uses the DOM terminal fallback after GPU initialization fails, and real remote-server, clean-machine installation and interactive uninstall tests remain outstanding. See the matching verification report in `release/`.
