//! Windows' own settings pages and tools, as the search box lists them: 显示设置, 控制面板,
//! 环境变量 … Each entry is a fixed line of the table below (a `ms-settings:` page, a console or
//! a program Windows' Run box starts), matched with the same name matcher as files, so its
//! Chinese label answers to pinyin ("xssz" for 显示设置) and its English aliases to what Windows
//! calls the page in English ("display", "environment variables").
//!
//! The table is static and loaded once: matching the box's text is a pass over about forty
//! short strings, no registry read, no COM, no window opened until a row is chosen.
//!
//! The labels are the Simplified Chinese source text. A language catalog that has them shows its
//! own words; otherwise the Chinese stands. ([`i18n::text`] is handed the table's strings, which
//! keeps them out of the source-message scan `scripts/check-locales.py` runs.)

use std::ops::Range;
use std::path::{Path, PathBuf};
use std::sync::{Arc, RwLock};

use crate::i18n;
use crate::matcher;

/// What a row starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// A `ms-settings:` page of the Settings app.
    Uri(&'static str),
    /// A console (`.msc`), a control panel applet (`.cpl`), a program and its arguments: what
    /// Windows' Run box starts for the same text.
    Run {
        file: &'static str,
        args: &'static [&'static str],
    },
}

/// Where a row's words come from, for the line under its name.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Origin {
    /// The Settings app.
    Settings,
    /// An item of the classic Control Panel.
    ControlPanel,
    /// A console or a program of the administration tools.
    Tools,
}

/// One settings page or tool the box can offer.
pub struct Entry {
    /// What the row is known by when its switch or override is saved: never the label, which a
    /// later version may reword (the user's choice would drop on upgrade).
    pub id: &'static str,
    /// Simplified Chinese source text, the name the row shows.
    pub label: &'static str,
    /// What else finds it: Windows' English names for the page and the words people type.
    pub aliases: &'static [&'static str],
    /// The Control Panel item this row stands in for, as its `::{CLSID}`, when there is one. The
    /// Control Panel names its items in the system's language and the tables are Chinese, so the
    /// name is no way to recognise the same thing twice; a CLSID is.
    pub panel: Option<&'static str>,
    pub origin: Origin,
    pub action: Action,
}

const fn run(file: &'static str, args: &'static [&'static str]) -> Action {
    Action::Run { file, args }
}

/// Every page and tool the search box knows. Sorted by what people look for most, which is the
/// order of equal matches.
pub static ENTRIES: &[Entry] = &[
    // The Settings app (ms-settings: pages).
    Entry {
        id: "display",
        panel: None,
        label: "显示设置",
        aliases: &["display", "screen", "resolution", "monitor"],
        origin: Origin::Settings,
        action: Action::Uri("ms-settings:display"),
    },
    Entry {
        id: "sound",
        panel: None,
        label: "声音设置",
        aliases: &["sound", "audio", "volume", "speaker"],
        origin: Origin::Settings,
        action: Action::Uri("ms-settings:sound"),
    },
    Entry {
        id: "bluetooth",
        panel: None,
        label: "蓝牙",
        aliases: &["bluetooth"],
        origin: Origin::Settings,
        action: Action::Uri("ms-settings:bluetooth"),
    },
    Entry {
        id: "network",
        panel: None,
        label: "网络和 Internet",
        aliases: &["network", "internet", "ethernet"],
        origin: Origin::Settings,
        action: Action::Uri("ms-settings:network"),
    },
    Entry {
        id: "network-wifi",
        panel: None,
        label: "WLAN",
        aliases: &["wifi", "wireless", "wlan"],
        origin: Origin::Settings,
        action: Action::Uri("ms-settings:network-wifi"),
    },
    Entry {
        id: "network-proxy",
        panel: None,
        label: "代理",
        aliases: &["proxy"],
        origin: Origin::Settings,
        action: Action::Uri("ms-settings:network-proxy"),
    },
    Entry {
        id: "powersleep",
        panel: None,
        label: "电源和睡眠",
        aliases: &["power", "sleep", "battery", "hibernate"],
        origin: Origin::Settings,
        action: Action::Uri("ms-settings:powersleep"),
    },
    Entry {
        id: "storagesense",
        panel: None,
        label: "存储",
        aliases: &["storage", "disk space", "sense"],
        origin: Origin::Settings,
        action: Action::Uri("ms-settings:storagesense"),
    },
    Entry {
        id: "appsfeatures",
        panel: None,
        label: "应用和功能",
        aliases: &["apps", "uninstall", "installed apps"],
        origin: Origin::Settings,
        action: Action::Uri("ms-settings:appsfeatures"),
    },
    Entry {
        id: "defaultapps",
        panel: None,
        label: "默认应用",
        aliases: &["default apps", "associations"],
        origin: Origin::Settings,
        action: Action::Uri("ms-settings:defaultapps"),
    },
    Entry {
        id: "windowsupdate",
        panel: None,
        label: "Windows 更新",
        aliases: &["windows update", "update", "wu"],
        origin: Origin::Settings,
        action: Action::Uri("ms-settings:windowsupdate"),
    },
    Entry {
        id: "personalization",
        panel: None,
        label: "个性化",
        aliases: &[
            "personalization",
            "wallpaper",
            "theme",
            "background",
            "colours",
        ],
        origin: Origin::Settings,
        action: Action::Uri("ms-settings:personalization"),
    },
    Entry {
        id: "dateandtime",
        panel: None,
        label: "时间和语言",
        aliases: &["date", "time", "language", "region"],
        origin: Origin::Settings,
        action: Action::Uri("ms-settings:dateandtime"),
    },
    Entry {
        id: "mousetouchpad",
        panel: None,
        label: "鼠标",
        aliases: &["mouse", "pointer", "touchpad"],
        origin: Origin::Settings,
        action: Action::Uri("ms-settings:mousetouchpad"),
    },
    Entry {
        id: "typing",
        panel: None,
        label: "输入",
        aliases: &["typing", "keyboard", "ime"],
        origin: Origin::Settings,
        action: Action::Uri("ms-settings:typing"),
    },
    Entry {
        id: "easeofaccess",
        panel: None,
        label: "辅助功能",
        aliases: &["accessibility", "ease of access", "narrator", "magnifier"],
        origin: Origin::Settings,
        action: Action::Uri("ms-settings:easeofaccess"),
    },
    Entry {
        id: "taskbar",
        panel: None,
        label: "任务栏",
        aliases: &["taskbar"],
        origin: Origin::Settings,
        action: Action::Uri("ms-settings:taskbar"),
    },
    Entry {
        id: "yourinfo",
        panel: None,
        label: "账户",
        aliases: &["account", "your info", "sign in"],
        origin: Origin::Settings,
        action: Action::Uri("ms-settings:yourinfo"),
    },
    Entry {
        id: "clipboard",
        panel: None,
        label: "剪贴板",
        aliases: &["clipboard", "history"],
        origin: Origin::Settings,
        action: Action::Uri("ms-settings:clipboard"),
    },
    Entry {
        id: "privacy",
        panel: None,
        label: "隐私和权限",
        aliases: &["privacy", "permissions", "camera", "microphone"],
        origin: Origin::Settings,
        action: Action::Uri("ms-settings:privacy"),
    },
    Entry {
        id: "remotedesktop",
        panel: None,
        label: "远程桌面",
        aliases: &["remote desktop", "rdp"],
        origin: Origin::Settings,
        action: Action::Uri("ms-settings:remotedesktop"),
    },
    Entry {
        id: "developers",
        panel: None,
        label: "开发者选项",
        aliases: &["developer", "developer mode"],
        origin: Origin::Settings,
        action: Action::Uri("ms-settings:developers"),
    },
    Entry {
        id: "about",
        panel: None,
        label: "关于本机",
        aliases: &["about", "system info", "windows version"],
        origin: Origin::Settings,
        action: Action::Uri("ms-settings:about"),
    },
    // The Control Panel's own pages.
    Entry {
        id: "control",
        panel: None,
        label: "控制面板",
        aliases: &["control panel", "cpl"],
        origin: Origin::ControlPanel,
        action: run("control.exe", &[]),
    },
    Entry {
        id: "appwiz",
        panel: Some("{7B81BE6A-CE2B-4676-A29E-EB907A5126C5}"),
        label: "程序和功能",
        aliases: &["programs and features", "uninstall a program", "appwiz"],
        origin: Origin::ControlPanel,
        action: run("appwiz.cpl", &[]),
    },
    Entry {
        id: "powercfg",
        panel: Some("{025A5937-A6BE-4686-A844-36FE4BEC8B6D}"),
        label: "电源选项",
        aliases: &["power options", "power plan", "powercfg"],
        origin: Origin::ControlPanel,
        action: run("powercfg.cpl", &[]),
    },
    Entry {
        id: "ncpa",
        panel: None,
        label: "网络连接",
        aliases: &["network connections", "adapters", "ncpa"],
        origin: Origin::ControlPanel,
        action: run("ncpa.cpl", &[]),
    },
    Entry {
        id: "main",
        panel: Some("{6C8EEC18-8D75-41B2-A177-8831D59D2D50}"),
        label: "鼠标属性",
        aliases: &["mouse properties", "main cpl"],
        origin: Origin::ControlPanel,
        action: run("main.cpl", &[]),
    },
    Entry {
        id: "timedate",
        panel: Some("{E2E7934B-DCE5-43C4-9576-7FE4F75E7480}"),
        label: "日期和时间",
        aliases: &["date and time", "clock", "timedate"],
        origin: Origin::ControlPanel,
        action: run("timedate.cpl", &[]),
    },
    Entry {
        id: "intl",
        panel: Some("{62D8ED13-C9D0-4CE8-A914-47DD628FB1B0}"),
        label: "区域",
        aliases: &["region", "locale", "intl"],
        origin: Origin::ControlPanel,
        action: run("intl.cpl", &[]),
    },
    Entry {
        id: "printers",
        panel: Some("{A8A91A66-3A7D-4424-8D24-04E180695C7A}"),
        label: "设备和打印机",
        aliases: &["devices and printers", "printer"],
        origin: Origin::ControlPanel,
        action: run("explorer.exe", &["shell:PrintersFolder"]),
    },
    Entry {
        id: "fonts",
        panel: None,
        label: "字体",
        aliases: &["fonts", "typeface"],
        origin: Origin::ControlPanel,
        action: run("explorer.exe", &["shell:Fonts"]),
    },
    // The administration tools.
    Entry {
        id: "devmgmt",
        panel: Some("{74246BFC-4C96-11D0-ABEF-0020AF6B0B7A}"),
        label: "设备管理器",
        aliases: &["device manager", "driver", "devmgmt"],
        origin: Origin::Tools,
        action: run("devmgmt.msc", &[]),
    },
    Entry {
        id: "services",
        panel: None,
        label: "服务",
        aliases: &["services", "services msc"],
        origin: Origin::Tools,
        action: run("services.msc", &[]),
    },
    Entry {
        id: "taskschd",
        panel: None,
        label: "任务计划程序",
        aliases: &["task scheduler", "taskschd"],
        origin: Origin::Tools,
        action: run("taskschd.msc", &[]),
    },
    Entry {
        id: "diskmgmt",
        panel: None,
        label: "磁盘管理",
        aliases: &["disk management", "partition", "diskmgmt"],
        origin: Origin::Tools,
        action: run("diskmgmt.msc", &[]),
    },
    Entry {
        id: "compmgmt",
        panel: None,
        label: "计算机管理",
        aliases: &["computer management", "compmgmt"],
        origin: Origin::Tools,
        action: run("compmgmt.msc", &[]),
    },
    Entry {
        id: "eventvwr",
        panel: None,
        label: "事件查看器",
        aliases: &["event viewer", "eventvwr"],
        origin: Origin::Tools,
        action: run("eventvwr.msc", &[]),
    },
    Entry {
        id: "systempropertiesadvanced",
        panel: None,
        label: "高级系统设置",
        aliases: &[
            "advanced system settings",
            "system properties",
            "performance",
        ],
        origin: Origin::Tools,
        action: run("SystemPropertiesAdvanced.exe", &[]),
    },
    Entry {
        id: "environment",
        panel: None,
        label: "环境变量",
        aliases: &["environment variables", "env", "path"],
        origin: Origin::Tools,
        action: run("rundll32.exe", &["sysdm.cpl,EditEnvironmentVariables"]),
    },
    Entry {
        id: "msconfig",
        panel: None,
        label: "系统配置",
        aliases: &["system configuration", "msconfig", "startup"],
        origin: Origin::Tools,
        action: run("msconfig.exe", &[]),
    },
    Entry {
        id: "msinfo32",
        panel: None,
        label: "系统信息",
        aliases: &["system information", "msinfo32", "hardware"],
        origin: Origin::Tools,
        action: run("msinfo32.exe", &[]),
    },
    Entry {
        id: "resmon",
        panel: None,
        label: "资源监视器",
        aliases: &["resource monitor", "resmon"],
        origin: Origin::Tools,
        action: run("resmon.exe", &[]),
    },
    Entry {
        id: "cleanmgr",
        panel: None,
        label: "磁盘清理",
        aliases: &["disk cleanup", "cleanmgr", "temp"],
        origin: Origin::Tools,
        action: run("cleanmgr.exe", &[]),
    },
    Entry {
        id: "regedit",
        panel: None,
        label: "注册表编辑器",
        aliases: &["registry", "regedit"],
        origin: Origin::Tools,
        action: run("regedit.exe", &[]),
    },
    // The pages and tools people ask for by name after the pages above.
    Entry {
        id: "windowsdefender",
        panel: None,
        label: "Windows 安全中心",
        aliases: &["windows security", "defender", "security", "antivirus"],
        origin: Origin::Settings,
        action: Action::Uri("ms-settings:windowsdefender"),
    },
    Entry {
        id: "firewall",
        panel: None,
        label: "Windows 防火墙",
        aliases: &["firewall", "windows defender firewall"],
        origin: Origin::ControlPanel,
        action: run("firewall.cpl", &[]),
    },
    Entry {
        id: "notifications",
        panel: None,
        label: "通知",
        aliases: &["notifications", "notification"],
        origin: Origin::Settings,
        action: Action::Uri("ms-settings:notifications"),
    },
    Entry {
        id: "startupapps",
        panel: None,
        label: "启动应用",
        aliases: &["startup apps", "startup", "autostart"],
        origin: Origin::Settings,
        action: Action::Uri("ms-settings:startupapps"),
    },
    Entry {
        id: "recovery",
        panel: Some("{9FE63AFD-59CF-4419-9775-ABCC3849F861}"),
        label: "恢复",
        aliases: &["recovery", "reset", "factory reset"],
        origin: Origin::Settings,
        action: Action::Uri("ms-settings:recovery"),
    },
    Entry {
        id: "network-airplanemode",
        panel: None,
        label: "飞行模式",
        aliases: &["airplane mode", "flight mode"],
        origin: Origin::Settings,
        action: Action::Uri("ms-settings:network-airplanemode"),
    },
    Entry {
        id: "network-vpn",
        panel: None,
        label: "VPN",
        aliases: &["vpn", "virtual private network"],
        origin: Origin::Settings,
        action: Action::Uri("ms-settings:network-vpn"),
    },
    Entry {
        id: "troubleshoot",
        panel: Some("{C58C4893-3BE0-4B45-ABB5-A63E4B8C8651}"),
        label: "疑难解答",
        aliases: &["troubleshoot", "troubleshooting", "diagnose"],
        origin: Origin::Settings,
        action: Action::Uri("ms-settings:troubleshoot"),
    },
    Entry {
        id: "mmsys",
        panel: Some("{F2DDFC82-8F12-4CDD-B7DC-D4FE1425AA4D}"),
        label: "声音",
        aliases: &["sound properties", "playback", "recording", "mmsys"],
        origin: Origin::ControlPanel,
        action: run("mmsys.cpl", &[]),
    },
    Entry {
        id: "keyboard",
        panel: Some("{725BE8F7-668E-4C7B-8F90-46BDB0936430}"),
        label: "键盘",
        aliases: &["keyboard"],
        origin: Origin::ControlPanel,
        action: run("control.exe", &["keyboard"]),
    },
    Entry {
        id: "inetcpl",
        panel: Some("{A3DD4F92-658A-410F-84FD-6FBBBEF2FFFE}"),
        label: "Internet 选项",
        aliases: &["internet options", "inetcpl", "internet properties"],
        origin: Origin::ControlPanel,
        action: run("inetcpl.cpl", &[]),
    },
    Entry {
        id: "rstrui",
        panel: None,
        label: "系统还原",
        aliases: &["system restore", "restore point", "rstrui"],
        origin: Origin::Tools,
        action: run("rstrui.exe", &[]),
    },
    Entry {
        id: "taskmgr",
        panel: None,
        label: "任务管理器",
        aliases: &["task manager", "taskmgr", "processes"],
        origin: Origin::Tools,
        action: run("taskmgr.exe", &[]),
    },
    Entry {
        id: "perfmon",
        panel: None,
        label: "性能监视器",
        aliases: &["performance monitor", "perfmon"],
        origin: Origin::Tools,
        action: run("perfmon.exe", &[]),
    },
    Entry {
        id: "gpedit",
        panel: None,
        label: "组策略",
        aliases: &["group policy", "gpedit", "policy"],
        origin: Origin::Tools,
        action: run("gpedit.msc", &[]),
    },
    Entry {
        id: "secpol",
        panel: None,
        label: "本地安全策略",
        aliases: &["local security policy", "secpol"],
        origin: Origin::Tools,
        action: run("secpol.msc", &[]),
    },
    Entry {
        id: "lusrmgr",
        panel: None,
        label: "本地用户和组",
        aliases: &["local users and groups", "lusrmgr", "users"],
        origin: Origin::Tools,
        action: run("lusrmgr.msc", &[]),
    },
    Entry {
        id: "fsmgmt",
        panel: None,
        label: "共享文件夹",
        aliases: &["shared folders", "shares", "fsmgmt"],
        origin: Origin::Tools,
        action: run("fsmgmt.msc", &[]),
    },
    Entry {
        id: "odbcad32",
        panel: None,
        label: "ODBC 数据源",
        aliases: &["odbc", "data sources"],
        origin: Origin::Tools,
        action: run("odbcad32.exe", &[]),
    },
    Entry {
        id: "mstsc",
        panel: None,
        label: "远程桌面连接",
        aliases: &["remote desktop connection", "mstsc", "rdp"],
        origin: Origin::Tools,
        action: run("mstsc.exe", &[]),
    },
    Entry {
        id: "osk",
        panel: None,
        label: "屏幕键盘",
        aliases: &["on-screen keyboard", "osk"],
        origin: Origin::Tools,
        action: run("osk.exe", &[]),
    },
    Entry {
        id: "magnify",
        panel: None,
        label: "放大镜",
        aliases: &["magnifier", "magnify", "zoom"],
        origin: Origin::Tools,
        action: run("magnify.exe", &[]),
    },
    Entry {
        id: "narrator",
        panel: None,
        label: "讲述人",
        aliases: &["narrator", "screen reader"],
        origin: Origin::Tools,
        action: run("narrator.exe", &[]),
    },
    Entry {
        id: "charmap",
        panel: None,
        label: "字符映射表",
        aliases: &["character map", "charmap", "symbols"],
        origin: Origin::Tools,
        action: run("charmap.exe", &[]),
    },
];

/// A row the box offers: which entry, how well its name matched, and the characters of that name
/// to highlight (empty when the match was in an alias, which the row does not show).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    pub index: usize,
    pub score: u32,
    pub marks: Vec<Range<usize>>,
}

impl Hit {
    pub fn entry(&self) -> &'static Entry {
        &ENTRIES[self.index]
    }
}

/// The name a row shows, in the UI's language when a catalog has it.
pub fn label(index: usize) -> &'static str {
    i18n::text(ENTRIES[index].label)
}

/// The line under the name: where the page lives (设置, 控制面板, 管理工具).
pub fn origin_text(origin: Origin) -> &'static str {
    i18n::text(origin_source(origin))
}

/// [`origin_text`]'s Chinese source, which an exported file keeps: the file is read on other
/// machines, in other languages.
pub fn origin_source(origin: Origin) -> &'static str {
    match origin {
        Origin::Settings => "Windows 设置",
        Origin::ControlPanel => "控制面板",
        Origin::Tools => "管理工具",
    }
}

/// Whether `entry` stands in for the Control Panel item `name` (as the Control Panel shows it, in
/// the system's language) or `clsid` (`{…}`, when the shell names the item by one).
fn covers(entry: &Entry, name: &str, clsid: Option<&str>) -> bool {
    if let (Some(clsid), Some(panel)) = (clsid, entry.panel) {
        if clsid.eq_ignore_ascii_case(panel) {
            return true;
        }
    }
    entry.label.eq_ignore_ascii_case(name)
        || entry.aliases.iter().any(|a| a.eq_ignore_ascii_case(name))
}

/// Whether a table row stands in for this Control Panel item — `name` as the Control Panel shows
/// it, in the system's language, and `clsid` when it is a `::{…}` item — so that the two read as
/// one row, not two.
///
/// The CLSID is the reliable half: `电源选项` and `Power Options` are the same applet under two
/// languages, and a Chinese table cannot be matched against a Control Panel speaking English by
/// name. The name is the fallback for the few items the shell lists by a path rather than a
/// CLSID (`字体`), and for a row whose CLSID is not known; the aliases are Windows' own English
/// names, which is what those items read as on an English system.
pub fn covers_panel(name: &str, clsid: Option<&str>) -> bool {
    ENTRIES.iter().any(|entry| covers(entry, name, clsid))
}

/// The keys of every table row that stands in for this Control Panel item. A caller that hides
/// the item has to know which row took its place: switching that row off is how the user asks for
/// the Control Panel's own row back.
pub fn covering_ids(name: &str, clsid: Option<&str>) -> Vec<&'static str> {
    ENTRIES
        .iter()
        .filter(|entry| covers(entry, name, clsid))
        .map(|entry| entry.id)
        .collect()
}

/// Where a row's icon comes from, as a folder and a file under the Windows directory: the
/// Settings app for a `ms-settings:` page, else the console or program the row starts — in
/// `System32`, or in the Windows directory itself for explorer.
pub fn icon_file(entry: &Entry) -> (&'static str, &'static str) {
    match entry.action {
        Action::Uri(_) => ("ImmersiveControlPanel", "SystemSettings.exe"),
        Action::Run {
            file: "explorer.exe",
            ..
        } => ("", "explorer.exe"),
        Action::Run { file, .. } => ("System32", file),
    }
}

/// Whether this machine has the page or tool at `index`: the table holds every Windows edition's
/// rows (组策略 is not on a Home edition, 本地用户和组 not on every language), so a row whose
/// program is not on disk is not offered.
///
/// A `ms-settings:` page is judged by the Settings app it opens in: Windows has no list of the
/// pages to read, and the rows here are the ones every Windows 10 and 11 carries, so the app's
/// presence is the one thing worth checking — an image without it (Server Core, a stripped
/// install) has nothing behind those 23 rows.
///
/// Probed on first use and kept: a search stays a pass over short strings. 重新扫描本机条目 calls
/// [`rescan`] so a tool installed while Vitrine runs appears without a restart.
pub fn available(index: usize) -> bool {
    let flags = FLAGS
        .read()
        .ok()
        .and_then(|guard| guard.clone())
        .unwrap_or_else(rescan);
    flags.get(index).copied().unwrap_or(false)
}

/// The flags, empty until the first probe.
static FLAGS: RwLock<Option<Arc<Vec<bool>>>> = RwLock::new(None);

/// Probes every entry again (69 file-existence checks, well under a millisecond) and keeps the
/// answer: what 重新扫描本机条目 does, so a tool installed meanwhile is offered.
pub fn rescan() -> Arc<Vec<bool>> {
    let flags = Arc::new(ENTRIES.iter().map(probe).collect::<Vec<bool>>());
    // A poisoned lock keeps the flags the search already has; probing is idempotent, so the answer
    // this call returns is good for the caller either way.
    if let Ok(mut guard) = FLAGS.write() {
        *guard = Some(Arc::clone(&flags));
    }
    flags
}

/// The programs a row starts live in `System32`, or in the Windows directory itself for the few
/// that do (regedit, explorer); a `ms-settings:` page lives in the Settings app, whose absence
/// leaves the row opening nothing. `windows` is the Windows directory, passed in so the answer
/// can be tested without one.
fn probe_in(entry: &Entry, windows: &Path) -> bool {
    match entry.action {
        Action::Run { file, .. } => {
            windows.join("System32").join(file).exists() || windows.join(file).exists()
        }
        Action::Uri(_) => {
            let (folder, file) = icon_file(entry);
            windows.join(folder).join(file).exists()
        }
    }
}

/// `probe_in` on this machine's Windows directory.
fn probe(entry: &Entry) -> bool {
    let root = std::env::var_os("SystemRoot")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(r"C:\Windows"));
    probe_in(entry, &root)
}

/// The entries `query` finds, best match first, at most `limit`. The loosest kind of match (the
/// query's letters in order with gaps, as for a long file name) is left out here: among forty
/// short names it would put half the table in the list for any two letters.
pub fn search(query: &str, limit: usize) -> Vec<Hit> {
    let query = query.trim();
    if query.is_empty() || limit == 0 {
        return Vec::new();
    }
    let mut hits: Vec<Hit> = Vec::new();
    for (index, entry) in ENTRIES.iter().enumerate() {
        // A row this Windows edition or language does not have is not offered.
        if !available(index) {
            continue;
        }
        // The best of the label and the aliases; the label's own match is the one highlighted.
        let mut best: Option<(u32, Vec<Range<usize>>)> = None;
        for (name, shown) in std::iter::once((entry.label, true))
            .chain(entry.aliases.iter().map(|alias| (*alias, false)))
        {
            let Some(m) = matcher::match_name(name, query) else {
                continue;
            };
            if matcher::is_loose_score(m.score) {
                continue;
            }
            if best.as_ref().is_none_or(|(score, _)| m.score > *score) {
                best = Some((m.score, if shown { m.ranges } else { Vec::new() }));
            }
        }
        if let Some((score, marks)) = best {
            hits.push(Hit {
                index,
                score,
                marks,
            });
        }
    }
    // The table's order settles equal matches: what people look for most comes first.
    hits.sort_by(|a, b| b.score.cmp(&a.score).then(a.index.cmp(&b.index)));
    hits.truncate(limit);
    hits
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(query: &str) -> Vec<&'static str> {
        search(query, 20).iter().map(|h| h.entry().label).collect()
    }

    /// A Windows directory of the test's own, with `paths` created under it: the probe reads files
    /// and nothing else, so where they are is the whole answer.
    fn windows_dir(name: &str, paths: &[&str]) -> PathBuf {
        let root =
            std::env::temp_dir().join(format!("pecofence-probe-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&root);
        std::fs::create_dir_all(&root).expect("the test's Windows directory");
        for path in paths {
            let full = root.join(path);
            std::fs::create_dir_all(full.parent().expect("a file under the root"))
                .expect("the file's folder");
            std::fs::write(&full, b"").expect("the file");
        }
        root
    }

    fn page(label: &'static str) -> &'static Entry {
        ENTRIES
            .iter()
            .find(|e| e.label == label)
            .expect("the table names the page")
    }

    /// A `ms-settings:` row opens in the Settings app: without it the row would open nothing, so it
    /// is not offered. The pages themselves cannot be read off Windows; the app is what can.
    #[test]
    fn a_page_row_needs_the_settings_app() {
        let entry = page("显示设置");
        let without = windows_dir("no-settings", &["System32\\notepad.exe"]);
        assert!(!probe_in(entry, &without));
        let with = windows_dir(
            "with-settings",
            &["ImmersiveControlPanel\\SystemSettings.exe"],
        );
        assert!(probe_in(entry, &with));
        let _ = std::fs::remove_dir_all(&without);
        let _ = std::fs::remove_dir_all(&with);
    }

    /// A tool row reads its own program: nothing there, nothing offered.
    #[test]
    fn a_tool_row_needs_its_program() {
        let entry = page("设备管理器");
        let Action::Run { file, .. } = entry.action else {
            panic!("设备管理器 is a program, not a page");
        };
        let bare = windows_dir("bare", &[]);
        assert!(!probe_in(entry, &bare));
        let with = windows_dir("tool", &[&format!("System32\\{file}")]);
        assert!(probe_in(entry, &with), "the tool's program is on disk");
        let _ = std::fs::remove_dir_all(&bare);
        let _ = std::fs::remove_dir_all(&with);
    }

    /// explorer sits in the Windows directory itself, not in `System32`.
    #[test]
    fn a_row_in_the_windows_directory_itself_is_found() {
        let entry = ENTRIES
            .iter()
            .find(|e| {
                matches!(
                    e.action,
                    Action::Run {
                        file: "explorer.exe",
                        ..
                    }
                )
            })
            .expect("the table starts explorer");
        let root = windows_dir("explorer", &["explorer.exe"]);
        assert!(probe_in(entry, &root));
        let _ = std::fs::remove_dir_all(&root);
    }

    /// The Chinese label answers to its pinyin initials and to its full pinyin.
    #[test]
    fn pinyin_finds_a_page() {
        assert_eq!(names("xssz").first(), Some(&"显示设置"));
        assert_eq!(names("xianshi").first(), Some(&"显示设置"));
        assert_eq!(names("huanjingbianliang").first(), Some(&"环境变量"));
        assert_eq!(names("环境").first(), Some(&"环境变量"));
    }

    /// Windows' English names find the pages too, and the English match is not highlighted in
    /// the Chinese label.
    #[test]
    fn english_aliases_find_a_page() {
        let hits = search("environment variables", 5);
        assert_eq!(hits.first().map(|h| h.entry().label), Some("环境变量"));
        assert!(hits[0].marks.is_empty());
        assert_eq!(names("display").first(), Some(&"显示设置"));
        assert_eq!(names("regedit").first(), Some(&"注册表编辑器"));
        assert_eq!(names("wifi").first(), Some(&"WLAN"));
    }

    /// A label the query only loosely fits is left out: two letters do not list the table.
    #[test]
    fn loose_matches_are_left_out() {
        assert!(names("qxzj").is_empty());
        assert!(names("zzz").is_empty());
        assert!(search("", 5).is_empty());
        assert!(search("display", 0).is_empty());
    }

    /// A panel item names the rows that stand in for it, so a caller can ask whether the row that
    /// would replace it is still on: switching it off must give the Control Panel's own row back.
    #[test]
    fn a_panel_item_names_its_cover() {
        assert_eq!(covering_ids("电源选项", None), vec!["powercfg"], "by name");
        assert_eq!(
            covering_ids(
                "Power Options",
                Some("{025A5937-A6BE-4686-A844-36FE4BEC8B6D}")
            ),
            vec!["powercfg"],
            "by CLSID, in another language"
        );
        assert!(covering_ids("颜色管理", None).is_empty());
    }

    /// Each row that stands in for a Control Panel item knows its CLSID, and no two rows claim the
    /// same one.
    #[test]
    fn panel_clsids_are_well_formed_and_unique() {
        let mut seen = Vec::new();
        for entry in ENTRIES {
            let Some(panel) = entry.panel else {
                continue;
            };
            assert!(
                panel.starts_with('{')
                    && panel.ends_with('}')
                    && panel.len() == 38
                    && panel[1..37]
                        .chars()
                        .all(|c| c.is_ascii_hexdigit() || c == '-'),
                "{}: {panel}",
                entry.id
            );
            assert!(!seen.contains(&panel), "{panel} is claimed twice");
            seen.push(panel);
        }
        assert!(
            seen.len() >= 10,
            "only {} rows name a panel item",
            seen.len()
        );
    }

    /// The Control Panel names its items in the system's language while the tables are Chinese, so
    /// the CLSID is what keeps one thing from reading as two rows: 电源选项 and Power Options are
    /// the same applet, and neither matches the other by name.
    #[test]
    fn a_panel_item_is_recognised_by_its_clsid_in_any_language() {
        let power = "{025A5937-A6BE-4686-A844-36FE4BEC8B6D}";
        assert!(covers_panel("Power Options", Some(power)));
        assert!(covers_panel("电源选项", Some(power)));
        // Case is the shell's business, not the user's.
        assert!(covers_panel(
            "whatever",
            Some("{025a5937-a6be-4686-a844-36fe4bec8b6d}")
        ));
        // A name the table has, with no CLSID to go by (字体 is listed by a path).
        assert!(covers_panel("字体", None));
        assert!(covers_panel("Fonts", None), "the English name is an alias");
        // An item the table does not know stays its own row.
        assert!(!covers_panel(
            "Color Management",
            Some("{B2C761C6-29BC-4F19-9251-E6195265BAF1}")
        ));
        assert!(!covers_panel("颜色管理", None));
    }

    /// Best match first, then the table's order; never more rows than asked for.
    #[test]
    fn best_match_first() {
        let hits = search("设置", 3);
        assert_eq!(hits.len(), 3);
        assert!(hits.windows(2).all(|w| w[0].score >= w[1].score));
        assert_eq!(hits[0].entry().label, "显示设置");
        // The highlight ranges are char indices of the label shown.
        assert_eq!(hits[0].marks, vec![2..4]);
    }

    /// Every row can show an icon: the file it points at is where the Windows directory says it
    /// is (`System32\control.exe`, `ImmersiveControlPanel\SystemSettings.exe`, …). A program an
    /// edition of Windows does not ship — System Restore on a Server image — is not a mistake in
    /// the table, and that row is not offered there at all (`probe`), so it is named here.
    #[test]
    fn every_entry_has_an_icon() {
        let not_in_every_edition = ["系统还原"];
        let root = std::env::var_os("SystemRoot")
            .map(std::path::PathBuf::from)
            .unwrap_or_else(|| std::path::PathBuf::from(r"C:\Windows"));
        let mut missing = Vec::new();
        for entry in ENTRIES {
            let (folder, file) = icon_file(entry);
            let in_folder = if folder.is_empty() {
                root.join(file)
            } else {
                root.join(folder).join(file)
            };
            // A few programs (regedit, explorer) sit in the Windows directory itself.
            if !(in_folder.exists() || root.join(file).exists()) {
                missing.push(entry.label);
            }
        }
        let unexpected: Vec<&&str> = missing
            .iter()
            .filter(|label| !not_in_every_edition.contains(label))
            .collect();
        assert!(
            unexpected.is_empty(),
            "rows whose program is missing, and whose label is not in the list above: {unexpected:?} (all missing: {missing:?})"
        );
    }

    /// A row this machine has no program for is not offered: 组策略 on a Home edition.
    #[test]
    fn a_row_without_its_program_is_not_offered() {
        let missing = Entry {
            id: "missing",
            panel: None,
            label: "不存在的工具",
            aliases: &[],
            origin: Origin::Tools,
            action: run("definitely-not-on-this-pc-12114.exe", &[]),
        };
        assert!(!probe(&missing));
        assert!(
            probe(&ENTRIES[0]),
            "a ms-settings: page is always taken as there"
        );
        assert!(names("不存在的工具").is_empty());
    }

    /// Every row can be started: a `ms-settings:` URI, or a file the Run box knows.
    #[test]
    fn every_entry_starts_something() {
        for entry in ENTRIES {
            match entry.action {
                Action::Uri(uri) => assert!(uri.starts_with("ms-settings:"), "{uri}"),
                Action::Run { file, .. } => {
                    assert!(
                        file.ends_with(".exe") || file.ends_with(".msc") || file.ends_with(".cpl"),
                        "{file}"
                    )
                }
            }
            assert!(!entry.label.is_empty());
        }
    }
}
