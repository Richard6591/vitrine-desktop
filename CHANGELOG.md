# Changelog

What changed in each release, newest first. English first, 简体中文 below.

## 0.6.0 — 2026-12-15

The first release of Vitrine, the fork of PecoFence (Apache-2.0). The fences, tabs, rules,
themes, plugins, the CLI and the installer are upstream's work; what changes is the name, the
search box, the settings window, and what the program does with your data.

- **The name.** Everything a person sees says Vitrine: the interface, the tray menu, the
  settings window, the installer, the documentation and all 11 language packs. The file names
  (`pecofence.exe`, `pecofence-cli.exe`), the window classes, the pipe names, the crate names
  and a `plugin.json`'s `minPecoFence` keep the old spelling, so a Vitrine installed beside an
  existing copy keeps its fences, tables and plugins.
- **Peek search uses source tables you own** (the main change of this fork). Settings › Peek
  and search names the three kinds of source — system settings (a static table), built-in
  commands and Control Panel items — each with a switch; 管理静态表 and 管理内置命令 show every
  row with its own switch, edit and delete, plus add, restore and undo. A row you add searches
  in the group you name: a `ms-settings:` page, a web address with `{query}`, a program with its
  arguments, or this program's own settings window. Nothing is imported or exported, and the
  network is never asked for a translation or a description.
- **`cmd` runs a command prompt.** Typing `cmd` in Peek and pressing Enter opens a console at
  the desktop, and so does any command you add yourself — it is run through `cmd.exe /k`, so the
  window stays open and shows what the command printed.
- **`ip` copies your address.** Typing `ip` puts the IPv4 address of the default route on the
  clipboard.
- **The settings window opens without freezing the app.** The WebView2 controller is created
  off the critical path, so the window appears and the fences keep working while the page
  builds; until it is ready the window shows 正在构建页面… instead of an animation, which cost
  more than it explained.
- **Alt + Space is a shortcut choice.** Settings › Peek and search lists `Ctrl + Alt + Space`,
  `Win + Alt + Space`, `Ctrl + Shift + Space` and `Alt + Space`; 「双击 Ctrl」 stays available
  when it is already on. Picking `Alt + Space` takes that combination from the window menu.
- **No telemetry.** There is no usage statistic, no crash upload, no installer option that
  turns one on, and no code path left that could send either: the reporting chain is gone, not
  switched off. Updates are checked against this repository's releases only; a missing release
  reads as 「暂无新版本」, and the card's summary line is fixed text rather than a description
  this program would have to fetch.
- **Documentation.** README and manual in English and 简体中文.
- **Downloads.** A portable ZIP (unzip and run) and an Inno Setup installer, both unsigned, so
  SmartScreen may ask once. The Microsoft Store edition, the winget package, the plugin store
  and the feedback form are not part of this fork.

---

## 0.6.0 — 2026-12-15

Vitrine 的第一个版本：fork 自 PecoFence（Apache-2.0）。栅栏、标签页、规则、主题、插件、命令行和
安装程序都是上游的成果；改掉的是名字、搜索框、设置窗口，以及程序怎么对待你的数据。

- **名字。** 界面上能看到的都叫 Vitrine：窗口、托盘菜单、设置页、安装程序、文档和 11 种语言包。
  文件名（`pecofence.exe`、`pecofence-cli.exe`）、窗口类、管道名、crate 名和 `plugin.json` 里的
  `minPecoFence` 沿用旧拼写，所以和已有副本并存时，栅栏、表和插件都还在。
- **速览搜索改用你自己维护的源表**（这个 fork 的主要改动）。设置 → 速览与搜索 列出三类来源——系统设置
  （静态表）、内置命令、控制面板——各带一个开关；「管理静态表」「管理内置命令」把每一行连同开关、编辑、
  删除都摆出来，上方是新增、还原和撤回。自己加的一行在指定的分组里参与搜索：`ms-settings:` 页面、
  带 `{query}` 的网址、带参数的程序，或者本程序的设置窗口。不导入导出，也不会联网去取翻译或说明。
- **`cmd` 打开命令提示符。** 在速览里输入 `cmd` 回车，桌面出现一个控制台；你自己加的命令同理，都走
  `cmd.exe /k`，所以窗口留着，能看到命令打印的内容。
- **`ip` 复制本机地址。** 输入 `ip`，默认路由那块网卡的 IPv4 地址进剪贴板。
- **设置窗口打开时不再卡住整个程序。** WebView2 控制器在主路径之外创建，窗口先出来、栅栏照常用，
  页面构建期间窗口上是一行「正在构建页面…」，不是动画——动画比它解释的事更费性能。
- **Alt + 空格 成为可选快捷键。** 设置 → 速览与搜索 的列表是 `Ctrl + Alt + 空格`、`Win + Alt + 空格`、
  `Ctrl + Shift + 空格`、`Alt + 空格`；已经开着「双击 Ctrl」的，那一项也还在。选 `Alt + 空格` 就从
  窗口菜单手里接管这个组合键。
- **没有使用统计。** 没有统计、没有崩溃上传、安装程序里没有开关能打开它们，也没有留下任何还能发出去的
  代码路径——上报链路是删掉的，不是关掉的。检查更新只读本仓库的 release；找不到就显示「暂无新版本」，
  更新卡片的摘要行是固定文案，不需要联网取一句话说明。
- **文档。** README 和使用手册各有中英两份。
- **下载。** 便携版压缩包（解压即用）和一个 Inno Setup 安装包，都没有签名，SmartScreen 可能问一次。
  Microsoft Store 版、winget 包、插件商店和反馈表单不在这个 fork 里。
