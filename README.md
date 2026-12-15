<p align="center">
  <img src="docs/assets/hero-en.png" alt="Vitrine: project folders, a PDF and original design studies in Liquid Glass fences." width="1280">
</p>

<h1 align="center">Vitrine</h1>

<p align="center">
  A free, open-source Stardock Fences alternative for Windows 11 and 10: glass panels on your desktop,
  tabs for projects, rules that sort new files, and a CLI your AI agent can drive.
  A fork of <a href="https://github.com/DayuanJiang/PecoFence">PecoFence</a> (Apache-2.0), maintained by
  <a href="https://github.com/Richard6591">@Richard6591</a>.
</p>

<p align="center">
  <a href="#get-vitrine"><strong>Get Vitrine →</strong></a>
  &nbsp;·&nbsp; <a href="#see-it-in-action">See it in action</a>
  &nbsp;·&nbsp; <a href="#your-desktop-configured-by-your-ai">AI + CLI</a>
  &nbsp;·&nbsp; <a href="docs/README.md">Documentation</a>
</p>

<p align="center">
  <strong>English</strong>
  &nbsp;·&nbsp; <a href="docs/readme/README.zh-CN.md">简体中文</a>
</p>

---

> **This is a fork, and it stays one.** The fences, tabs, rules, themes and plugins are PecoFence's
> work; what this tree adds is a search-source system of its own: the settings pages, built-in
> commands and Control Panel items the search box offers are tables you add to, rewrite, switch off
> or put back, in the settings window.
>
> What it does **not** ship: upstream's Microsoft Store edition, its winget package, its website,
> its plugin store, its usage service and its feedback form. Update checks read this repository's
> releases only. The plugin list still comes from upstream's index — with that service gone, only
> plugins you install by hand would work. [docs/FORK.md](docs/FORK.md) lists each of these, and how
> to carry a patch over from upstream.

## Your desktop. Configured by your AI

**Built-in CLI. Ready for your AI agent.**

Tell your AI agent how you want your desktop to work. The bundled `pecofence-cli` lets Claude Code, Codex and Cursor read your current setup and apply changes directly in Vitrine.

- **Configure it in your own words.** Change themes, transparency, icon sizes and global settings, or adjust every fence at once.
- **Organize once. Keep it organized.** Create project fences, arrange icons and add rules that sort new files automatically.
- **Save a setup you like.** Use snapshots for fence layouts and configuration export/import for settings, rules and layouts.

**Try it with your AI agent**

Open Vitrine, then paste this request into your AI coding agent:

> Use pecofence-cli to configure my desktop. First read pecofence-cli skill and pecofence-cli describe, then inspect my current settings and fences. Back up my configuration before changes. Switch to dark mode and make all fences more transparent.

The CLI ships with both editions; it is not added to PATH, so with the portable ZIP give your agent the path to `pecofence-cli.exe`.

<details>
<summary><strong>Example conversation with a coding agent</strong></summary>

> Put my desktop PDFs in a Docs fence, keep new PDFs there, switch to dark mode and make the fences more transparent.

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

Built for agents and scripts: `describe` exposes the command catalog and JSON Schemas; `skill` prints the agent guide. JSON results report what changed, and structured application errors help the agent choose its next step.

[Get started with the CLI →](docs/CLI.md#start-with-your-ai-agent)

## Give everything a place

Every fence is a real folder: files stay where they are, and the fence is a window onto them. Group
what belongs together, name it, and let a rule keep filling it.

## See it in action

### Find it as you type.

Press **Ctrl + Alt + Space** and type. Matching files and folders in your
fences show up at once, and **Enter** opens one. Chinese names can be found by pinyin too.
Everything is a free file search tool: turn on Everything search in Settings, and the whole
computer is searched as well. The clip uses Press Ctrl twice, which you can choose as the
shortcut in Settings.

![Pressing Ctrl twice opens Peek with its search box; typing "meet" lists Meeting notes.docx from a fence, then two files Everything found on the computer; the down arrow picks one and Enter opens it.](docs/assets/search.gif)

### The right folder in Open and Save dialogs.

In an Open or Save dialog, switch to File Explorer and back, and the dialog jumps to the folder
open there. **Ctrl+G** jumps there too, and a click on a folder fence goes to that fence's folder.
It is off by default, and Vitrine offers it the first time it can help. Even with it off,
**Enter** on a Peek search result works with the dialog: an Open dialog opens the file, a Save
dialog goes to its folder.

![An Open dialog in Documents jumps to the Contracts folder open in File Explorer after a click there and back, then to Designs after a click on that folder fence.](docs/assets/dialog-jump.gif)

### One fence. Multiple workspaces.

Keep related fences together as tabs. Switch from Project to Ideas in a click,
then drag a tab out when you want the extra room.

![Merging two fences into tabs, switching between Project and Ideas, then dragging a tab out into its own fence.](docs/assets/tabs.gif)

### Your desktop, one shortcut away.

Press **Ctrl + Alt + Space** to bring your fences above the current application.
Grab what you need, then press **Esc** to return.

![Peek brings your fences above an application; a click outside or opening a file returns to it.](docs/assets/peek.gif)

### A fence that fills itself.

A smart fence shows the live result of a saved search. Pick a template such as
**Downloads of the last 7 days** and click **Create**: new files that match show up by
themselves, and the files stay where they are.

![New smart fence… in a fence's menu opens a small window; the template Downloads of the last 7 days fills in the conditions; Create puts a fence with six files on the desktop, and a new download appears in it by itself.](docs/assets/smart.gif)

### Notes, to-dos and more from plugins.

Open **Settings → Tools** and install what you need: notes, a clock, the weather, a to-do list,
a countdown, PC status, clipboard history and more. A plugin can only do what it lists, and every
version is checked automatically. Notes and clocks from earlier versions become plugins by
themselves, and your own script can still show what it prints.

![Settings → Tools lists the plugins of the store and what each one does; on the desktop, the fence of the To-do plugin holds two tasks, one of them ticked.](docs/assets/plugins.png)

Everything else — a set of fences for each virtual desktop, icons that stay where you put them,
Ctrl+Z — is in the [manual](docs/manual/README.md).

<sub>GIFs loop automatically; the animations come from the upstream project's manual.</sub>

## Small details that add up

| Feature | What you get |
| :--- | :--- |
| **AI + CLI** | `pecofence-cli`: change themes, transparency, icon sizes and global settings, or adjust every fence at once, in your own words. |
| **Less sorting** | Rules for file types, extensions, names, wildcards, shortcut targets, time and size. New files find their fence automatically. |
| **Smart fences** | A fence that shows the live result of a search, such as the downloads of the last 7 days or every file over 1 GB. Press Ctrl+F in a folder fence or smart fence to filter it as you type. |
| **A set for each virtual desktop** | Each Windows virtual desktop can have its own fences. Switch desktops, and the fences of that desktop fade in. |
| **Glass that fits your desktop** | Fluent and Liquid Glass themes, light/dark modes, per-fence colors, opacity and icon tinting. |
| **Familiar file handling** | File Explorer context menus, drag and drop, copy/paste, multi-select, thumbnails and icon/list/details views. |
| **Keep folders close** | A live folder on your desktop: browse subfolders, see changes as they happen, and use the mouse's back and forward buttons to move through them. |
| **Space when you need it** | Roll a fence up to its title, hover to expand, lock a layout you like, double-click the desktop to hide your fences and again to bring them back. |
| **A way back** | Layout snapshots, daily backups, configuration import/export and swapping fences between displays. |
| **Find a setting** | Type in the box at the top of Settings (Ctrl+F) to find any setting by its words, by pinyin in a Chinese interface, or by a common other name such as startup, hotkey or dark mode. |
| **A small footprint** | A native Rust application that uses about 2 to 5 MB of memory at rest. The WebView2 settings panel loads on demand. |

Automatic sorting rules keep files in their original locations. File moves you
initiate work like they do in File Explorer.

[Explore the complete feature list →](docs/FEATURES.md)

## Get Vitrine

**[Download the latest release →](https://github.com/Richard6591/vitrine-desktop/releases/latest)**

Two files, both x64: `vitrine-v<version>-x64-portable.zip` (unzip anywhere and run
`pecofence.exe`) and `vitrine-v<version>-x64-setup.exe` (the installer). Each has a `.sha256`
beside it — `Get-FileHash .\vitrine-... -Algorithm SHA256` should print the same line. To build
it yourself, `cargo build --release` plus `scripts/make-windows.ps1` make the same two files.

<details>
<summary><strong>Requirements, files and a few useful notes</strong></summary>

- Windows 10 1809 or later, or Windows 11 22H2 or later. Settings needs the Microsoft Edge WebView2 Runtime. Windows 11 includes it; on Windows 10 install it from Microsoft if Settings does not open.
- The first launch creates four fences in your selected language: Programs, Folders, Files and documents, and Desktop. Windows desktop icons are restored when you exit.
- Program files are `pecofence.exe`, `pecofence-cli.exe` and `pecofence-watchdog.exe`; the name is inherited from upstream, as are the window classes and the pipe names, so an existing PecoFence can sit beside it.
- Configuration lives in `%APPDATA%\PecoFence\config.json`. Launch with `--portable` to keep it in a `config` folder beside the executable.
- Builds are unsigned. If Windows SmartScreen appears on first launch, choose **More info → Run anyway**.

[Portable edition guide](docs/PORTABLE.md) · [Language guide](docs/LOCALIZATION.md) · [Windows installer guide](docs/INSTALLER.md)

</details>

## Build it. Make it yours.

Vitrine is Apache 2.0 licensed, and contributions are welcome, from a sharper translation
to a better desktop interaction. The history here starts at the fork: upstream's commits are not
in this repository, and [docs/FORK.md](docs/FORK.md) describes bringing its patches over.

[Contribute](CONTRIBUTING.md) · [Improve a translation](docs/LOCALIZATION.md) · [Development guide](docs/DEVELOPMENT.md)

## Signing and privacy

Upstream's builds are signed through [SignPath.io](https://about.signpath.io/) and the [SignPath
Foundation](https://signpath.org/); this fork has no such arrangement, so its builds are made on
the maintainer's machine and published unsigned — SmartScreen may ask about the first launch, and
the `.sha256` beside each file is what says the download arrived whole.

**Privacy:** Vitrine collects nothing and sends nothing. It checks GitHub for updates, of this
repository's releases only, and the request itself carries nothing but the version. There is no
telemetry, no crash upload and no installer option that turns one on: this fork removed upstream's
whole backend, usage reporting included. The Settings window
runs on Microsoft Edge WebView2, which follows the
[Microsoft Privacy Statement](https://privacy.microsoft.com/privacystatement).

---

**Made for a desktop you enjoy coming back to.**  
[Apache License 2.0](LICENSE) · [Third-party notices](third_party/README.md)

Thanks to the [LINUX DO](https://linux.do) community.