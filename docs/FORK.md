# Vitrine: what this fork is, and what it changes

Vitrine is a fork of [PecoFence](https://github.com/DayuanJiang/PecoFence) by
[@Richard6591](https://github.com/Richard6591), under the Apache License 2.0 the upstream project
carries. `LICENSE` is upstream's, unchanged; `NOTICE` keeps upstream's attribution and adds this
fork's own line beneath it, as §4(d) of the license requires.

The fork is not a rewrite: the fences, tabs, roll-up, rules, themes, plugins, the CLI and the
installer are the upstream ones, and upstream's fixes keep landing here through the sync described
below. What the fork adds is one part of the program rebuilt.

## The search source system

Upstream's 速览 search box offers a fixed set of settings pages and commands, and the settings
window lets a person switch a row off. In this fork those rows are tables the settings window owns:

- 系统设置, 内置命令 and 控制面板 are three kinds of source, each with a switch of its own.
- 管理静态表 and 管理内置命令 each open a page: every row with its own switch, 编辑 and 删除, and
  新增 / 还原 / 撤回 above them. An entry added by hand has a name, aliases, a line of detail and
  a target — a `ms-settings:` page, a web address with `{query}`, a program with its arguments, or
  the settings window itself.
- An override replaces where a built-in row goes while keeping its name and aliases. A name either
  table already has is refused, across groups as well as against built-in rows.
- 撤回 goes one step back per group; 还原 puts a group's table back as it ships; a row of the
  program's own is switched off rather than deleted, so 还原 brings it back.
- Control Panel rows are told apart by their CLSID, so a page is not listed twice on a system that
  names it differently; a table row switched off hands its place to the Control Panel's own item.

All of it is stored in `config.json` under `search` (see `pecofence-cli describe --schema Settings`),
so a configuration can be copied or edited by hand.

The code: `crates/core/src/saved_search.rs` (the user's tables), `crates/core/src/system_search.rs`
and `crates/core/src/commands.rs` (the built-in tables, with their ids), and
`crates/app/src/app/search.rs` (`rank_settings`, which draws the box's rows).

## What still says `pecofence`

The product name in the interface, the installer, the docs and the language packs is Vitrine.
These keep the old spelling on purpose, because changing them would break an installation, a
plugin, or a script that is already out there:

| Name | Why |
|---|---|
| `%APPDATA%\PecoFence` (and `%LOCALAPPDATA%\PecoFence`) | An installation that exists keeps its fences, tables and themes: the folder is read as it always was |
| the named pipe `\\.\pipe\pecofence-…` | The CLI and the watchdog find the program by it |
| crate names `pecofence-*`, the binaries `pecofence.exe`, `pecofence-cli.exe`, `pecofence-watchdog.exe` | The build, the packaging scripts and `docs/CLI.md` are written around them |
| window classes `PecoFence.Fence`, `PecoFence.Settings` … | `scripts/wintest` finds windows by them |
| `pecofence-plugin://` and a plugin.json's `minPecoFence` | Plugins already published say both |
| the URLs under `pecofence.jiang.jp` | Upstream's plugin store and the configuration schema the config's `$schema` names; the update check no longer uses them |

A rename of any of those is a change of its own, with a migration; see "Not done yet" below.

`crates/core/src/brand.rs` is where the two names meet: `NAME` is the folder name above and stays
`PecoFence`, while the name the interface shows comes from the language packs and from `Vitrine`
where it is written into the source.

The installer carries a new identity (`packaging/inno/pecofence.iss`, `ProductId
Richard6591.Vitrine`), so installing Vitrine next to an existing PecoFence installs beside it rather
than upgrading it: the old one keeps running and keeps its fences until it is removed by hand. Its
uninstall entry is still named `PecoFence`, so the old autostart entry is cleaned up on the way out.

## Building

The requirements, the commands and the toolchain are upstream's: `docs/DEVELOPMENT.md` and
`rust-toolchain.toml`. In short, on Windows with the MSVC toolchain:

```
cargo build -p pecofence
cargo build -p pecofence-cli
cargo test --workspace
cargo clippy --workspace --all-targets -- -D warnings
python scripts/check-locales.py
```

CI (`.github/workflows/ci.yml`) runs those checks on Windows 11 and on the Windows 10 proxy job.
Packaging and the installer are in `.github/workflows/release.yml`, which runs when a tag is
pushed; the two packaging steps at the end of the CI jobs are commented out so a push does not
spend ten minutes building an installer nobody asked for.

## Keeping in step with upstream

The fork's history starts at upstream's `01361680`. Nothing of upstream's history is in this
repository, so a merge is a patch and not a commit:

```
git remote add upstream https://github.com/DayuanJiang/PecoFence.git   # once
git fetch upstream
git diff main...upstream/main > /tmp/upstream.patch                    # what changed there
git apply --stat /tmp/upstream.patch                                   # what would land here
git apply /tmp/upstream.patch                                          # or -3way to merge
```

A patch that touches the files this fork rewrote (`saved_search.rs`, `system_search.rs`,
`commands.rs`, `search.rs`, `ui/settings.html`) almost always conflicts, because upstream keeps
its tables in a different shape. Landing it by hand, with the upstream commit as the reference, is
the honest way: `git fetch upstream` keeps every upstream commit readable through
`git show upstream/main:<path>`.

## What this fork leaves out

These were upstream's and are gone from this tree, with the scripts that built them:

| Removed | Why |
|---|---|
| `site/` (the product website, its 11-language manual and `schema/config.json`) | Nothing here deploys a site; the executable does not read it. The manual is now written here, in `docs/manual/` |
| `extras/pecofence-promo/` (Remotion source of the product videos) | Its footage and captions are PecoFence's, and it is a private Node project |
| `packaging/msix/`, `scripts/make-msix.ps1`, `docs/STORE.md`, `docs/store/` | The MSIX manifest carries Partner Center's identity, which only upstream can sign and upload |
| `.github/workflows/{pages,website}.yml` | They published and indexed the site |
| `services/` (the Cloudflare feedback Worker, and the AWS usage-statistics stack with its Athena queries) | Both are upstream's accounts and secrets. The client still calls upstream's endpoints; see "Not done yet" |

The feedback form is gone as well: the 反馈 page in Settings → About, the tray's 发送反馈…, and the
notices that offered to send a report after a crash. `crates/app/src/app/diagnostics.rs` keeps what
the program still needs from that code: how this copy was installed (the usage report), how the
previous run ended (its usage report, and whether to leave Windows' part out of item menus), and the
marker that leaves it out.

What is left to package is the portable ZIP (`scripts/make-portable.ps1`, `make-windows.ps1`) and
the Inno installer (`packaging/inno/pecofence.iss`) — see "Building" below.

## Not done yet

- A name that reaches the configuration folder, the pipe, the plugin scheme or the crates: it needs
  a migration that reads `%APPDATA%\PecoFence` and moves it, and a release note saying so.
- `README.md` and `docs/readme/README.zh-CN.md` are written for this fork; the other nine language
  READMEs and their hero images are gone, since each one still sent readers to upstream's site and
  Store listing. The program's own interface still ships all eleven languages — only the READMEs were
  cut. `check-readme-translations.py` now checks the two against each other.
- Usage statistics are gone: the recorder (`crates/core/src/usage.rs`), the uploader
  (`crates/app/src/app/usage.rs`), the 设置 → 关于 switch and Setup's box were removed with
  upstream's service, so the program collects nothing and has nothing to upload. The update check
  is this fork's own: it asks `Richard6591/vitrine-desktop` on GitHub and nothing else.
- Speed: 速览 counts a result's uses under its label, so renaming a row starts its count again.
- 撤回 keeps one step per group; 还原 asks no second question.
- A `.url` shortcut on the desktop or in the Start menu is still not listed among the programs.
- A search that finds nothing offers no "add this" entry.