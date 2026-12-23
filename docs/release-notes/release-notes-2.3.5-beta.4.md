# FileTerm 2.3.5-beta.4 — 同步页排版与简化设置

- GitHub Gist 页面按连接信息、同步密码、手动同步分组；增大控件间距，去掉重复说明。上传与下载分行，恢复方式下拉框保持合适宽度；窄窗口自动换行。
- 移除“会话安全”设置、启动锁屏、空闲锁屏及手动锁屏入口；已有锁屏设置不再生效。
- 同步密码直接在 Gist 页面设置，已有密码默认收起。自动迁移旧备份密码，保留旧配置原文件；密码和 Token 在安装目录本机加密保存，界面不读取明文。
- 云端配置继续加密。其他电脑使用相同同步密码；更换密码后须重新上传，才能更新云端配置的密码。
- 延续 Alt 数字切换标签、可定制快捷键、记住退出选择、左侧 SFTP、无 AI/监控/启动更新检查及安装目录 FileTermData 存储。
- Windows x64 安装包不内置、不下载 WebView2，目标电脑需已安装运行时。

本地未签名 Beta 安装包；未创建公开 GitHub Release。

## FileTerm 2.3.5-beta.4 — Sync layout and simpler settings

- Group Gist settings into connection, encryption password and manual sync sections. Increase spacing and remove duplicate hints. Upload and download have separate rows; restore mode has a bounded width and narrow windows stack controls.
- Remove Session Security, startup/idle locking and the manual lock entry point. Previously saved lock settings no longer take effect.
- Set the sync password directly on the Gist page. Existing passwords are collapsed by default. Migrate the old backup password while preserving the original file; local credentials remain encrypted and plaintext is never returned to the UI.
- Remote configuration remains encrypted. Use the same sync password on other computers; upload again after changing it to update the remote backup password.
- Preserve Alt-number tab selection, customizable shortcuts, remembered exit choices, left-side SFTP and installation-local FileTermData. AI, monitoring and startup update checks remain disabled.
- The Windows x64 installer excludes WebView2 and does not download it; the runtime must already be installed.

Unsigned local Beta build. No public GitHub Release was created.
