# FileTerm 2.3.5-beta.3 — 设置与快捷键

- 关闭连接中或已连接的标签页时直接关闭；鼠标和快捷键行为一致。
- 退出确认增加“记住我的选择”；在“设置 → 界面与概览 → 关闭窗口时”切换每次询问、最小化到托盘、直接退出。取消不会保存选择；未保存编辑文件仍走原有保护流程。
- 语言选择移入“界面与概览”，保留语言本地名称。
- 配置同步页改为 GitHub Gist：Token、Gist ID、测试连接、上传、合并/覆盖下载；首次上传可创建 Secret Gist。连接、SSH 密钥及可跨设备的界面/快捷键设置均加密传输，Token 仅在本机加密保存。
- 新增快捷键页，Windows/Linux 可更改标签选择/切换、新建、关闭、设置、终端查找和分屏。检测重复与保留组合，支持单项和全部还原；Alt+1…8 与 Alt+9 仍是默认标签快捷键。
- 系统、编辑器、终端复制/粘贴与字号等固定快捷键列出供查阅。macOS 原生快捷键保持固定。
- 延续无 AI/MCP、无资源监控、无启动自动更新检查；运行数据保存在安装目录的 FileTermData。
- Windows x64 安装包不内置、不下载 WebView2，目标电脑需已安装该运行时。

本地未签名 Beta 安装包，未创建公开 GitHub Release。

## FileTerm 2.3.5-beta.3 — Settings and shortcuts

- Connecting and connected tabs close immediately from the mouse or keyboard.
- The exit dialog can remember the selected action. Change it under Settings → Interface & Overview → When closing the window. Cancel never saves a choice; unsaved editor files retain their existing safeguards.
- Language selection now lives under Interface & Overview.
- Configuration sync now uses GitHub Gist with a Token, Gist ID, connection test, encrypted upload and merge/replace download. The first upload can create a Secret Gist. Connections, SSH keys and portable interface/shortcut preferences are encrypted; the sync Token stays encrypted locally.
- Windows/Linux users can customize tab selection/navigation, new/close tab, settings, terminal find and split shortcuts. Duplicate and reserved chords are rejected. Individual and global reset are available. Alt+1…8 and Alt+9 remain the defaults.
- OS, editor, clipboard and terminal zoom shortcuts are documented as fixed. macOS native bindings remain fixed.
- AI/MCP, resource monitoring and startup update checks remain disabled. Runtime data stays in FileTermData beside the executable.
- The Windows x64 installer excludes WebView2 and does not download it; the runtime must already be installed.

Unsigned local Beta build. No public GitHub Release was created.
