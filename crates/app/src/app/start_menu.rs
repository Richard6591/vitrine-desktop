//! The Start Menu's `Programs` folders, watched so a program installed while Vitrine runs can be
//! searched without 重新扫描本机条目.
//!
//! This is the cheap half of the idea: a shortcut appearing in either folder schedules one full
//! rescan (`settings::spawn_search_scan`) two seconds after the last change. Listing `AppsFolder`
//! takes a second or more, so nothing is added incrementally yet — but an install writes a burst
//! of files, the burst is coalesced into one scan, and the scan runs on its own thread. The log
//! says how often this fires, which is what decides whether the incremental version is worth it.
//!
//! The watch itself costs nothing while idle: two directory handles and a pending
//! `ReadDirectoryChangesW` each, waited for on the shared watcher hub (see `platform::watcher`).

use super::*;

/// Quiet time after the last Start Menu change before the rescan starts: an installer writes its
/// shortcuts over a second or two, and one scan serves the lot.
pub(super) const SETTLE_MS: u32 = 2000;

/// Watchers on the per-user and the all-users `Programs` folders, both whole trees, each with its
/// folder: a dead one can then be told from a live one (`ensure_start_menu_watchers`).
///
/// Keyed on shortcuts alone: installers also write `desktop.ini`, icons and uninstall keys around
/// them, and a scan for those would be wasted.
pub(super) fn start_watchers(dirs: Vec<PathBuf>, control: HWND) -> Vec<(PathBuf, DirWatcher)> {
    let control = control.0 as isize;
    let mut started = Vec::new();
    for dir in dirs {
        let watched = dir.clone();
        match DirWatcher::start_tree(&dir, move |events| {
            let shortcuts = events.iter().filter(|e| is_shortcut(e)).count();
            if shortcuts == 0 {
                return;
            }
            tracing::info!(
                folder = %watched.display(),
                events = events.len(),
                shortcuts,
                "start menu changed: a rescan is scheduled"
            );
            let control = HWND(control as *mut core::ffi::c_void);
            window::post_message(control, WM_APP_START_MENU_CHANGED, 0, 0);
        }) {
            Ok(watcher) => started.push((dir, watcher)),
            Err(e) => tracing::warn!(
                error = %e,
                folder = %dir.display(),
                "start menu: the folder cannot be watched; 重新扫描本机条目 still reads it"
            ),
        }
    }
    started
}

/// Every `Programs` folder, watched: what the app does at boot.
pub(super) fn start_all(control: HWND) -> Vec<(PathBuf, DirWatcher)> {
    let started = start_watchers(pecofence_platform::apps::start_menu_dirs(), control);
    if started.is_empty() {
        tracing::warn!(
            "start menu: nothing is watched; 重新扫描本机条目 is the only way to see a change"
        );
    } else {
        tracing::info!(
            folders = started.len(),
            "start menu: watching for new programs"
        );
    }
    started
}

/// The folders in `wanted` that no running watcher holds and that can be read now: the ones whose
/// watcher has to start — or start again, after its folder was deleted, renamed away, or could
/// not be opened at boot.
pub(super) fn unwatched(wanted: Vec<PathBuf>, held: &[PathBuf]) -> Vec<PathBuf> {
    wanted
        .into_iter()
        .filter(|dir| !held.iter().any(|h| h == dir))
        .filter(|dir| std::fs::read_dir(dir).is_ok())
        .collect()
}

/// Whether the event names a file the app scan would list: a Start Menu shortcut.
///
/// `.url` is left out on purpose: a website link is not an app (`apps::collect_shortcuts` reads
/// `.lnk` only), so a scan for one would read the shell's whole app list for nothing.
fn is_shortcut(event: &FsEvent) -> bool {
    let path = match event {
        FsEvent::Added(p) | FsEvent::Removed(p) | FsEvent::Modified(p) => p,
        FsEvent::RenamedOld(p) | FsEvent::RenamedNew(p) => p,
        // A batch too big for the buffer: the scan is owed whatever the files were.
        FsEvent::Overflow => return true,
    };
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("lnk"))
}

/// A change that asked for a scan while one was already running.
///
/// `spawn_search_scan` refuses rather than queues, so the running scan may have taken its snapshot
/// before the shortcut landed and reach its end without it: the ask has to be written down and
/// made again when that scan ends, or the program waits for the folder's next change — days, on a
/// machine that installs nothing.
#[derive(Debug, Default)]
pub(super) struct PendingScan {
    owed: bool,
}

impl PendingScan {
    /// A change asks for a scan; `started` is what `spawn_search_scan` answered. False means a scan
    /// was already running and this ask is owed one when it ends.
    pub(super) fn asked(&mut self, started: bool) -> bool {
        if started {
            return false;
        }
        self.owed = true;
        true
    }

    /// The scan that refused the ask has ended: whether another one is owed (the flag is cleared).
    pub(super) fn take(&mut self) -> bool {
        std::mem::take(&mut self.owed)
    }
}

impl App {
    /// A minute's housekeeping, beside the desktop watchers': the `Programs` folders are watched
    /// again wherever the watch ended (the folder deleted and made anew, a share that was away)
    /// or never began (a folder locked at boot). A restarted watch may have missed shortcuts, so
    /// a change is taken: the app list is read again.
    pub(super) fn ensure_start_menu_watchers(&mut self) {
        self.start_menu_watchers.retain(|(_, w)| w.is_running());
        let held: Vec<PathBuf> = self
            .start_menu_watchers
            .iter()
            .map(|(dir, _)| dir.clone())
            .collect();
        let missing = unwatched(pecofence_platform::apps::start_menu_dirs(), &held);
        if missing.is_empty() {
            return;
        }
        let started = start_watchers(missing, self.control.hwnd());
        if started.is_empty() {
            return;
        }
        tracing::info!(folders = started.len(), "start menu: watching again");
        self.start_menu_watchers.extend(started);
        // While nothing watched, an install may have landed unannounced: read the list again.
        self.on_start_menu_changed();
    }

    /// `WM_APP_START_MENU_CHANGED` after [`SETTLE_MS`] of quiet: read the app list again, quietly —
    /// the user asked for nothing. The scan has a thread of its own and replaces the list as a
    /// whole (`settings::spawn_search_scan`), which is what keeps row indexes honest.
    pub(super) fn on_start_menu_changed(&mut self) {
        // A scan already running may have its snapshot taken from before this change: asking is
        // refused, and `on_search_scanned` asks again when that scan ends (`PendingScan`).
        let started = self.spawn_search_scan(false);
        if self.search_pending.asked(started) {
            tracing::info!("start menu changed: a scan is running; the rescan is owed");
        } else if started {
            tracing::info!("start menu changed: scanning for new programs");
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The bug this guards: a shortcut written while 「重新扫描」 or the start-up scan runs was
    /// logged and dropped, so the program showed up only when the folder changed again.
    #[test]
    fn a_change_during_a_scan_is_owed_another_scan() {
        let mut pending = PendingScan::default();
        assert!(pending.asked(false), "a refused ask is owed");
        assert!(pending.take(), "the scan that refused takes it up");
        assert!(!pending.take(), "and only once");
    }

    #[test]
    fn a_change_that_starts_the_scan_owes_nothing() {
        let mut pending = PendingScan::default();
        assert!(!pending.asked(true));
        assert!(!pending.take());
    }

    #[test]
    fn a_burst_during_one_scan_owes_one_more_scan() {
        let mut pending = PendingScan::default();
        pending.asked(false);
        pending.asked(false);
        pending.asked(false);
        assert!(pending.take());
        assert!(!pending.take(), "three asks, one scan");
    }

    #[test]
    fn a_refused_ask_is_kept_until_a_scan_ends() {
        let mut pending = PendingScan::default();
        pending.asked(false);
        // Nothing takes it up while the scan runs; the flag survives repeated asks.
        pending.asked(false);
        assert!(pending.take());
    }

    #[test]
    fn only_shortcuts_ask_for_a_scan() {
        let p = |name: &str| FsEvent::Added(PathBuf::from(name));
        assert!(is_shortcut(&p(r"C:\Start Menu\Programs\QQ.lnk")));
        assert!(is_shortcut(&p(r"C:\Start Menu\Programs\QQ.LNK")));
        assert!(!is_shortcut(&p(r"C:\Start Menu\Programs\desktop.ini")));
        assert!(!is_shortcut(&p(r"C:\Start Menu\Programs\图标.ico")));
        // A website link is not an app: the scan reads `.lnk` only, so a rescan for a `.url` would
        // read the shell's whole app list for nothing.
        assert!(!is_shortcut(&p(r"C:\Start Menu\Programs\官网.url")));
        // A batch that overflowed the buffer could have held a shortcut: read the folders again.
        assert!(is_shortcut(&FsEvent::Overflow));
    }

    /// The folders a watch is (re)started for: not the ones already running, and not the ones
    /// that cannot be read — a deleted folder is asked about again once it is back.
    #[test]
    fn only_unread_or_unwatched_folders_are_started_again() {
        let root = std::env::temp_dir().join(format!("pecofence-watch-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let held = root.join("held");
        let loose = root.join("loose");
        let gone = root.join("gone");
        std::fs::create_dir_all(&held).expect("the folder a watcher holds");
        std::fs::create_dir_all(&loose).expect("the folder nothing watches");

        let wanted = vec![held.clone(), loose.clone(), gone.clone()];
        let missing = unwatched(wanted, std::slice::from_ref(&held));
        assert_eq!(
            missing,
            vec![loose],
            "the held one and the missing one stay out"
        );

        let _ = std::fs::remove_dir_all(&root);
    }
}
