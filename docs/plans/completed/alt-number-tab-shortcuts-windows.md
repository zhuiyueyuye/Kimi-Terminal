# Alt 数字标签切换与 Windows 2.3.4 安装包

用户要求通过 Alt+1、Alt+2、Alt+3 等组合切换标签，并交付 FileTerm-2.3.4-windows-x64-setup.exe。

## 快捷键归属

| 组合                                      | 平台           | 目标与优先级                                               |
| ----------------------------------------- | -------------- | ---------------------------------------------------------- |
| Alt+1…8 / Alt+9                           | Windows、Linux | 主工作区捕获阶段选择显示位置或最后一页，拦截后不发送到终端 |
| Cmd+1…8 / Cmd+9                           | macOS          | 使用已有标签选择行为                                       |
| Ctrl+Tab / Ctrl+Shift+Tab                 | 三平台         | 使用已有循环切换行为                                       |
| Alt+小键盘、Ctrl+Alt+数字、Alt+Shift+数字 | Windows、Linux | 交给系统字符输入、AltGr 或原输入目标                       |
| 已处理事件、输入法组字、模态弹窗          | 三平台         | 优先于标签切换                                             |

## 实现与验证

- 修改现有 useWorkspaceTabShortcuts，复用当前显示顺序和主机分组范围。
- 更新快捷键测试及终端回归清单。
- 根版本更新为 2.3.4，立即执行版本同步脚本。
- 运行项目质量门禁，记录环境限制与已有失败。
- 使用仓库 Windows NSIS 构建配置生成本地安装包，校验产物版本、架构及文件摘要。

当前目录为无 Git 元数据的源码目录。本次交付范围为本地源码修改和安装包。

## 验证记录

- 快捷键专项测试通过 9 项，覆盖当前组顺序、最后一页、终端事件拦截、弹窗、输入法及扩展修饰键。
- 全项目 typecheck 通过，ESLint 通过。ESLint 显式排除了本次下载工具所在的 apps/tauri/build 生成目录。
- Prettier 全项目门禁通过，前端生产构建通过，57 个随包字体及 Monaco Codicons 校验通过。
- Renderer 测试通过 248/249 项。css-contract-powershell 测试受当前环境缺少 Git Bash 影响，CSS 合同脚本同样无法运行。当前目录也没有 Git 元数据。
- Rust 全量测试通过 893 项，忽略 1 项；Clippy 全目标、全特性检查通过。
- Windows x64 发布构建及 NSIS 打包通过。主程序 PE machine 为 0x8664，主程序和安装器版本均为 2.3.4；MCP CLI 帮助及 stdio 冒烟检查通过。
- 未执行原生窗口快捷键交互验收，桌面行为仍需安装后实测。
- Rust 工具链、npm、NASM 和构建环境脚本位于 apps/tauri/build，Microsoft 安装器还在系统目录安装其管理组件与 Windows SDK。

## 交付

- 安装包位于 release/FileTerm-2.3.4-windows-x64-setup.exe，大小 27,639,246 字节。
- 本地构建采用仓库 tauri.ci.windows.conf.json，安装器未签名。
- SHA-256 为 FF7CB7A0FFADBCDBDA16A49BE1C3BF45253217202806332DC9B775CBE1593662，交付副本与原始 NSIS 构建产物一致。
- Microsoft C++ Build Tools 安装返回 3010，表示安装成功并提示重启；当前环境已完成编译、测试和发布版 CLI 启动检查。
