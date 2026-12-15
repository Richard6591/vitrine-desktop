//! The Control Panel's own items, read from the shell: 系统, 设备管理器, 字体, 网络和共享中心 …
//!
//! `shell:ControlPanelFolder` is a shell namespace, a folder like any other to the shell API, so
//! the list is the one Windows shows in 控制面板 (所有项) on this machine: names in the system's
//! language, and only the items this edition has. The table in `pecofence_core::system_search`
//! still holds what the namespace cannot: the `ms-settings:` pages and the commands Windows'
//! Run box starts (环境变量, 注册表编辑器).
//!
//! Scanned once, on a thread of its own: opening the search box never waits for the shell.

use std::path::PathBuf;
use std::sync::{Arc, RwLock};

use windows_core::{PCWSTR, PWSTR};

use crate::bindings::{
    BHID_EnumItems, CoTaskMemFree, IEnumShellItems, IShellItem, SHCreateItemFromParsingName, SIGDN,
};
use crate::wide::to_wide;

/// `SIGDN_DESKTOPABSOLUTEPARSING`: the parsing name of an item (`::{CLSID}\0\::{CLSID}` for a
/// Control Panel item). Not in the generated bindings.
const DESKTOP_ABSOLUTE_PARSING: SIGDN = 0x8002_8000u32 as i32;

/// One item of the Control Panel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Item {
    /// The name the Control Panel shows, in the system's language.
    pub name: String,
    /// The item's parsing name: what opens it and what its icon is read from.
    pub parsing: PathBuf,
}

/// Replaced as a whole by [`scan_now`] (重新扫描本机条目), so readers take an `Arc` copy: a search
/// that started on the old list keeps its indexes valid to the end.
static ITEMS: RwLock<Option<Arc<Vec<Item>>>> = RwLock::new(None);

/// The items found so far; empty until the scan has finished.
pub fn items() -> Arc<Vec<Item>> {
    match ITEMS.read() {
        Ok(guard) => guard.clone().unwrap_or_default(),
        Err(_) => Arc::default(),
    }
}

/// Scans the Control Panel and replaces the stored list.
///
/// On the calling thread: the caller picks it (`settings::spawn_search_scan`) and decides when the
/// new list may be swapped in under a search that is already drawing its rows. A read that fails
/// keeps the list the search already has rather than emptying it.
pub fn scan_now() -> usize {
    match scan() {
        Ok(found) => {
            let count = found.len();
            tracing::debug!(items = count, "control panel: scan done");
            match ITEMS.write() {
                Ok(mut guard) => *guard = Some(Arc::new(found)),
                Err(_) => tracing::warn!("control panel: the list could not be replaced"),
            }
            count
        }
        Err(e) => {
            tracing::debug!(error = %e, "control panel: the list could not be read");
            items().len()
        }
    }
}

/// Starts `item` the way a double-click in the Control Panel does.
pub fn open(item: &Item) -> crate::Result<()> {
    crate::shell::shell_execute(&item.parsing, None, None)
}

/// The `::{CLSID}` identifying `item`, when the shell names it by one: the last `::{…}` of its
/// parsing name (`::{26EE0668-…}\0\::{025A5937-…}`). A few items are listed by a path instead
/// (`…\0\字体`) and have none.
///
/// The CLSID is what tells the same applet apart under two languages: the Control Panel of an
/// English Windows and a Chinese table both mean `{025A5937-…}` by 电源选项 and Power Options.
pub fn clsid(item: &Item) -> Option<String> {
    let parsing = item.parsing.to_string_lossy();
    let start = parsing.rfind("::{")? + 2;
    let rest = &parsing[start..];
    let end = rest.find('}')? + 1;
    Some(rest[..end].to_string())
}

fn scan() -> crate::Result<Vec<Item>> {
    // Shell namespace work needs a COM apartment; nothing here touches a window.
    let _com = crate::com::MtaGuard::init().ok();
    let folder_path = to_wide("shell:ControlPanelFolder");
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
        let parsing = display_name(&item, DESKTOP_ABSOLUTE_PARSING);
        // An item the shell cannot name by parsing name cannot be opened or drawn.
        if name.is_empty() || parsing.is_empty() {
            continue;
        }
        found.push(Item {
            name,
            parsing: PathBuf::from(parsing),
        });
    }
    found.sort_by_key(|i| i.name.to_lowercase());
    found.dedup_by(|a, b| a.name == b.name);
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

    /// This machine's Control Panel can be listed, and every item opens by its parsing name.
    #[test]
    fn control_panel_items_are_listed() {
        let found = scan().expect("shell:ControlPanelFolder should be listed");
        assert!(!found.is_empty(), "no Control Panel items found");
        for item in &found {
            assert!(!item.name.is_empty());
            let parsing = item.parsing.to_string_lossy();
            // A page is `::{CLSID}`; a folder inside the Control Panel is a path (on some
            // editions `Administrative Tools` points into the Start Menu). Both open.
            assert!(
                parsing.starts_with("::{") || std::path::Path::new(parsing.as_ref()).is_absolute(),
                "{parsing} is not a shell parsing name"
            );
        }
    }

    /// The items are named by `::{CLSID}` or, for a few, by a path inside the Control Panel
    /// folder: both open, and the CLSID is there whenever the shell has one.
    #[test]
    fn an_item_knows_its_clsid() {
        let found = match scan() {
            Ok(found) => found,
            Err(_) => return,
        };
        let with_clsid = found.iter().filter(|i| clsid(i).is_some()).count();
        assert!(
            with_clsid > found.len() / 2,
            "{with_clsid} of {} items have a CLSID",
            found.len()
        );
        for item in &found {
            if let Some(id) = clsid(item) {
                assert!(
                    id.starts_with('{') && id.ends_with('}') && !id.contains("::"),
                    "{id}"
                );
                assert_eq!(id.matches("::{").count(), 0, "{id}");
                assert_eq!(id.matches('{').count(), 1, "{id}");
            }
        }
    }

    /// The icon of an item comes from its parsing name: the shell resolves it, not a file path.
    #[test]
    fn an_item_has_an_icon() {
        let found = match scan() {
            Ok(found) => found,
            Err(_) => return,
        };
        let item = found.first().expect("an item");
        assert!(
            crate::shell::is_namespace_path(&item.parsing),
            "{} is not read as a namespace path",
            item.parsing.display()
        );
        assert!(
            crate::fileinfo::small_icon(&item.parsing, false, true).is_some(),
            "{} has no icon",
            item.name
        );
    }
}
