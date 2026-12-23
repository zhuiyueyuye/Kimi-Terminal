# Kimi Terminal

- 目标平台为 Windows x64。桌面应用位于 apps/tauri，界面使用 React 和 TypeScript，原生功能由 Rust 和 Tauri 提供。
- 桌面接口变动需同步核对 packages/core、src/bridge 和 src-tauri/src/commands。
- 版本以根 package.json 为准。使用 npm run sync:version 同步版本。
- 运行 README 中的类型检查、渲染器测试和 Windows 构建，说明未验证的项目。不要提交运行时数据、签名密钥或本地凭据。
