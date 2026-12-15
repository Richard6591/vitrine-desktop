//! What a run leaves for the next one: whether the previous run crashed or was cut off, what a
//! usage report says about that, and the one compatibility switch a crash can turn on (item
//! menus built without Windows' part).
//!
//! The program has no feedback form: this module reads the previous run's log and nothing else.

use super::*;

const HANG_END: &str = ": HANG: ending to restart";

/// Whether a shareable log records a crash: the panic hook's `PANIC` or crashlog's line.
fn log_records_crash(log: &str) -> bool {
    log.lines().any(|line| {
        line.contains(": PANIC location=")
            || line.contains(": CRASH (unhandled exception)")
            || line.contains(HANG_END)
    })
}

/// A field of crashlog's line, or of the hang watch's, in a shareable log (`at`,
/// `module_owner`, `command`).
fn crash_field<'a>(log: &'a str, name: &str) -> Option<&'a str> {
    let line = log
        .lines()
        .find(|line| line.contains(": CRASH (unhandled exception)") || line.contains(HANG_END))?;
    line_field(line, name)
}

/// The value of the field `name` in a line of a shareable log.
fn line_field<'a>(line: &'a str, name: &str) -> Option<&'a str> {
    line.split_whitespace()
        .find_map(|w| w.strip_prefix(name)?.strip_prefix('='))
}

/// What is logged about a run that crashed or was cut off, read from its shareable log: one of
/// the fixed words written here, never a word of the log.
/// - `crashKind`: `panic`, `exception`, or `hang` when the hang watch ended the run.
/// - `crashIn`, whose code it was in: `pecofence`, `windows` or `other` (another program's
///   module), as crashlog's `module_owner`; a panic is Vitrine's own.
/// - `stoppedIn`, where the log stops, the first of these that applies: `session_end` (Windows
///   had announced the end of the session), `exiting` (Vitrine had begun to quit),
///   `startup` (the start was not done), `shell_menu` or `command` (inside a command, by the
///   crash line or the hang watch's last word; `shell_menu`: one that builds Windows' menu
///   for a file), `not_responding` (the UI thread had stopped answering outside a command),
///   `asleep` (the PC had gone to sleep and not come back), else `running`.
fn end_words(log: &str) -> Vec<(&'static str, &'static str)> {
    let mut words = Vec::new();
    let crash = log.lines().find(|line| log_records_crash(line));
    if let Some(line) = crash {
        let panic = line.contains(": PANIC location=");
        let kind = match line.contains(HANG_END) {
            true => "hang",
            false if panic => "panic",
            false => "exception",
        };
        words.push(("crashKind", kind));
        let owner = match line_field(line, "module_owner") {
            Some("pecofence") => Some("pecofence"),
            Some("windows") => Some("windows"),
            Some("other") => Some("other"),
            _ => panic.then_some("pecofence"),
        };
        words.extend(owner.map(|owner| ("crashIn", owner)));
    }
    // The hang watch's last word, when it is that the UI thread does not answer.
    let stuck = log
        .rfind(": UI thread not responding")
        .filter(|&at| !log[at..].contains(": UI thread responding again"))
        .and_then(|at| log[at..].lines().next());
    // The command a line names, as a word (the hang watch writes `none` for none).
    let inside = |line: &str| match line_field(line, "command")? {
        "none" => None,
        "ItemMenu" | "PeekSearchRowMenu" | "Prewarm" => Some("shell_menu"),
        _ => Some("command"),
    };
    let asleep = log
        .rfind(": system suspending")
        .is_some_and(|at| !log[at..].contains(": system resumed"));
    let stopped = if log.contains(": session ending") {
        "session_end"
    } else if log.contains(": quitting") {
        "exiting"
    } else if !log.contains(": startup done") {
        "startup"
    } else if let Some(word) = crash.and_then(inside) {
        word
    } else if let Some(line) = stuck {
        inside(line).unwrap_or("not_responding")
    } else if asleep {
        "asleep"
    } else {
        "running"
    };
    words.push(("stoppedIn", stopped));
    words
}

/// The module crashlog's line in a shareable log names as the faulting one
/// (`at=ExplorerPatcher.amd64.dll+0xc0c1`).
fn crash_module(log: &str) -> Option<&str> {
    let at = crash_field(log, "at")?;
    at.split_once('+').map(|(module, _)| module)
}

/// The faulting module when it belongs to another program installed on the PC: crashlog found
/// it outside the Windows folder and Vitrine's own (`module_owner=other`), as WPS Office's
/// shell extension `qingshellext64.dll`.
fn other_programs_module(log: &str) -> Option<&str> {
    (crash_field(log, "module_owner") == Some("other"))
        .then(|| crash_module(log))
        .flatten()
}

/// Whether the run of a shareable log ended inside another program's module while it built
/// Windows' menu for an icon, for a Peek search row or, two seconds after its start, in the
/// background (crashlog's `command=ItemMenu`, `PeekSearchRowMenu`, `Prewarm`).
fn crashed_building_menu(log: &str) -> bool {
    other_programs_module(log).is_some()
        && matches!(
            crash_field(log, "command"),
            Some("ItemMenu" | "PeekSearchRowMenu" | "Prewarm")
        )
}

/// Whether a shareable log ends as a normal exit does (`main` writes `process exiting` last;
/// at a sign-out Windows may end the process before that, after `session ending`), or cannot
/// tell: an empty log, one that stopped at its size limit, or one of a version before the hang
/// watch, which wrote no `process exiting`.
fn log_ends_normally(log: &str) -> bool {
    log.trim().is_empty()
        || !log.contains(": hang watch started")
        || [
            ": process exiting",
            ": session ending",
            "(size limit reached",
        ]
        .iter()
        .any(|line| log.contains(line))
}

/// How this copy was installed: the Store, Setup (which leaves its uninstaller next to the
/// program; winget runs the same Setup) or a ZIP; `portable` runs keep their configuration
/// next to the program.
pub(super) fn install_kind(portable: bool) -> String {
    let kind = if pecofence_platform::process::is_packaged() {
        "Microsoft Store"
    } else if std::env::current_exe()
        .ok()
        .and_then(|exe| exe.parent().map(|dir| dir.join("unins000.exe").exists()))
        .unwrap_or(false)
    {
        "installer"
    } else {
        "ZIP"
    };
    if portable {
        format!("{kind}, portable")
    } else {
        kind.to_string()
    }
}

/// What the previous run left, read once at startup (see [`App::note_previous_run`]).
#[derive(Default)]
pub(super) struct RunEnd {
    /// The previous run ended in a panic or an unhandled exception (its shareable log says so).
    previous_run_crashed: bool,
    /// The previous run's shareable log stops without its last line: it hung and was ended, or
    /// was ended from Task Manager.
    previous_run_unfinished: bool,
    /// Item menus are built without Windows' part (`windows-menu-off.marker` beside the
    /// config): a run ended inside another program's module while it built such a menu, and
    /// the same right-click would end the next run too. The tray menu turns it back on.
    windows_menu_off: bool,
}

impl App {
    fn share_log(&self, suffix: &str) -> Option<String> {
        self.read_share_log(suffix).ok()
    }

    /// A shareable log's text; a file that exists but cannot be read is logged.
    fn read_share_log(&self, suffix: &str) -> std::io::Result<String> {
        let dir = crate::log_dir().ok_or(std::io::ErrorKind::NotFound)?;
        let name = pecofence_core::brand::log_file_name(self.instance.as_deref(), suffix);
        let read = std::fs::read(dir.join(name));
        if let Err(e) = &read
            && e.kind() != std::io::ErrorKind::NotFound
        {
            tracing::warn!(error = %e, "shareable log unreadable");
        }
        read.map(|bytes| String::from_utf8_lossy(&bytes).into_owned())
    }

    /// The previous run ended normally: it neither crashed nor stopped without its last line
    /// (known once `note_previous_run` ran).
    pub(super) fn previous_run_ended_normally(&self) -> bool {
        !self.run_end.previous_run_crashed && !self.run_end.previous_run_unfinished
    }

    /// At startup: read how the last run ended, and turn Windows' part of the item menus off
    /// when a menu extension ended it. The program says nothing to the user about it here.
    pub(super) fn note_previous_run(&mut self) {
        let previous = self.share_log(pecofence_core::brand::PREVIOUS_SHARE_LOG);
        let crashed = previous.as_deref().is_some_and(log_records_crash);
        self.run_end.previous_run_crashed = crashed;
        self.run_end.previous_run_unfinished = !crashed
            && previous
                .as_deref()
                .is_some_and(|log| !log_ends_normally(log));
        if self.run_end.previous_run_unfinished {
            tracing::info!("previous run did not end normally");
        }
        if !self.previous_run_ended_normally() {
            for (what, outcome) in &end_words(previous.as_deref().unwrap_or_default()) {
                tracing::info!(what, outcome, "previous run: how it ended");
            }
        }
        // A menu extension that ended the last run would end this one at the same
        // right-click: Windows' part of the item menus stays out until the user asks for it.
        let marker = self.state.windows_menu_marker();
        let menu_crash = crashed && previous.as_deref().is_some_and(crashed_building_menu);
        if menu_crash && let Err(e) = std::fs::write(&marker, b"") {
            tracing::warn!(error = %e, "marker for menus without the Windows part not written");
        }
        self.run_end.windows_menu_off = menu_crash || marker.exists();
        if self.run_end.windows_menu_off {
            tracing::info!(
                after_crash = menu_crash,
                "item menus are built without the Windows part"
            );
            // The way back is in the tray menu: the icon shows until it was taken.
            if !self.state.config.settings.show_tray_icon {
                self.apply_tray_wanted("item menus are without the Windows part");
            }
        }
        if crashed {
            // The module's name stays out of the log: it is the user's program.
            tracing::info!("previous run crashed");
        }
    }

    /// Item menus are built without Windows' part (see [`RunEnd::windows_menu_off`]).
    pub(super) fn windows_menu_off(&self) -> bool {
        self.run_end.windows_menu_off
    }

    /// The tray menu's entry: Windows' part is in the item menus again.
    pub(super) fn turn_windows_menu_on(&mut self) {
        let marker = self.state.windows_menu_marker();
        if let Err(e) = std::fs::remove_file(&marker)
            && e.kind() != std::io::ErrorKind::NotFound
        {
            tracing::warn!(error = %e, "marker for menus without the Windows part not removed");
        }
        self.run_end.windows_menu_off = false;
        tracing::info!("the Windows part of item menus turned back on from the tray menu");
        if !self.state.config.settings.show_tray_icon {
            self.apply_tray_wanted("the Windows part of item menus is back");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crash_lines_are_recognised() {
        assert!(log_records_crash(
            "2026-10-04T12:00:00Z ERROR pecofence: PANIC location=crates/app/src/x.rs:1:2 payload=boom\n"
        ));
        assert!(log_records_crash(
            "t ERROR pecofence_platform::crashlog: CRASH (unhandled exception) code=0xc0000005\n"
        ));
        assert!(!log_records_crash(
            "t  INFO pecofence::app: config loaded fences=7\n"
        ));
    }

    #[test]
    fn the_faulting_module_is_read_from_the_crash_line() {
        let log = "t  INFO pecofence::app: process started\n\
            t ERROR pecofence_platform::crashlog: CRASH (unhandled exception) code=0xc0000005 at=ExplorerPatcher.amd64.dll+0xc0c1 module_version=26100.8457.70.3 access=write stack=  ExplorerPatcher.amd64.dll+0xc0c1\n  combase.dll+0x1c6e85\n";
        assert_eq!(crash_module(log), Some("ExplorerPatcher.amd64.dll"));
        // Ours is named too: the marker is about another program's module only.
        let ours = "t ERROR pecofence_platform::crashlog: CRASH (unhandled exception) code=0xc0000005 at=pecofence.exe+0x1f368 stack=  ExplorerPatcher.amd64.dll+0x19b37\n";
        assert_eq!(crash_module(ours), Some("pecofence.exe"));
        // A panic names no module.
        assert_eq!(
            crash_module("t ERROR pecofence: PANIC location=crates/app/src/x.rs:1:2\n"),
            None
        );
    }

    #[test]
    fn another_programs_module_is_named_only_when_crashlog_says_so() {
        let wps = "t ERROR pecofence_platform::crashlog: CRASH (unhandled exception) code=0xc0000005 at=qingshellext64.dll+0x1b7b3 module_version=12.1.0.29162 module_owner=other access=read stack=  qingshellext64.dll+0x1b7b3\n  shell32.dll+0x349ac\n";
        assert_eq!(other_programs_module(wps), Some("qingshellext64.dll"));
        // Windows' own DLLs and Vitrine's are not another program's.
        let gpu = "t ERROR pecofence_platform::crashlog: CRASH (unhandled exception) code=0xc0000005 at=amdxx64.dll+0xd0c82 module_owner=windows stack=  amdxx64.dll+0xd0c82\n";
        assert_eq!(other_programs_module(gpu), None);
        let ours = "t ERROR pecofence_platform::crashlog: CRASH (unhandled exception) code=0xc0000005 at=pecofence.exe+0x1f368 module_owner=pecofence stack=  qingshellext64.dll+0x1\n";
        assert_eq!(other_programs_module(ours), None);
        // A log of 0.2.4 or earlier does not say: no module named.
        let old = "t ERROR pecofence_platform::crashlog: CRASH (unhandled exception) code=0xc0000005 at=qingshellext64.dll+0xbf23 module_version=12.1.0.29161 stack=  qingshellext64.dll+0xbf23\n";
        assert_eq!(other_programs_module(old), None);
        // Only crashlog's line counts, and only a field of that very name.
        assert_eq!(crash_field(wps, "module"), None);
        assert_eq!(
            other_programs_module("t  INFO x: module_owner=other\n"),
            None
        );
    }

    #[test]
    fn a_menu_extension_that_ended_the_run_is_recognised() {
        let menu = "t ERROR pecofence_platform::crashlog: CRASH (unhandled exception) code=0xc0000005 at=qingshellext64.dll+0x1b7b3 command=ItemMenu module_owner=other access=read stack=  qingshellext64.dll+0x1b7b3\n";
        assert!(crashed_building_menu(menu));
        assert!(crashed_building_menu(
            &menu.replace("command=ItemMenu", "command=PeekSearchRowMenu")
        ));
        assert!(crashed_building_menu(
            &menu.replace("command=ItemMenu", "command=Prewarm")
        ));
        // Another command, or Vitrine's own code under the menu: the menus stay whole.
        assert!(!crashed_building_menu(
            &menu.replace("command=ItemMenu", "command=Launch")
        ));
        assert!(!crashed_building_menu(
            &menu.replace("module_owner=other", "module_owner=pecofence")
        ));
        // The hang watch's line, when it ended a run stuck in a menu extension, reads the same.
        let hang = "t ERROR pecofence_platform::hangwatch: HANG: ending to restart at=YunShellExt64.dll+0x4c2 command=ItemMenu module_owner=other stack=  ntdll.dll+0x1\n";
        assert!(log_records_crash(hang));
        assert_eq!(other_programs_module(hang), Some("YunShellExt64.dll"));
        assert!(crashed_building_menu(hang));
    }

    #[test]
    fn unfinished_runs_are_recognised() {
        assert!(log_ends_normally(""));
        assert!(log_ends_normally(
            "t  INFO pecofence::app: process started\nt  INFO pecofence: process exiting code=0\n"
        ));
        assert!(log_ends_normally(
            "t  INFO pecofence::app: process started\nt  INFO pecofence::app: session ending: quitting close_app=false\n"
        ));
        assert!(log_ends_normally(
            "t  INFO pecofence::app: process started\n(size limit reached: only errors are recorded from here on)\n"
        ));
        assert!(!log_ends_normally(
            "t  INFO pecofence::app: process started\nt  INFO pecofence_platform::hangwatch: hang watch started\nt  WARN pecofence_platform::hangwatch: UI thread not responding ms=5000\n"
        ));
        // 0.2.3 and earlier wrote no `process exiting`: a log of theirs cannot tell.
        assert!(log_ends_normally(
            "t  INFO pecofence::app: process started\nt  INFO pecofence::app: tray exit\n"
        ));
    }

    #[test]
    fn a_usage_report_gets_fixed_words_for_how_a_run_ended() {
        let start = "t  INFO pecofence::app: process started\nt  INFO pecofence_platform::hangwatch: hang watch started\n";
        let up = format!("{start}t  INFO pecofence::app: startup done ms=420 windows=6\n");
        let words = |log: &str| {
            let words = end_words(log);
            let word = |name| words.iter().find(|(n, _)| *n == name).map(|(_, w)| *w);
            (
                word("crashKind"),
                word("crashIn"),
                word("stoppedIn").unwrap(),
            )
        };
        // Cut off: only where the log stops.
        assert_eq!(words(start), (None, None, "startup"));
        assert_eq!(words(&up), (None, None, "running"));
        let asleep = format!("{up}t  INFO pecofence::app: system suspending\n");
        assert_eq!(words(&asleep), (None, None, "asleep"));
        let awake = format!("{asleep}t  INFO pecofence::app: system resumed\n");
        assert_eq!(words(&awake), (None, None, "running"));
        // The hang watch's last word: outside a command, inside one, inside a menu's.
        let stuck = format!(
            "{up}t  WARN pecofence_platform::hangwatch: UI thread not responding ms=5000 command=none\nt  WARN pecofence_platform::hangwatch: UI thread stack stack=  C:\\Users\\me\\x.dll+0x1\n"
        );
        assert_eq!(words(&stuck), (None, None, "not_responding"));
        let in_command = stuck.replace("command=none", "command=LaunchItem");
        assert_eq!(words(&in_command), (None, None, "command"));
        let in_menu = stuck.replace("command=none", "command=ItemMenu");
        assert_eq!(words(&in_menu), (None, None, "shell_menu"));
        let back = format!(
            "{in_menu}t  INFO pecofence_platform::hangwatch: UI thread responding again ms=9000 command=ItemMenu\n"
        );
        assert_eq!(words(&back), (None, None, "running"));
        let exiting = format!("{back}t  INFO pecofence::app: quitting reason=tray\n");
        assert_eq!(words(&exiting), (None, None, "exiting"));
        // Crashes: the kind, whose module, and the command the crash line names.
        let wps = format!(
            "{up}t ERROR pecofence_platform::crashlog: CRASH (unhandled exception) code=0xc0000005 at=qingshellext64.dll+0x1b7b3 command=ItemMenu module_owner=other access=read stack=  qingshellext64.dll+0x1b7b3\n"
        );
        assert_eq!(
            words(&wps),
            (Some("exception"), Some("other"), "shell_menu")
        );
        let gpu = format!(
            "{up}t ERROR pecofence_platform::crashlog: CRASH (unhandled exception) code=0xc0000005 at=amdxx64.dll+0xd0c82 module_owner=windows stack=  amdxx64.dll+0xd0c82\n"
        );
        assert_eq!(words(&gpu), (Some("exception"), Some("windows"), "running"));
        let panic = format!(
            "{up}t ERROR pecofence: PANIC location=crates/app/src/x.rs:1:2 payload=boom command=MoveItems\n"
        );
        assert_eq!(words(&panic), (Some("panic"), Some("pecofence"), "command"));
        let hang = format!(
            "{in_menu}t ERROR pecofence_platform::hangwatch: HANG: ending to restart at=YunShellExt64.dll+0x4c2 command=ItemMenu module_owner=other stack=  ntdll.dll+0x1\n"
        );
        assert_eq!(words(&hang), (Some("hang"), Some("other"), "shell_menu"));
        // During the start, and after Windows announced the end of the session.
        let early = wps.replace("startup done", "tray icon at start");
        assert_eq!(words(&early), (Some("exception"), Some("other"), "startup"));
        // Only the words written in `end_words` come out, whatever the log holds.
        let odd = wps.replace("module_owner=other", "module_owner=C:\\Users\\me");
        assert_eq!(words(&odd), (Some("exception"), None, "shell_menu"));
    }
}
