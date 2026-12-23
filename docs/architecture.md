# Kimi Terminal 1.0.0 技术说明

Windows x64 桌面程序从 `apps/tauri/src-tauri/src/main.rs` 启动。运行时在 `lib/runtime.rs` 中初始化应用状态、注册命令并创建窗口与托盘。应用标识为 `com.kimiterminal.desktop`。

## 打开连接

1. React 入口为 `apps/tauri/src/renderer/main.tsx`，工作区操作集中在 `hooks/workspace-tabs-session-actions.ts`。
2. `src/bridge/tauri-api.ts` 将 openProfile 调用映射到 app_open_profile。
3. Rust 端的 `commands/tab_layout.rs` 读取连接配置，更新最近使用记录并创建工作区标签。协议实现位于 `sessions/`，传输队列位于 `services/transfers/`。
4. 终端与文件侧栏复用当前会话。连接管理、终端、文件面板和偏好设置分别位于 `src/renderer/features/` 下的独立目录。

## 配置与发布

`storage/installation.rs` 在程序目录旁建立 KimiTerminalData，存放配置、缓存、WebView2 数据和日志。更换安装目录前须备份数据。

构建脚本同步根版本、编译共享包和前端，再通过 Tauri 生成 NSIS 安装程序。Windows 更新使用浏览器打开私有仓库发布页，无需在应用内保存仓库凭据。发布流程见 `.github/workflows/windows.yml`。
