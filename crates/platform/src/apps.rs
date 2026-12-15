//! The programs a person starts by name: the Start Menu's shortcuts and the apps the shell's
//! `AppsFolder` lists (packaged and Store apps).
//!
//! Scanned once, on a thread of its own, a few seconds after start: opening the search box never
//! waits for the shell. The list is a few hundred short names and a start target each; searching
//! it is a pass over those names with the same matcher as files.
//!
//! No shortcut is resolved here: the `.lnk` is started by the shell, so its target, arguments,
//! working directory and elevation flag stay Windows' business.

use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

use windows_core::{PCWSTR, PWSTR};

use crate::bindings::{
    BHID_EnumItems, CoTaskMemFree, IEnumShellItems, IShellItem, SHCreateItemFromParsingName, SIGDN,
};
use crate::wide::to_wide;

/// `SIGDN_DESKTOPABSOLUTEPARSING`: the parsing name of an item, which for a packaged app is its
/// AUMID (`Microsoft.WindowsCalculator_8wekyb3d8bbwe!App`). Not in the generated bindings.
const DESKTOP_ABSOLUTE_PARSING: SIGDN = 0x8002_8000u32 as i32;

/// How deep under `Programs` shortcuts are looked for: the folder nests vendor › product › tool.
const MAX_DEPTH: u8 = 4;

/// How a row starts its program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Launch {
    /// A Start Menu shortcut, started as Explorer would start it.
    Shortcut(PathBuf),
    /// A packaged app's AUMID, started through `shell:AppsFolder`.
    Packaged(String),
}

/// One program the search box can offer.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct App {
    /// What the Start Menu shows: the shortcut's name, or the app's display name.
    pub name: String,
    pub launch: Launch,
    /// The file whose icon stands for the row; none for a packaged app, whose icon lives in the
    /// app package rather than in a file.
    pub icon: Option<PathBuf>,
}

/// The list is replaced as a whole by [`scan_now`] (the settings page's 重新扫描), so readers take a
/// cheap `Arc` copy rather than borrowing a `'static` slice: a search that started on the old list
/// keeps its indexes valid to the end.
static APPS: RwLock<Option<Arc<Vec<App>>>> = RwLock::new(None);

/// The programs found so far; empty until the scan has finished.
pub fn apps() -> Arc<Vec<App>> {
    match APPS.read() {
        Ok(guard) => guard.clone().unwrap_or_default(),
        Err(_) => Arc::default(),
    }
}

/// Scans the Start Menu and the shell's app list and replaces the stored one.
///
/// On the calling thread: the shell work takes a second or more on a machine with a few hundred
/// programs, so the caller picks the thread (`settings::spawn_search_scan`) and decides when the
/// new list may be swapped in under a search that is already drawing its rows.
pub fn scan_now() -> usize {
    let found = scan();
    let count = found.len();
    tracing::debug!(apps = count, "app scan: done");
    match APPS.write() {
        Ok(mut guard) => *guard = Some(Arc::new(found)),
        Err(_) => tracing::warn!("app scan: the list could not be replaced"),
    }
    count
}

/// Starts `app`: the shortcut as Explorer starts it, a packaged app through its AUMID.
pub fn launch(app: &App) -> crate::Result<()> {
    match &app.launch {
        Launch::Shortcut(path) => {
            tracing::info!(name = %app.name, path = %path.display(), "app: starting a shortcut");
            crate::shell::shell_execute(path, None, None)
        }
        Launch::Packaged(id) => {
            let target = format!("shell:AppsFolder\\{id}");
            tracing::info!(name = %app.name, id = %id, "app: starting a packaged app");
            crate::shell::run_text("explorer.exe", &[target.as_str()], None)
        }
    }
}

fn scan() -> Vec<App> {
    // Shell namespace work needs a COM apartment; none of it touches a window.
    let _com = crate::com::MtaGuard::init().ok();
    let mut found = Vec::new();
    for dir in start_menu_dirs() {
        collect_shortcuts(&dir, 0, &mut found);
    }
    match packaged_apps() {
        Ok(list) => found.extend(list),
        Err(e) => tracing::debug!(error = %e, "app scan: AppsFolder could not be listed"),
    }
    found.sort_by_key(|a| a.name.to_lowercase());
    dedupe(&mut found);
    found
}

/// One row per program. The same program often has two shortcuts — a per-user install beside an
/// all-users one, copied short names in two vendor folders — or a Store app beside its desktop
/// shortcut; two rows reading one name are a choice the user cannot make.
///
/// Same name is not quite the same thing, though: two unrelated programs may share a name. So a
/// pair is merged only when it is plausibly one program — the same target, the same shortcut file
/// name, or the shell's own entry beside a shortcut (the shell lists a packaged app and its
/// desktop shortcut under one display name). The first one kept is the per-user shortcut's, then
/// the all-users', then the shell's app.
fn dedupe(found: &mut Vec<App>) {
    found.dedup_by(|later, kept| same_program(later, kept));
}

/// Whether two rows are one program, as far as the scan can tell without resolving a shortcut's
/// target (the `.lnk` is started by the shell, so it is never opened here).
fn same_program(a: &App, b: &App) -> bool {
    if !a.name.eq_ignore_ascii_case(&b.name) {
        return false;
    }
    match (&a.launch, &b.launch) {
        (Launch::Shortcut(one), Launch::Shortcut(two)) => {
            one == two
                || one
                    .file_name()
                    .is_some_and(|n| two.file_name().is_some_and(|m| n.eq_ignore_ascii_case(m)))
        }
        // The shell's entry beside a shortcut is the same app: `shell:AppsFolder` lists packaged
        // apps and desktop apps alike, and a Store app has its shortcut in the Start Menu too.
        (Launch::Packaged(_), Launch::Shortcut(_)) | (Launch::Shortcut(_), Launch::Packaged(_)) => {
            true
        }
        // Two packaged entries are one app only when they are the same app id.
        (Launch::Packaged(one), Launch::Packaged(two)) => one == two,
    }
}

/// `Programs` of the per-user and the all-users Start Menu. The physical folder name is the same
/// in every language; Windows localises it through `desktop.ini`, not on disk.
///
/// Public as well as used here: `app::start_menu` watches these two folders, so a program
/// installed while Vitrine runs is searchable without 重新扫描本机条目.
pub fn start_menu_dirs() -> Vec<PathBuf> {
    let mut dirs = Vec::new();
    for var in ["APPDATA", "ProgramData"] {
        let Some(root) = std::env::var_os(var) else {
            continue;
        };
        let dir = PathBuf::from(root)
            .join("Microsoft")
            .join("Windows")
            .join("Start Menu")
            .join("Programs");
        if dir.is_dir() {
            dirs.push(dir);
        }
    }
    dirs
}

/// Every shortcut under `dir`. Uninstallers, readme links and help files are left out: they are
/// not things one starts by name, and their names would crowd the list.
fn collect_shortcuts(dir: &Path, depth: u8, out: &mut Vec<App>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(kind) = entry.file_type() else {
            continue;
        };
        if kind.is_dir() {
            // `Startup` is what Windows opens when a person signs in, not a program one starts by
            // name: its shortcuts would read as apps nobody would pick. The folder's name is the
            // same on every language (Windows localises it through `desktop.ini`, not on disk).
            if depth == 0 && entry.file_name().eq_ignore_ascii_case("Startup") {
                continue;
            }
            if depth < MAX_DEPTH {
                collect_shortcuts(&path, depth + 1, out);
            }
            continue;
        }
        if !path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("lnk"))
        {
            continue;
        }
        let Some(stem) = path.file_stem().and_then(|s| s.to_str()) else {
            continue;
        };
        let lower = stem.to_lowercase();
        if lower.contains("uninstall")
            || lower.contains("卸载")
            || lower.contains("readme")
            || lower.starts_with("帮助")
        {
            continue;
        }
        out.push(App {
            name: stem.to_string(),
            launch: Launch::Shortcut(path.clone()),
            icon: Some(path),
        });
    }
}

/// The apps the shell's `AppsFolder` lists: packaged, Store and desktop apps Windows knows, with
/// their display names already in the UI language.
fn packaged_apps() -> crate::Result<Vec<App>> {
    let folder_path = to_wide("shell:AppsFolder");
    // SAFETY: the wide string outlives the call; the item is released when dropped.
    let folder: IShellItem = unsafe {
        SHCreateItemFromParsingName(
            PCWSTR(folder_path.as_ptr()),
            None::<&crate::bindings::IBindCtx>,
        )?
    };
    // SAFETY: `BHID_EnumItems` asks for the item enumerator of a folder item.
    let items: IEnumShellItems =
        unsafe { folder.BindToHandler(None::<&crate::bindings::IBindCtx>, &BHID_EnumItems)? };
    let mut found = Vec::new();
    loop {
        let mut next: Option<IShellItem> = None;
        // SAFETY: one item at a time; the enumerator owns the out parameter.
        let hr = unsafe { items.Next(1, &mut next, None) };
        if !hr.is_ok() {
            break;
        }
        let Some(item) = next else {
            break;
        };
        let name = display_name(&item, crate::bindings::SIGDN_NORMALDISPLAY);
        let id = display_name(&item, DESKTOP_ABSOLUTE_PARSING);
        // A folder in the app list has no application id; a package's id reads `<package>!<app>`.
        if name.is_empty() || !id.contains('!') {
            continue;
        }
        found.push(App {
            // The icon of a packaged app lives in its package, not in a file: the shell's own
            // parsing name for the app (`shell:AppsFolder\<AUMID>`) is what the icon reader takes,
            // as it takes a `::{CLSID}` namespace path.
            icon: Some(PathBuf::from(format!("shell:AppsFolder\\{id}"))),
            name,
            launch: Launch::Packaged(id),
        });
    }
    Ok(found)
}

/// The display name of a shell item, with the string the shell allocated freed again.
fn display_name(item: &IShellItem, kind: SIGDN) -> String {
    // SAFETY: the item lives for the call; the shell allocates the returned string.
    let Ok(raw) = (unsafe { item.GetDisplayName(kind) }) else {
        return String::new();
    };
    // SAFETY: `raw` is a NUL-terminated string the shell allocated.
    let text = unsafe { from_pwstr(raw) };
    // SAFETY: the string came from the shell's task allocator and is not used again.
    unsafe { CoTaskMemFree(raw.0.cast()) };
    text
}

/// Decodes a string the shell allocated. `PWSTR` carries no length, so it is read to its NUL.
///
/// # Safety
/// `p` must point at a NUL-terminated UTF-16 string.
unsafe fn from_pwstr(p: PWSTR) -> String {
    if p.0.is_null() {
        return String::new();
    }
    let mut len = 0usize;
    // SAFETY: the string is NUL-terminated, so the loop stops inside it.
    while unsafe { *p.0.add(len) } != 0 {
        len += 1;
    }
    // SAFETY: `len` counts the units before the NUL.
    String::from_utf16_lossy(unsafe { std::slice::from_raw_parts(p.0, len) })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The folders the scan reads exist and hold shortcuts on a normal install: a cheap check
    /// that the paths are still right on this Windows.
    #[test]
    fn start_menu_has_shortcuts() {
        let dirs = start_menu_dirs();
        assert!(!dirs.is_empty(), "no Start Menu folder found");
        let mut found = Vec::new();
        for dir in &dirs {
            collect_shortcuts(dir, 0, &mut found);
        }
        assert!(!found.is_empty(), "no shortcuts under the Start Menu");
        assert!(found.iter().all(|app| !app.name.is_empty()));
        assert!(
            found
                .iter()
                .filter_map(|app| app.icon.as_deref())
                .all(|icon| icon
                    .extension()
                    .is_some_and(|e| e.eq_ignore_ascii_case("lnk")))
        );
    }

    /// The app list of this machine can be listed through the shell, and every entry has a way
    /// to start it.
    #[test]
    fn packaged_apps_are_listed() {
        let _com = crate::com::MtaGuard::init().ok();
        let apps = packaged_apps().expect("AppsFolder should be listed");
        assert!(!apps.is_empty(), "no packaged apps found");
        for app in apps {
            assert!(!app.name.is_empty());
            assert!(aumid(&app).contains('!'), "{} is not an AUMID", aumid(&app));
        }
    }

    /// A packaged app's icon comes from its parsing name (`shell:AppsFolder\<AUMID>`), which the
    /// shell resolves: the row is not left blank.
    #[test]
    fn packaged_apps_have_icons() {
        let _com = crate::com::MtaGuard::init().ok();
        let Ok(apps) = packaged_apps() else {
            return;
        };
        let app = apps.first().expect("a packaged app");
        let icon = app.icon.as_deref().expect("a packaged app has an icon");
        assert_eq!(
            icon.to_string_lossy(),
            format!("shell:AppsFolder\\{}", aumid(app))
        );
        assert!(
            crate::fileinfo::small_icon(icon, false, true).is_some(),
            "{} has no icon from {}",
            app.name,
            icon.display()
        );
    }

    fn aumid(app: &App) -> &str {
        match &app.launch {
            Launch::Packaged(id) => id,
            Launch::Shortcut(_) => panic!("packaged apps never carry a shortcut"),
        }
    }

    fn app(name: &str, target: &str) -> App {
        App {
            name: name.to_string(),
            launch: Launch::Shortcut(PathBuf::from(target)),
            icon: None,
        }
    }

    fn packaged(name: &str, aumid: &str) -> App {
        App {
            name: name.to_string(),
            launch: Launch::Packaged(aumid.to_string()),
            icon: None,
        }
    }

    /// Two shortcuts reading the same name are one row: the user cannot choose between them, and
    /// the second is the same program installed twice or a Store app beside its shortcut.
    #[test]
    fn one_row_per_name() {
        let mut found = vec![
            app(
                "豆包",
                r"C:\Users\me\AppData\Roaming\Microsoft\Windows\Start Menu\Programs\豆包.lnk",
            ),
            app(
                "豆包",
                r"C:\ProgramData\Microsoft\Windows\Start Menu\Programs\豆包.lnk",
            ),
            app(
                "QQ",
                r"C:\ProgramData\Microsoft\Windows\Start Menu\Programs\QQ.lnk",
            ),
        ];
        dedupe(&mut found);
        assert_eq!(found.len(), 2);
        // The per-user shortcut is the one kept: it is listed first.
        assert!(matches!(&found[0].launch, Launch::Shortcut(p) if p.starts_with(r"C:\Users\me")));
        assert_eq!(found[1].name, "QQ");
    }

    /// The same name in another case is the same row too.
    #[test]
    fn names_are_compared_without_case() {
        let mut found = vec![app("Edge", r"C:\a\Edge.lnk"), app("EDGE", r"C:\b\EDGE.lnk")];
        dedupe(&mut found);
        assert_eq!(found.len(), 1);
    }

    /// A Store app and its desktop shortcut are one app: the shell lists both under one name.
    #[test]
    fn a_store_app_and_its_shortcut_are_one_row() {
        let mut found = vec![
            packaged("照片", "Microsoft.Windows.Photos_8wekyb3d8bbwe!App"),
            app(
                "照片",
                r"C:\ProgramData\Microsoft\Windows\Start Menu\Programs\照片.lnk",
            ),
        ];
        dedupe(&mut found);
        assert_eq!(found.len(), 1);
    }

    /// Two different programs that happen to share a name are two rows: their shortcuts are
    /// different files, and the scan has nothing else to go by.
    #[test]
    fn different_programs_with_one_name_are_kept() {
        let mut found = vec![
            app("工具", r"C:\VendorA\工具.lnk"),
            app("工具", r"C:\VendorB\tool.exe.lnk"),
        ];
        dedupe(&mut found);
        assert_eq!(found.len(), 2, "one name, two programs");

        // Two packaged entries are one app only under the same app id.
        let mut packaged_pair = vec![
            packaged("便签", "Microsoft.MicrosoftStickyNotes_8wekyb3d8bbwe!App"),
            packaged("便签", "Contoso.Notes_1234!App"),
        ];
        dedupe(&mut packaged_pair);
        assert_eq!(packaged_pair.len(), 2);
        let mut same = vec![
            packaged("便签", "Microsoft.MicrosoftStickyNotes_8wekyb3d8bbwe!App"),
            packaged("便签", "Microsoft.MicrosoftStickyNotes_8wekyb3d8bbwe!App"),
        ];
        dedupe(&mut same);
        assert_eq!(same.len(), 1);
    }

    /// `Programs\Startup` is what Windows opens at sign-in, not a program one starts by name: a
    /// shortcut there must not read as an app.
    #[test]
    fn startup_shortcuts_are_not_apps() {
        let root = std::env::temp_dir().join(format!("pecofence-startup-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        let startup = root.join("Startup");
        std::fs::create_dir_all(&startup).expect("the Startup folder");
        std::fs::write(root.join("程序.lnk"), b"").expect("a shortcut");
        std::fs::write(startup.join("自启项.lnk"), b"").expect("a shortcut in Startup");
        // A vendor folder's own `Startup` is a folder like any other: only the one beside the
        // shortcuts counts.
        let vendor = root.join("Vendor").join("Startup");
        std::fs::create_dir_all(&vendor).expect("a vendor folder");
        std::fs::write(vendor.join("工具.lnk"), b"").expect("a shortcut");

        let mut found = Vec::new();
        collect_shortcuts(&root, 0, &mut found);
        let mut names: Vec<&str> = found.iter().map(|a| a.name.as_str()).collect();
        names.sort_unstable();
        assert_eq!(names, vec!["工具", "程序"], "自启项 must not be listed");

        let _ = std::fs::remove_dir_all(&root);
    }
}
