# 内网 Beta：信息浮层与安装目录数据

目标版本：2.3.5-beta.2；交付不内置 WebView2 的 Windows x64 安装包。

- 修复左侧文件面板中 SFTP 信息展开后被裁剪的问题，覆盖最小宽度、四种主题、缩放与窗口边界。
- Windows 的缓存、临时工作文件、日志、连接配置和密钥库统一存放于安装目录下；首次运行自动迁移已有配置，保留原数据作为备份。
- WebView2 主窗口与独立窗口使用同一安装目录缓存位置。目录不可写时明确报错，不静默回退到 Windows 临时目录。
- 完成相关单元/组件回归、项目门禁和不内置运行库的安装包核验。

已完成。原目录没有 Git 元数据；保留之前已交付的安装包。

## 实现

- SFTP 原浮层为面板内绝对定位，固定最小宽度超过侧栏可用宽度。此前组件回归未填充 remoteCapabilities，漏测了展开状态。本次加入真实形状的能力数据，在修复前复现左边界越界断言失败。
- RemoteCapabilityPanel 改为 portal 浮层，按视口测量定位，限制宽高并复用 VerticalScrollbar；支持 Esc 和外部点击关闭。样式迁移到组件同目录，使用语义主题变量。
- 新增 `storage/installation.rs`，以 exe 所在目录解析 FileTermData/config、cache、cache/temp、cache/webview2 和 logs。运行前核验可写性，仅修改本进程及子进程的 TEMP/TMP/WebView2 环境；主窗口和独立窗口显式设置数据目录。
- 配置迁移复用既有事务和白名单，复制原 AppData 配置及设备绑定加密种子，已有目标配置不覆盖，原文件保留。迁移标记位于 config 外，避免清空 config 后再次导入。历史便携模式仍沿用安装目录内的 config。
- 日志写入和“打开日志目录”共用新路径，Windows 快捷方式图标缓存也进入 FileTermData/cache。
- 不清理或迁移旧 WebView2 缓存。安装器本身可能短暂使用系统临时目录；应用运行数据使用安装目录。没有改动系统全局环境变量。

## 验证

| 检查                                           | 结果                                                                                                                                                                                |
| ---------------------------------------------- | ----------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 根目录 typecheck、ESLint、Prettier             | 通过；ESLint 忽略本机生成的 build 工具链                                                                                                                                            |
| Renderer 测试                                  | 250 通过，1 环境失败：缺少 Git Bash，CSS PowerShell 脚本一致性测试无法运行                                                                                                          |
| Rust/contract 全量                             | 786 通过，1 忽略                                                                                                                                                                    |
| 迁移与安装路径补充测试                         | 3 通过：中文/空格路径、不可用目录不回退、迁移后密码解密及目标配置不覆盖                                                                                                             |
| Clippy all-targets/all-features，warnings deny | 通过                                                                                                                                                                                |
| CSS contract 脚本                              | 环境不可用：缺少 Git Bash，且源码解压目录没有 Git 基线；人工检查新增 CSS 无直接颜色值/旧兼容变量                                                                                    |
| 浏览器组件回归                                 | 通过：280px 侧栏、四种主题、400/800px 高窗口、浮层边界和实际命中区域、Esc/点击关闭，以及文件操作和布局回归                                                                          |
| Windows 原生启动                               | 当前 npm run dev，Vite 5188，debug/fileterm.exe 和 WebView2 参数均为 2.3.5-beta.2；实际生成 FileTermData 配置/日志/缓存，WebView2 user-data-dir 指向其中的 cache/webview2/EBWebView |
| 安装包                                         | NSIS 构建成功；x64 PE、产品版本、无 WebView2 安装路径、复制前后 SHA-256 一致；MCP/Agent CLI 拒绝执行                                                                                |

原生验证使用单独的空配置与迁移完成标记，未导入个人连接，验证后结束本次开发进程。开发 watcher 对缓存锁定文件有 EBUSY 提示，不影响启动与目录验证。未连接真实 SSH/SFTP 服务器；未运行安装程序；独立窗口缓存路径通过代码配置和编译验证，没有单独操作窗口实测。

没有修改前后超过 1000 行的非豁免业务文件。能力组件按定位/交互及详情组合保持在 200 行内；安装路径模块保持在 230 行内。移出的旧 session.css 为 CSS，适用文件规模豁免。

## 交付

`release/FileTerm-2.3.5-beta.2-windows-x64-no-webview2-setup.exe`，26,739,227 字节（25.5 MiB）。SHA-256：`805897c17be61506ec6e420767be15a68e1c69388961c63377bcf390fdfa787d`。未签名；需要目标机器已有 WebView2 Runtime。

构建：`npm run release:win -w @fileterm/tauri -- --config src-tauri/tauri.intranet.windows.no-webview2.conf.json --no-sign --ci`。

日志：`apps/tauri/build/logs/beta2-*`。原生路径证据：`beta2-native-paths.json`。四主题截图：`apps/tauri/build/intranet-ui/sftp-*.png`。
