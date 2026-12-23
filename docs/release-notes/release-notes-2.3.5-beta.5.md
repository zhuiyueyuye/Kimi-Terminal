# FileTerm 2.3.5-beta.5 — 精简界面与快速切换连接

- 移除首页侧栏“后台会话”和“文件传输”入口，保留文件传输与会话能力。
- 顶部“文件、视图、窗口”文字由 12px 调整为 14px，扩大左右点击范围。
- 终端标签栏右侧新增常驻“连接管理器”按钮。点击打开连接列表，选择另一连接时保留当前终端。
- 设置中互换“快捷键”和“应用更新”的位置。
- 应用图标固定为经典图标；标签固定为单行；启动时记住上次窗口大小。删除相应设置区块，自动兼容旧配置及同步导入。
- 保留之前的内网版改动：Alt 数字切换、左侧 SFTP、安装目录存储、手动 Gist 同步、无 AI/监控/启动自动更新。CEF 实验继续弃用。
- Windows x64 安装包不内置、不下载 WebView2；使用电脑上已安装的运行时。

本地未签名 Beta 安装包；未创建公开 GitHub Release。

## FileTerm 2.3.5-beta.5 — Simpler navigation and connection access

- Remove the Background Sessions and File Transfers entries from the home sidebar while retaining session and transfer capabilities.
- Increase File, View and Window menu text from 12px to 14px with wider click targets.
- Add a persistent Connection Manager button on the right of the terminal tab bar. Opening another connection retains the current terminal.
- Swap Keyboard Shortcuts and App Updates in Settings.
- Fix the classic app icon, single-row tabs and remembered window size. Remove their settings sections and normalize older and imported preferences.
- Preserve previous intranet changes, including Alt-number shortcuts, left-side SFTP, installation-local storage and manual encrypted Gist sync. AI, monitoring and startup update checks remain disabled; the CEF experiment remains abandoned.
- The Windows x64 installer excludes WebView2 and does not download it; the runtime must already be installed.

Unsigned local Beta build. No public GitHub Release was created.
