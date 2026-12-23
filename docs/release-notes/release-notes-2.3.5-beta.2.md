# FileTerm 2.3.5-beta.2 — 内网版修复

- 修复左侧窄文件面板展开 SFTP 信息时左侧文字被裁剪的问题；浮层完整显示，并适配矮窗口、四种主题、键盘和鼠标关闭。
- Windows 安装版运行数据统一放到安装目录下的 `FileTermData`：配置、连接、密钥库、日志、WebView2 缓存及临时工作文件。
- 首次启动自动复制迁移旧连接配置与密钥，保留原文件，不覆盖已经存在的目标配置。迁移后的密码仍能在同一设备解密。
- 目录不可写时明确提示，不静默回退到 Windows 临时目录。原有便携版 config 继续使用。
- 延续无 AI/MCP、无资源监控、无启动自动更新检查，以及 Alt+数字切换标签。
- 交付不内置 WebView2 的 Windows x64 安装包，目标电脑须预先安装 WebView2 Runtime。安装程序自身可能短暂使用系统临时目录，应用运行数据使用安装目录。

本地未签名 Beta 安装包，未创建公开 GitHub Release。

## FileTerm 2.3.5-beta.2 — Intranet fixes

- Fixed clipped SFTP information in the narrow left file panel. The popover respects window boundaries and supports four themes, short windows, Escape and outside-click dismissal.
- Windows installations keep configuration, connections, SSH keys, logs, WebView2 cache and runtime temporary files under `FileTermData` beside the executable.
- Existing configuration and encryption keys are copied on first launch. Original files remain intact and existing destination configuration is preserved. Migrated credentials remain decryptable on the same device.
- Unwritable installation directories produce an explicit error instead of falling back to the system temporary directory. Existing portable config directories remain supported.
- AI/MCP, resource monitoring and automatic startup update checks remain removed. Alt+number tab switching remains available.
- The Windows x64 installer excludes WebView2; the runtime must already be installed. The installer itself may briefly use the system temporary directory, while application runtime data uses the installation directory.

Unsigned local Beta build. No public GitHub Release was created.
