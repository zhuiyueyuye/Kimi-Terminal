# Kimi Terminal

面向 Windows x64 的远程终端与文件管理工具。可以在同一个工作区里切换多台主机，用 SSH 执行命令，同时在侧栏浏览远程目录、上传或下载文件。

## 安装 1.0.1-beta

1. 登录有仓库访问权限的 GitHub 账号，打开 [Windows 下载页](https://github.com/zhuiyueyuye/Kimi-Terminal/releases/tag/v1.0.1-beta)。
2. 下载 `Kimi-Terminal-1.0.1-beta-Windows-x64-Setup.exe` 和同名的 `.sha256` 校验文件。
3. 在下载目录运行下面的 PowerShell 命令。确认输出的哈希与校验文件一致，再运行安装程序。安装目录需要当前用户有写入权限。

```powershell
Get-FileHash .\Kimi-Terminal-1.0.1-beta-Windows-x64-Setup.exe -Algorithm SHA256
```

此版本未配置代码签名。安装程序采用内网免联网模式（`webviewInstallMode: skip`），不会尝试联网下载 WebView2 运行时；目标主机需已自带 WebView2（Windows 10 21H2+ / Windows 11 通常默认内置）。

## 第一次连接

- 在连接管理器中新建 SSH 连接，填写主机、端口、用户名和认证方式。首次连接时向管理员核对主机指纹。
- 打开会话后，可在左侧切换连接、浏览本地与远程目录。多标签与分屏适合同时查看多个终端。
- 可单独建立 FTP、Telnet 和串口会话，或在本地终端运行 PowerShell。

## 数据与更新

应用在安装目录下使用独立的 `KimiTerminalData` 文件夹。更换版本前请备份原配置。旧版加密凭据与备份格式可能不兼容，请保留原安装目录并准备重新录入凭据。请勿将数据目录提交到仓库。

从 [Releases](https://github.com/zhuiyueyuye/Kimi-Terminal/releases) 手动下载更新。

## Windows 源码构建

准备 Node.js 24、Rust stable（x86_64-pc-windows-msvc）、Visual Studio C++ 桌面开发工具、Windows SDK 和 WebView2。在项目根目录运行以下命令。

```powershell
npm ci
npm run typecheck
npm run test:renderer -w @kimiterminal/tauri
npm run release:win
```

安装程序位于 `apps/tauri/src-tauri/target/x86_64-pc-windows-msvc/release/bundle/nsis/`。

[MIT 许可证](LICENSE) · [第三方软件与字体声明](THIRD_PARTY_NOTICES.md)

## 发布更新

每次功能更新提升根目录 package.json 版本号，运行 `npm run sync:version`，在 `docs/releases/v版本号.md` 编写说明后一起合入 main。Windows 工作流为新版本创建标签，构建成功后发布安装程序、SHA-256 校验文件和更新说明。手动构建开发分支只生成测试包。
