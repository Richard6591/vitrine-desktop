<p align="center">
  <img src="../assets/hero-zh-CN.png" alt="Vitrine：项目文件夹、一份 PDF 和设计稿，收在 Liquid Glass 栅栏里。" width="1280">
</p>

<h1 align="center">Vitrine</h1>

<p align="center">
  免费的 Windows 11 / 10 桌面栅栏工具，Stardock Fences 的替代品：桌面上放一块块玻璃面板，
  用标签页分开不同项目，让规则把新文件自动归类，还有一个 AI 助手能驱动的命令行。
  本项目 fork 自 <a href="https://github.com/DayuanJiang/PecoFence">PecoFence</a>（Apache-2.0），
  由 <a href="https://github.com/Richard6591">@Richard6591</a> 维护。
</p>

<p align="center">
  <a href="#获取-vitrine"><strong>获取 Vitrine →</strong></a>
  &nbsp;·&nbsp; <a href="#上手看看">上手看看</a>
  &nbsp;·&nbsp; <a href="#让-ai-帮你配好桌面">AI + 命令行</a>
  &nbsp;·&nbsp; <a href="../README.md">项目文档</a>
</p>

<p align="center">
  <a href="../../README.md">English</a>
  &nbsp;·&nbsp; <strong>简体中文</strong>
</p>

---

> **这是一个 fork，并且一直会是。** 栅栏、标签页、规则、主题和插件都是 PecoFence 的成果；
> 这一份代码加的是自己的「搜索来源」体系：速览搜索框给出的系统设置页、内置命令和控制面板项，
> 都是设置窗口里能加、能改、能关掉再恢复的表。
>
> 它**不带**的东西：上游的 Microsoft Store 版、winget 包、官网、插件商店、使用统计服务和反馈表单——
> 这些相关的代码也已经从这份代码里删掉，不是只关掉开关。
> 检查更新只读这个仓库的 release。插件列表仍然来自上游的索引——那个服务不在了，
> 只有自己手动安装的插件能用。[docs/FORK.md](../FORK.md) 逐条列了这些，也写了怎么从上游把补丁搬过来。

## 让 AI 帮你配好桌面

**自带命令行。随时交给 AI。**

把桌面该怎么用讲给 AI 听就行。内置的 `pecofence-cli` 让 Claude Code、Codex 和 Cursor 读到当前设置，并直接在 Vitrine 里改。

- **用自己的话配。** 改主题、透明度、图标大小和全局设置，或者一次调完所有栅栏。
- **整理一次，之后不用管。** 建项目栅栏、排图标，再加规则把新文件自动归类。
- **存下顺手的配置。** 栅栏布局用快照，设置、规则和布局用配置导出/导入。

**让你的 AI 助手试一次**

打开 Vitrine，把这句话粘给 AI 编程助手：

> Use pecofence-cli to configure my desktop. First read pecofence-cli skill and pecofence-cli describe, then inspect my current settings and fences. Back up my configuration before changes. Switch to dark mode and make all fences more transparent.

命令行两个版本都自带，但不会加进 PATH，所以用便携版时要把 `pecofence-cli.exe` 的完整路径告诉助手。

<details>
<summary><strong>一段和编程助手的对话示例</strong></summary>

> 把桌面上的 PDF 都收进 Docs 栅栏，以后新的 PDF 也放进去，切到深色，栅栏再透一点。

```powershell
pecofence-cli config export "$env:USERPROFILE\pecofence-before-ai.json"
pecofence-cli snapshot save before-cleanup
pecofence-cli fence create --title Docs
pecofence-cli rule add --name PDFs --ext pdf --to Docs --index 0
pecofence-cli rule apply
pecofence-cli settings set theme dark
pecofence-cli fence set --all opacity clear
```

</details>

为助手和脚本而做：`describe` 给出命令目录和 JSON Schema，`skill` 打印给助手看的指南。JSON 结果说明改了什么，结构化的错误信息帮助手决定下一步。

[看命令行上手指南 →](../CLI.md#start-with-your-ai-agent)

## 每样东西都有归处

每个栅栏都是一个真实文件夹：文件留在原处，栅栏只是它的一扇窗。把该放在一起的放一起，起个名字，剩下的交给规则。

## 上手看看

### 边打边找。

按 **Ctrl + Alt + Space** 就能打字。栅栏里匹配的文件和文件夹马上列出来，按 **Enter** 打开。
中文名字也能用拼音找到。Everything 是免费的第三方搜索工具：在设置里打开它，
整台电脑的文件也会一起搜。下面这段动图用的是「连按两下 Ctrl」，这个快捷键可以在设置里选。

![连按两下 Ctrl，速览和搜索框一起打开；输入 meet，先列出栅栏里的 Meeting notes.docx，再列出 Everything 在整台电脑上找到的两个文件；按 ↓ 选中一个，按 Enter 打开。](../assets/search.gif)

### 「打开」和「保存」对话框跟对文件夹。

在「打开」或「保存」对话框里，切到资源管理器再切回来，对话框会跳到资源管理器里打开的那个文件夹。
**Ctrl+G** 也能跳过去，点一下文件夹栅栏则跳到那个栅栏的文件夹。这个功能默认关闭，
第一次能帮上忙时 Vitrine 会问一次。即使关着，在速览结果上按 **Enter** 也和对话框配合：
「打开」对话框会打开文件，「保存」对话框会跳到文件所在文件夹。

![「打开」对话框停在 Documents；点一下资源管理器再点回来，对话框跳到资源管理器里的 Contracts 文件夹；再点 Designs 文件夹栅栏，对话框跳到 Designs。](../assets/dialog-jump.gif)

### 一个栅栏，多个工作区。

把相关的栅栏并成标签页。Project 和 Ideas 之间一点就切，需要更大地方时把标签拖出来。

![把两个栅栏合成标签页，在 Project 和 Ideas 之间切换，再把标签拖出来，拆回独立栅栏。](../assets/tabs.gif)

### 桌面，一个快捷键的距离。

按 **Ctrl + Alt + Space**，栅栏就浮在当前应用上方。拿走要的东西，按 **Esc** 回去。

![用快捷键速览栅栏，栅栏显示在应用上方；点一下栅栏外面或打开文件，就回到应用。](../assets/peek.gif)

### 会自己填满的栅栏。

智能栅栏显示一条保存的搜索现在的结果。选个模板，比如 **最近 7 天下载的文件**，点 **Create**：
符合条件的新文件自己出现，文件本身留在原处。

![在栅栏菜单里选 New smart fence…，打开一个小窗口；点模板 Downloads of the last 7 days，条件就填好了；点 Create，桌面上多出一个栅栏，里面有六个文件；新下载的文件自己出现在里面。](../assets/smart.gif)

### 便签、待办等等，来自插件。

打开**设置 → 小工具**装需要的：便签、时钟、天气、待办、倒数日、电脑状态、剪贴板历史等等。
插件只能做它列出的事，每个版本都会自动检查。老版本的便签和时钟会自己变成插件，
你自己的脚本照样能显示它打印的内容。

![设置 → 小工具里列出插件商店的插件和每个插件会做的事；桌面上，「待办」插件的栅栏里有两件事，其中一件已打勾。](../assets/plugins.png)

其余都在[使用手册](../manual/README.zh-CN.md)里：每个虚拟桌面一套栅栏、散放的图标、按 Ctrl+Z 撤销。

<sub>动图会自动循环播放；它们来自上游项目的手册。</sub>

## 加起来才顺手的细节

| 功能 | 你能得到什么 |
| :--- | :--- |
| **AI + 命令行** | `pecofence-cli`：用自己的话说，就能改主题、透明度、图标大小和全局设置，或者一次调完所有栅栏。 |
| **少整理** | 按文件类型、扩展名、名字、通配符、快捷方式目标、时间和大小写规则。新文件自己找到该去的栅栏。 |
| **智能栅栏** | 显示一条搜索现在的结果，比如最近 7 天下的文件、所有超过 1 GB 的文件。在文件夹栅栏或智能栅栏里按 Ctrl+F 可以边打边筛。 |
| **每个虚拟桌面一套** | 每个 Windows 虚拟桌面都能有自己的栅栏。切换桌面，那一套栅栏就淡入。 |
| **和桌面配得上的玻璃** | Fluent 和 Liquid Glass 两种主题、深色/浅色、按栅栏设颜色、透明度和图标着色。 |
| **熟悉的文件操作** | 资源管理器的右键菜单、拖放、复制粘贴、多选、缩略图，以及图标/列表/详细信息视图。 |
| **文件夹就在手边** | 桌面上放一个活的文件夹：能进子文件夹，改动当场出现，鼠标的「后退」「前进」键可以在层级里走。 |
| **要地方时能收起来** | 把栅栏卷到标题，鼠标移上去展开；满意的布局可以锁定；双击桌面藏起栅栏，再双击拿回来。 |
| **留一条后路** | 布局快照、每日备份、配置导出/导入，以及在显示器之间搬栅栏。 |
| **找得到设置** | 在设置顶部的框里打字（Ctrl+F），按文字、按拼音，或者按常见别名（开机启动、热键、深色）都能找到。 |
| **占得少** | 原生 Rust 程序，闲置时大约占 2 到 5 MB 内存。基于 WebView2 的设置面板按需加载。 |

自动分类规则不搬动文件，文件还在原处。你自己发起的移动操作和资源管理器里一样。

[看完整功能清单 →](../FEATURES.md)

## 获取 Vitrine

**[下载最新版本 →](https://github.com/Richard6591/vitrine-desktop/releases/latest)**

两个文件，都是 x64：`vitrine-v<version>-x64-portable.zip`（解压到任意位置，运行
`pecofence.exe`）和 `vitrine-v<version>-x64-setup.exe`（安装程序）。旁边各有一个 `.sha256`：
`Get-FileHash .\vitrine-... -Algorithm SHA256` 打印出来的应该和它一模一样。想自己编译，
`cargo build --release` 加 `scripts/make-windows.ps1` 出来的就是这两个文件。

<details>
<summary><strong>系统要求、文件位置和几条有用的说明</strong></summary>

- Windows 10 1809 或更新，或 Windows 11 22H2 或更新。设置窗口需要 Microsoft Edge WebView2 运行时；Windows 11 自带，Windows 10 上如果设置打不开就到微软官网装。
- 第一次启动会在你选的语言下建四个栅栏：程序、文件夹、文件和文档、桌面。退出时会恢复 Windows 桌面图标。
- 程序文件是 `pecofence.exe`、`pecofence-cli.exe` 和 `pecofence-watchdog.exe`；这个名字、窗口类和管道名都沿用上游，所以能和已有的 PecoFence 并存。
- 配置在 `%APPDATA%\PecoFence\config.json`。加 `--portable` 启动，则配置文件放在程序旁边的 `config` 文件夹里。
- 构建产物没有签名。第一次启动时如果出现 SmartScreen，选**更多信息 → 仍要运行**。

[便携版说明](../PORTABLE.md) · [多语言说明](../LOCALIZATION.md) · [Windows 安装版说明](../INSTALLER.md)

</details>

## 自己构建，改成你要的样子

Vitrine 用 Apache 2.0 许可，欢迎贡献，从一句更准的翻译到一个更顺手的桌面交互都算。
这里的提交历史从 fork 开始：上游的提交不在这份仓库里，怎么把它的补丁搬过来写在 [docs/FORK.md](../FORK.md)。

[参与贡献](../../CONTRIBUTING.md) · [完善翻译](../LOCALIZATION.md) · [开发文档](../DEVELOPMENT.md)

## 签名与隐私

上游的构建通过 [SignPath.io](https://about.signpath.io/) 和 [SignPath Foundation](https://signpath.org/)
签名；这个 fork 没有这样的安排，构建在维护者本机打出来、不带签名就发布，所以第一次启动时 SmartScreen 可能会问一句，
每个文件旁边的 `.sha256` 是“下完整了没有”的凭据。

**隐私：** Vitrine 不收集、也不发送任何东西。它会到 GitHub 检查更新，只看这个仓库的 release，
请求本身除了版本号什么都不带。没有遥测、没有崩溃上传，安装程序里也没有任何能打开它们的选项：
这个 fork 把上游的整套后端连同使用上报一并删掉了。设置窗口基于 Microsoft Edge WebView2，
适用 [Microsoft 隐私声明](https://privacy.microsoft.com/privacystatement)。

---

**为一张愿意回来的桌面而做。**  
[Apache 2.0 许可证](../../LICENSE) · [第三方许可说明](../../third_party/README.md)

感谢 [LINUX DO](https://linux.do) 社区。