# 内网 Beta 工作区

状态：已完成实现、回归检查与本地安装包交付。环境限制及未验证项见下文。

## 目标

- 版本 2.3.5-beta.1，保留 2.3.4 的 Alt+数字标签快捷键。
- 移除 AI 助手、模型设置、Agent 启动与 MCP 服务入口；普通 SSH 执行和凭据处理继续可用。
- 取消资源监控入口及自动采集，兼容旧连接数据但不因旧设置恢复采集。
- 将完整文件管理器移至终端左侧，支持拖动及键盘调整宽度，本地/远程面板上下排列。
- 关闭启动自动更新检查，包括升级安装读取旧偏好的情况；保留明确的手动检查。
- 运行项目质量门禁并生成本地 Windows x64 NSIS 安装包，不创建 GitHub Release。

## 实施

当前目录为源码解压目录，无 Git 元数据；直接修改当前目录，未创建分支、tag 或公开 Release。

- Renderer 移除 AI 面板、按钮、模型设置、Agent 设置和入口；bridge 与桌面 API 移除相关调用；移除仅 AI Markdown 使用的两个前端依赖。
- Rust 不再编译 AI、AI guardrails 和 MCP 服务模块，不注册其 IPC，不启动 MCP listener。保留普通 SSH 后台命令的有界输出与生命周期管理，抽取到 `services/background_commands.rs`。MCP/Agent CLI 参数返回退出码 2。
- 监控 UI 和配置开关移除；底层监控启用判断固定为 false，旧连接配置也不能启动采集。保留文件功能所需的系统/会话协议解析与普通 SSH Exec。
- 自动更新偏好在 Rust 归一化为 false，启动任务移除，切换更新通道也不触发检查。保留手动检查按钮。
- 完整复用 FileManager，SSH 分栏时放在左侧，本地/目录树与远程列表上下排列；FTP/纯文件视图维持原双列。保留原文件动作、Root、命令和隧道入口。
- 新侧栏 hook 管理拖动、键盘调整、宽度约束及按连接记忆；收起后不可聚焦，拖动在失焦或切换会话时清理。
- 新增 `tauri.intranet.windows.conf.json`，使用 NSIS 并内置 WebView2 离线安装器；关闭 updater artifacts。

## 文件职责与规模

无需新增超过 1000 行的业务文件。工作区渲染及宽度交互按职责分离：

| 文件                       |        改前行数 | 改后行数 | 职责                               |
| -------------------------- | --------------: | -------: | ---------------------------------- |
| session-workspace.tsx      |             772 |      353 | 工作区组合及文件动作传递           |
| use-file-sidebar.ts        |            新增 |      117 | 左侧栏尺寸、持久化、鼠标与键盘行为 |
| app-main-workspace.tsx     |             608 |      551 | 顶层工作区布局                     |
| tauri-api.ts               |             816 |      702 | 桌面桥接                           |
| lib/runtime.rs             |             728 |      686 | 运行时与命令注册                   |
| background_commands.rs     | 从 MCP 模块提取 |      585 | 普通 SSH 后台命令生命周期          |
| i18n.ts                    |            4704 |     4705 | 语言字典，适用规模豁免             |
| packages/core/src/index.ts |            3071 |     3047 | 领域类型聚合，适用规模豁免         |

CSS、测试与文档适用仓库的文件规模豁免。

## 验证

| 检查                                                                                                                | 结果                                                                                                                                             |
| ------------------------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------ |
| `npm run typecheck`                                                                                                 | 通过                                                                                                                                             |
| `npm run lint -- --ignore-pattern 'apps/tauri/build/**'`                                                            | 通过；忽略生成工具链目录                                                                                                                         |
| `npx prettier --check apps/tauri packages/core packages/shared packages/storage`                                    | 通过；末次文案和安装配置单独复查通过                                                                                                             |
| `npm run test:renderer -w @fileterm/tauri`                                                                          | 250 通过，1 失败；缺少 Git Bash 导致 PowerShell CSS 脚本一致性测试无法执行                                                                       |
| `npm run test:tauri`                                                                                                | 783 通过，1 忽略                                                                                                                                 |
| `cargo clippy --manifest-path apps/tauri/src-tauri/Cargo.toml --locked --all-targets --all-features -- -D warnings` | 通过                                                                                                                                             |
| CSS contract 脚本                                                                                                   | 无法运行：缺少 Git Bash，且源码解压目录无 Git 基线                                                                                               |
| 浏览器组件回归                                                                                                      | 通过：四种主题、宽窄窗口、宽度拖动/键盘/持久化、收起、文件打开、上传下载、拖放上传、上下文菜单、Root、目录树、命令视图、FTP 布局和无 AI 设置入口 |
| 发布二进制核验                                                                                                      | x64 PE；MCP/Agent CLI 返回 2；生产 JavaScript 无 AI/MCP 调用入口                                                                                 |
| WebView2 安装依赖                                                                                                   | 官方 x64 离线安装器下载完成；Microsoft Corporation 签名有效                                                                                      |

浏览器回归使用真实 React 文件管理组件与 mock bridge，终端使用桩。未连接真实 SSH/SFTP 服务器，未运行安装后原生 WebView2 界面，未验证 macOS/Linux 原生运行。

## 本地构建

在当前准备好的工具环境中运行：

```powershell
. ./apps/tauri/build/env.ps1
npm.cmd run release:win -w @fileterm/tauri -- --config src-tauri/tauri.intranet.windows.conf.json --no-sign --ci
```

本机 Tauri 的 WebView2 下载地址查询连接重置/长时间阻塞，已完成的 Rust 编译不受影响。最终封装复用该二进制，先通过 `tauri bundle` 生成标准 NSIS 脚本，再只设置 `INSTALLWEBVIEW2MODE=offlineInstaller` 与本地 `WEBVIEW2INSTALLERPATH`，使用同一 NSIS 编译器封装。没有改写安装、升级、卸载逻辑。操作保存在 `apps/tauri/build/package-intranet-offline.ps1`，日志为 `intranet-offline-nsis.log`。配置文件仍保留标准 `offlineInstaller` 方式。

内置运行库来自微软官方下载地址，下载内容 SHA-256 为 `E5B687C6AC28691E4D367F2F697E702F387CAC7D41C3EACB28A81AF1661AD81B`，签名有效且签发给 Microsoft Corporation。打包脚本在嵌入前再次核验哈希和签名。

日志位于 `apps/tauri/build/logs/intranet-*`，UI 回归截图位于 `apps/tauri/build/intranet-ui/`。这些目录是本机生成物，不属于应用运行代码。

安装包交付位置为 `release/FileTerm-2.3.5-beta.1-windows-x64-setup.exe`；保留旧 2.3.4 安装包。SHA-256 与最终文件信息写入同目录验证报告。安装包未签名。

最终安装包 325,305,159 字节，产品版本 `2.3.5-beta.1`，SHA-256 为 `b56495ba2219a5ceee5c7569e13675e1b9b2ce62580ccf4cc7113ff620467870`。NSIS 封装完成，包含已验证的微软离线运行库。

## 不内置 WebView2 的安装包

按用户后续要求，新增 `tauri.intranet.windows.no-webview2.conf.json`，使用 `webviewInstallMode.type=skip`。复用同一个已经验证的应用二进制，通过以下命令封装：

```powershell
# apps/tauri 目录
. ./build/env.ps1
node scripts/run-tauri.mjs bundle --target x86_64-pc-windows-msvc --config src-tauri/tauri.intranet.windows.no-webview2.conf.json --no-sign --ci
```

交付文件 `release/FileTerm-2.3.5-beta.1-windows-x64-no-webview2-setup.exe`，26,750,116 字节，SHA-256 为 `cb5a71c6c7377e22bfb2ff68c7d7fc96015c0d77e47e34a6cd249f7d859cf25c`。目标机器须提前安装 WebView2 Runtime；此安装包不会下载或安装运行库。完整版保留且哈希不变。

验证：NSIS 封装、版本、配置格式、生成脚本不含运行库安装模式/路径均通过；应用二进制封装前后 SHA-256 相同。本次仅新增打包配置，没有修改应用代码，未重跑原有应用测试。未运行安装包，仍未签名。日志为 `apps/tauri/build/logs/intranet-no-webview2-bundle.log`。
