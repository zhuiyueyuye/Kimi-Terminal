# FileTerm 2.3.5-beta.1 — 内网版

- 移除 AI 助手、模型服务配置、外部 Agent 启动及 MCP/Agent CLI 接入。AI 提供商和 MCP 服务模块不参与此版本编译。
- 取消资源监控界面和自动采集，旧连接配置不能重新启用采集。
- SFTP 文件管理器移至终端左侧；本地文件/远程目录树与远程文件上下排列。保留上传下载、拖放、文件编辑、重命名、删除、权限、收藏、目录跟随、Root 视图、命令与隧道入口。
- 文件侧栏支持拖动、方向键、Home/End 调整宽度；按连接记忆宽度，保留专注模式和收起展开。
- 启动时不检查 GitHub 更新，包括已有偏好曾开启自动检查的升级安装。手动检查仍可使用。
- 延续 Windows/Linux Alt+1…8 按位置切换标签、Alt+9 切换最后标签的行为；macOS 保持 Cmd+数字。
- Windows x64 安装包内置 WebView2 离线安装器，缺少运行库时无需在线下载。

本地 Windows x64 测试安装包，未签名；未创建公开 GitHub Release。

## FileTerm 2.3.5-beta.1 — Intranet edition

- Removed the AI assistant, model settings, external Agent launcher and MCP/Agent CLI. AI provider and MCP service modules are excluded from this build.
- Removed resource monitoring and automatic collection. Existing connection preferences cannot re-enable collection.
- Moved the complete SFTP file manager to the left of the terminal, with local files/directory tree above remote files. Existing file operations, Root view, commands, tunnels and directory following remain available.
- Added a resizable file sidebar with mouse and keyboard controls, per-connection width persistence and collapse/focus modes.
- Disabled startup update checks, including when upgrading with an existing automatic-update preference. Manual checks remain available.
- Retained Alt+1…8 and Alt+9 tab switching on Windows/Linux, and Cmd+number on macOS.
- Bundled the WebView2 offline installer in the Windows x64 setup executable.

This is an unsigned local Windows x64 Beta build. No public GitHub Release was created.
