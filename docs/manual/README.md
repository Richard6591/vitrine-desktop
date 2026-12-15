# Vitrine manual

Everything you need in the first half hour after installing. The complete feature list, with the
details and edge cases of every rule, is in [FEATURES.md](../FEATURES.md); the command line is in
[CLI.md](../CLI.md).

- [1. The first start](#first-run)
- [2. Everyday fences](#everyday)
- [3. Tabs: several workspaces in one fence](#tabs)
- [4. Peek and search, one keystroke away](#peek)
- [5. Open and Save dialogs that follow you](#dialog-jump)
- [6. New files that sort themselves (rules)](#rules)
- [7. Smart fences: saved searches that keep up](#smart)
- [8. A set of fences for each virtual desktop](#vdesk)
- [9. Appearance](#appearance)
- [10. Tools and plugins](#tools)
- [11. Writing your own script fence](#write-scripts)
- [12. Backups, undo and snapshots](#backup)
- [13. Keyboard](#keys)
- [14. Letting an AI arrange your desktop](#ai)

<a id="first-run"></a>
## 1. The first start

Unzip the whole folder of the portable edition and double-click the Vitrine program inside; the
installer edition opens from the Start menu. Both editions do the same thing — only where the
configuration lives differs.

The first start makes four fences:

- **Programs**: shortcuts on your desktop
- **Folders**: folders on your desktop
- **Files and documents**: files on your desktop
- **Desktop**: everything else, and where new files land first

They look at what is on your desktop; nothing is moved out of place. Quit Vitrine and Windows'
own desktop icons come back. While it runs, double-clicking an empty spot on the desktop hides the
fences and a second double-click brings them back.

The tray icon is the main entrance: a new fence, hiding all fences, sorting now and quitting are in
its menu. If the window is lost, starting the program again opens Settings.

<a id="everyday"></a>
## 2. Everyday fences

**Drop things in.** Drag from File Explorer or another fence and the file moves there, just as it
would into a folder. The right-click menu, copy and paste, F2 to rename and Delete all work the way
they do in File Explorer.

**Roll up.** The arrow left of the title rolls a fence into its title bar; the mouse brings it back.
A fence pushed against a screen edge rolls up by itself.

**Lock.** Once a layout is right, "Lock position and size" in the fence's menu keeps it that way.

**Arrange like the desktop.** Fence menu → Align → Like the desktop, and icons stay exactly where
you put them instead of snapping to a grid.

![Icons left loose stay where they were put.](../assets/free-place.gif)

**Make and delete.** Tray menu → New fence, or a fence's menu → Add to desktop. Closing a fence
only stops showing it; every file in it stays where it is.

<a id="tabs"></a>
## 3. Tabs: several workspaces in one fence

Drag one fence onto another fence's title bar and the two become tabs. Drag a tab out and it is a
fence again. Ctrl+Tab moves between tabs.

The usual habit: one fence per project, and when you switch projects drag the other fence onto a
neighbour so the desk stays clear.

<a id="peek"></a>
## 4. Peek and search, one keystroke away

Press **Ctrl + Alt + Space**: your fences come above the current program, with a search box.

- Type and the matching files and folders in your fences appear at once; **Enter** opens one,
  **Esc** goes back.
- Chinese names can be found by pinyin, whole syllables or initials.
- The last row of the results is "Put this search on the desktop", which makes a smart fence of it.

Settings → Peek and search changes the shortcut: Alt + Space is one of the choices.

Inside a fence, **Ctrl+F** filters just that fence as you type; Esc clears it.

What the search box can find comes from the tables under Search sources: the Windows Settings
pages, built-in commands and Control Panel items are all listed, and you can add, change or switch
off any of them.

<a id="dialog-jump"></a>
## 5. Open and Save dialogs that follow you

In an Open or Save dialog, switch to File Explorer and back and the dialog jumps to the folder open
there. **Ctrl+G** does the same jump, and a click on a folder fence sends the dialog to that
fence's folder.

The feature is off by default; the first time it would genuinely help, Vitrine offers it once.

![An Open dialog follows File Explorer to the Contracts folder.](../assets/dialog-jump.gif)

<a id="rules"></a>
## 6. New files that sort themselves (rules)

Rules decide which fence a new desktop file goes into. Settings → **Rules**:

- A rule can have several conditions, all of which must match: file type, extension, name
  contains / begins with / ends with, wildcard, shortcut target, created within, weekday, size.
- Rules are tried in order; the first match wins, and anything unmatched goes to the **Desktop**
  fence.
- The quickest start is "Create a fence and its rule in one click" on the same page: pictures,
  music, videos, games, archives, installers, to clean up.
- A file you dragged by hand is never moved by a rule again.

Rules only look at files that appear from now on. To sort what is already on the desktop, use
**Sort now** (also in the tray menu). It ends with a card saying how many items moved, with an
Undo.

<a id="smart"></a>
## 7. Smart fences: saved searches that keep up

New smart fence… (tray menu, or a fence's menu → Add to desktop) opens a small window with a row
of templates:

- Downloads of the last 7 days
- Screenshots of the last week
- Files over 1 GB
- Every .psd file
- Recently opened files

Picking a template only fills in the conditions; **Create** makes the fence. Below them you can
write the conditions yourself: location, time, type, extension, name, size and more.

Files in a smart fence stay where they are — nothing is copied or moved — and the fence keeps
itself up to date as the folder changes. A smart fence that searches the whole computer needs
[Everything](https://www.voidtools.com/) running; without it the fence says so and offers a
"Start Everything" button.

![New smart fence, a template, Create, and a new download appears in it.](../assets/smart.gif)

<a id="vdesk"></a>
## 8. A set of fences for each virtual desktop

Give each Windows virtual desktop its own set of fences: switch desktops and that set fades in
while the others stay away. A cleaner split between work and private than another wallpaper.

![One set of fences per virtual desktop, fading in as you switch.](../assets/vdesk.gif)

<a id="appearance"></a>
## 9. Appearance

- Two materials: **Fluent** (what Windows 11 looks like) and **Liquid Glass** (clearer and
  brighter). Light and dark follow the system, and can be set per fence.
- Each fence can have its own tint, opacity, icon size and spacing — pick it in Settings → Fences
  and only that fence changes.
- Views: icons, list and details, switched the way File Explorer does it.
- Text size for notes and script fences is in the fence's options → Appearance, in four steps.

![Merging tabs, switching, and dragging a tab back out.](../assets/tabs.gif)

<a id="tools"></a>
## 10. Tools and plugins

Settings → **Tools**. The switch at the top governs every tool fence: notes, clock, weather and
your own scripts. Switched off, they neither show nor run, and everything they hold is kept.

Below it is the **plugin** list. Each plugin has a card with its author, its version and what it
does (network, clipboard, running in the background…). "Install and add" puts a fence of it on the
desktop.

A plugin can only do what its list says, and Vitrine checks that list on every call. Plugins whose
list includes starting a program also need "Let plugins use low-level Windows features" at the
bottom of the page, which is off by default.

To get rid of one, open its details and choose "Uninstall"; its fence and everything it saved go
with it.

<a id="write-scripts"></a>
## 11. Writing your own script fence

Settings → Tools → **Your own script** → "Choose a script…", and pick a `.ps1`, `.py`, `.cmd`,
`.bat`, `.js` or `.exe`. The tray menu → New tool → Your own script… does the same.

The script runs in the background on an interval (30 minutes by default; 1, 5, 15 or 30 minutes,
or 1 or 3 hours), with no window, and **no run may last longer than 10 seconds**. What it prints
shows in the fence — up to 40 lines of up to 300 characters, scrolling when they do not fit, with
the script's name and the time of the last run at the bottom.

The simplest script:

```powershell
"Free space | icon=💾"
Get-PSDrive C | ForEach-Object { "C: {0:N1} GB free | color=blue" -f ($_.Free / 1GB) }
```

**Clickable lines.** A line written as `text | key=value` becomes a button (only what follows the
`|` is a key).

| Key | What it does |
| :--- | :--- |
| `href=https://…` | Opens the address in the browser |
| `open=<path>` | Opens a file or folder; a relative path counts from the script's folder |
| `copy=<text>` | Copies the text to the clipboard |
| `action=<value>` | Runs the script again with that value, for switches and paging |
| `refresh=true` | Runs the script again after the click |
| `color=red\|green\|blue\|…` or `#rrggbb` | The colour of the line |
| `icon=…` | One character or emoji before the text |
| `tooltip=…` | The hint under the mouse |

A few more: a line of `---` draws a separator; `[ ]` or `[x]` at the start of a line draws a
clickable to-do; a line starting with `::` is a row of buttons; a line of `image=<path>` shows a
picture.

`run=`, which starts a program, only works when the script allows it in a marker at the top of its
own comments. That marker, scripts that run continuously and the picture buttons are all described
in [the script fence section of FEATURES.md](../FEATURES.md).

A script also gets a few environment variables, among them its own data folder and whether the
theme is light or dark; [FEATURES.md](../FEATURES.md) names them.

<a id="backup"></a>
## 12. Backups, undo and snapshots

**Undo.** **Ctrl+Z** on a fence takes back the last step — a move, a rename, a delete to the
Recycle Bin, a rule's sorting. Pressing it again steps further back.

![Ctrl+Z takes back the last step.](../assets/undo.gif)

**Snapshots.** Settings → Layout and backups → Save snapshot stores where every fence is, how big
it is, how it looks and which icons it holds, up to 20 of them. Save one whenever the desk looks
right; experiments afterwards cost nothing.

**Daily backups.** A copy of the configuration is made every day and kept for 7 days, restorable
in one click.

**Export and import.** On the same page, "Export…" writes a JSON file and "Import…" brings it to
another computer, fences, rules and settings included.

<a id="keys"></a>
## 13. Keyboard

| Key | What it does |
| :--- | :--- |
| `Ctrl + Alt + Space` | Peek (Alt + Space is one of the choices) |
| `Esc` | Leaves Peek, clears a search, closes a menu |
| `Ctrl + F` | Filters the current fence; in Settings, finds a setting |
| `Ctrl + G` | Sends an Open or Save dialog to the folder File Explorer shows |
| `Ctrl + Tab` | Switches tabs |
| `Tab` / `Shift + Tab` | Moves the keyboard from fence to fence |
| `F2` | Renames |
| `Delete` / `Shift + Delete` | Deletes to the Recycle Bin / for good |
| `Ctrl + Z` | Takes back the last step |
| `F5` | Reloads icons and smart fences |
| `Ctrl + Shift + N` | New folder |
| `Alt + Enter` | Properties |
| `Space` | Preview, with QuickLook or Seer installed |
| `Double-click an empty desktop spot` | Hides or shows every fence |

<a id="ai"></a>
## 14. Letting an AI arrange your desktop

Settings has a card, "Let an AI assistant arrange your desktop". "Copy the prompt for an AI
assistant" gives you a paragraph to paste into Claude Code, Codex or another agent that can run
commands; it reads your current setup and changes themes, makes fences and adds rules as you ask.

Something like "put every PDF on my desktop into a Docs fence, and new ones too" is enough — the
agent looks the commands up, saves a snapshot first, then works.

Every command is in [CLI.md](../CLI.md). If the result is not what you wanted, Ctrl+Z or a
snapshot takes it back.
