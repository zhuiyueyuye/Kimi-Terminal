<div align="center">
  <img src="native/assets/mascot.png" width="110" alt="本耄值班，橘猫一只">
  <h1>Kimi Terminal</h1>
  <p><strong>连上是 SSH，摸一下是哈气。</strong></p>
  <p>Windows x64 · Rust + Slint · SSH / SFTP · 多终端广播</p>
  <p>
    <a href="https://github.com/zhuiyueyuye/Kimi-Terminal/releases/download/v2.0.0/Kimi-Terminal-2.0.0-Windows-x64-Setup.exe"><strong>下载 Windows 安装包</strong></a> ·
    <a href="https://github.com/zhuiyueyuye/Kimi-Terminal/releases/tag/v2.0.0">2.0.0 发行说明</a> ·
    <a href="#从-1x-搬家">从 1.x 搬家</a> ·
    <a href="#源码与致谢">源码与致谢</a>
  </p>
</div>

Kimi Terminal 是一款给 Windows 用的开源终端，基于 [meatshell](https://github.com/yituorou/meatshell) 二次开发。平时可以拿它连服务器、看日志、传文件，顺手管几台机器。至于为什么安装软件还得先过一只橘猫的面试？纯属整活。

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/screenshots/home-dark.png">
    <img src="docs/screenshots/home-light.png" width="880" alt="快速连接侧栏和首页值班的橘猫，爪印从左下走到右上">
  </picture>
</p>

## 本耄的上班规矩

<table>
<tr>
<td align="center" width="24%"><img src="native/setup/media/dragon.jpg" width="148" alt="穿玩具龙服的橘猫"></td>
<td><strong>进门先签哈气协议。</strong><br>哈气龙管协议，橘猫管选窝。等你选好了安装目录，它才想起来问一句「什么身份就敢安装本耄？」。点「直面哈气」就开装，点「怕了怕了」还能看它笑话你。</td>
</tr>
<tr>
<td align="center"><img src="native/setup/media/5.gif" width="148" alt="安装和卸载前的哈气警告动画"></td>
<td><strong>上班可以摸鱼，也可以摸猫。</strong><br>点点首页的猫，再去「关于」里摸一下。关掉最后一个终端，看看它今天打算怎么下班。橘猫的脚印留在标签栏、侧栏和状态栏的空白里，标签多了就让路，复制命令时也不会带走一串爪子。</td>
</tr>
</table>

> 想看取消卸载的彩蛋？点「继续直面哈气」会保留程序和数据。**「早看你不顺眼了」会真的卸载，并清除本地会话、已保存的密码、配置、日志和自动备份。**

## 真干活时怎么用

### 开一排终端，只让其中几台听你说话

在「快速连接」里搜主机、用户名或备注，选中一组会话一起打开。首次连接后如果侧栏收起来了，手动展开一次，就可以接着连，直到你自己把它收起。双击标签改名，右键固定或配色。蓝点正在连接，绿点已连上，黄点已断开。

打开广播，点击参与数量，只勾选要操作的终端。比如勾选终端 1 和 2，再往终端 1 粘贴下面两行，两个终端都会收到，没勾选的终端 3 只管旁观。

```sh
hostname
df -h
```

**键入和粘贴文本共用同一份勾选名单。** 关闭广播或在未勾选的终端粘贴，只会发给当前终端。图片和文件不广播。

换行可能直接执行命令。打开「设置 → 界面 → 输入 → 确认多行粘贴」后，可先预览内容和接收终端数量，一次确认再发送。确认前若接收终端断线、重连或名单发生变化，本次粘贴会取消。**输入或粘贴密码前请先关闭广播。**

<p align="center">
  <a href="docs/screenshots/two-terminals.png"><img src="docs/screenshots/two-terminals.png" width="48%" alt="两个 CMD 标签，当前标签已退出广播"></a>
  <a href="docs/screenshots/broadcast-selection.png"><img src="docs/screenshots/broadcast-selection.png" width="48%" alt="广播输入面板，只勾选两个终端中的一个"></a>
</p>

### 把日志带下来，目录照旧

SFTP 可以停在左边、右边或底部。在终端里切换目录，开启「SFTP 跟随 cd 更新」后，文件面板也会跟过去。多选文件和文件夹，点一次「下载」，就按原来的目录结构逐项传输，连空文件夹也保留。远端不用装打包工具。

- **经常断网**　到「设置 → 界面 → SFTP」开启断点续传，保留未完成的文件，再下载到同一目录。失败任务可在[传输管理](docs/screenshots/transfers.png)里重试。
- **日志太密**　在「输出高亮」里给正则配色、写备注。比如用 `ERROR|FATAL` 匹配报错，备注写成「ERROR、FATAL」，以后改规则时一眼就认得。
- **换个环境**　除了 SSH，还能开 CMD、PowerShell、串口、Telnet 和远程桌面。「壁纸与主题」里可以切换明暗、导入壁纸或选择渲染器。

## 安装与校验

下载 [安装包](https://github.com/zhuiyueyuye/Kimi-Terminal/releases/download/v2.0.0/Kimi-Terminal-2.0.0-Windows-x64-Setup.exe) 和 [同名校验文件](https://github.com/zhuiyueyuye/Kimi-Terminal/releases/download/v2.0.0/Kimi-Terminal-2.0.0-Windows-x64-Setup.exe.sha256)。安装包未做代码签名。在下载目录打开 PowerShell，核对两个文件是否一致。

```powershell
$exe = "Kimi-Terminal-2.0.0-Windows-x64-Setup.exe"
$expected = ((Get-Content "$exe.sha256" -Raw) -split '\s+')[0]
if ((Get-FileHash $exe -Algorithm SHA256).Hash -ne $expected) { throw "校验失败，请重新下载" }
"校验通过"
```

选择当前账户可写的安装目录，安装完成后从桌面启动。主程序不依赖 WebView2，安装向导使用 Windows 的 .NET Framework。首次连接 SSH 时，请向管理员核对主机指纹。

**已在使用原生版？** 先退出，把整个 `config` 文件夹（含 `secret.key`）备份到安装目录外，再覆盖安装到原目录。不要先卸载。程序自带的 `sessions.json.bak` 也会随卸载清除。

## 从 1.x 搬家

1. 保留 1.x 安装目录，单独备份 `KimiTerminalData`。在旧版「导出连接」里选择原生 JSON 格式。
2. 将 2.0.0 装到另一个可写目录，打开「设置 → 导入连接」，选择导出的 JSON。
3. 先迁移普通 SSH、Telnet 和串口会话。含 FTP、代理、跳板或转发等不支持的配置会让整批导入中止，请分开导出。核对会话和密钥路径后再处理旧目录。

导出的 JSON 可能包含明文凭据，请妥善保管，不要上传仓库或贴进问题反馈。

## 源码与致谢

Kimi Terminal 的原生客户端二次开发自 [yituorou/meatshell](https://github.com/yituorou/meatshell/tree/214e01a3cd72cf34bc02f931a75bef9f1dec9df3)。感谢上游贡献者提供的终端和远程连接基础。本项目在此基础上调整了会话迁移、广播控制、SFTP 传输、配置恢复、终端渲染和 Windows 安装流程，也请来了一位脾气不小的橘猫监工。

- [原生客户端](native/) · [程序入口](native/src/main.rs) · [界面](native/ui/) · [安装与卸载向导](native/setup/)
- [项目许可证](LICENSE) · [meatshell 来源和许可](native/NOTICE.txt) · [第三方声明](native/THIRD_PARTY_NOTICES.md)
- [1.x 历史源码与说明](https://github.com/zhuiyueyuye/Kimi-Terminal/tree/v1.0.1) 使用 Tauri。构建本版请进入 `native/`。

<details>
<summary><strong>在 Windows 上构建 2.0.0</strong></summary>

准备 Rust stable（MSVC x64，至少 1.94）、Visual Studio C++ 桌面开发工具、Windows SDK、.NET Framework 4.8 开发包、MSBuild、PowerShell 7 和 Inno Setup 6。在仓库根目录执行以下命令。

```powershell
Set-Location native
cargo build --locked --release
.\setup\build.ps1 -Iscc "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe"
```

安装包输出到 `native/out/`。构建使用随源码提供的动画，无需重新编码。[Windows 构建流程](.github/workflows/native.yml) 包含向导、安装、启动、多终端、覆盖安装和卸载测试。每次功能更新同步原生版本号与 [发行说明](docs/releases/)，验证通过后发布版本标签、安装包和 SHA-256 文件。

</details>
