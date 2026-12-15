//! The search tables' user side: the entries the user adds, the switches they turn off, and the
//! targets they point elsewhere — all edited in 设置 → 静态表 / 内置命令.
//!
//! The program's own tables (`system_search::ENTRIES`, `commands::COMMANDS`) are `&'static`
//! literals: they cannot bend at run time, and their names, aliases and words are the program's.
//! What the user can change is their on/off switch and, through an [`Override`], the target one of
//! them opens. Everything else this module holds is owned: an entry typed in by hand, which
//! searches beside the built-in ones, in the same group (系统设置 or 命令), matched by the same
//! name matcher.
//!
//! Every change goes through [`snapshot`] first, which keeps one [`GroupState`] per group, so
//! 「撤回」 puts the table back exactly as it was before the last 新增 / 编辑 / 删除 / 还原.

use std::ops::Range;

use serde::{Deserialize, Serialize};

use crate::matcher;
use crate::model::SearchSettings;

/// Which group of the box an entry belongs to.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub enum Group {
    /// 系统设置: beside 显示设置 and 环境变量.
    Setting,
    /// 命令: beside 百度一下 and 打开设置.
    Command,
}

impl Group {
    /// The `SearchSettings` list that holds this group's switched-off keys (built-in ids and
    /// added entries' ids, never labels).
    fn hidden(self, search: &SearchSettings) -> &Vec<String> {
        match self {
            Self::Setting => &search.hidden_settings,
            Self::Command => &search.hidden_commands,
        }
    }

    fn hidden_mut(self, search: &mut SearchSettings) -> &mut Vec<String> {
        match self {
            Self::Setting => &mut search.hidden_settings,
            Self::Command => &mut search.hidden_commands,
        }
    }

    fn overridden(self, search: &SearchSettings) -> &Vec<Override> {
        match self {
            Self::Setting => &search.overrides,
            Self::Command => &search.overrides,
        }
    }

    fn overridden_mut(self, search: &mut SearchSettings) -> &mut Vec<Override> {
        match self {
            Self::Setting => &mut search.overrides,
            Self::Command => &mut search.overrides,
        }
    }

    /// Whether the group as a whole is switched on.
    pub fn on(self, search: &SearchSettings) -> bool {
        match self {
            Self::Setting => search.system_settings,
            Self::Command => search.builtin_commands,
        }
    }

    pub fn set_on(self, search: &mut SearchSettings, on: bool) {
        match self {
            Self::Setting => search.system_settings = on,
            Self::Command => search.builtin_commands = on,
        }
    }

    /// Whether `label` names one of the program's own entries in this group.
    pub fn is_builtin(self, label: &str) -> bool {
        match self {
            Self::Setting => crate::system_search::ENTRIES
                .iter()
                .any(|e| e.label.eq_ignore_ascii_case(label)),
            Self::Command => crate::commands::COMMANDS
                .iter()
                .any(|c| c.label.eq_ignore_ascii_case(label)),
        }
    }

    /// What a built-in entry is saved by: the id the table carries beside its label. A switch or an
    /// override written against this survives the label being reworded in a later version.
    pub fn key_of(self, label: &str) -> Option<&'static str> {
        match self {
            Self::Setting => crate::system_search::ENTRIES
                .iter()
                .find(|e| e.label.eq_ignore_ascii_case(label))
                .map(|e| e.id),
            Self::Command => crate::commands::COMMANDS
                .iter()
                .find(|c| c.label.eq_ignore_ascii_case(label))
                .map(|c| c.id),
        }
    }

    /// The label of the built-in entry `key` names, when it names one.
    pub fn label_of_key(self, key: &str) -> Option<&'static str> {
        match self {
            Self::Setting => crate::system_search::ENTRIES
                .iter()
                .find(|e| e.id == key)
                .map(|e| e.label),
            Self::Command => crate::commands::COMMANDS
                .iter()
                .find(|c| c.id == key)
                .map(|c| c.label),
        }
    }

    /// Whether `key` names one of the program's own entries in this group.
    pub fn is_builtin_key(self, key: &str) -> bool {
        self.label_of_key(key).is_some()
    }

    /// The label of every entry the program ships in this group, in table order.
    pub fn builtin_labels(self) -> Vec<&'static str> {
        match self {
            Self::Setting => crate::system_search::ENTRIES
                .iter()
                .map(|e| e.label)
                .collect(),
            Self::Command => crate::commands::COMMANDS.iter().map(|c| c.label).collect(),
        }
    }

    /// The default target of a built-in entry, when `label` names one.
    pub fn builtin_action(self, label: &str) -> Option<Action> {
        match self {
            Self::Setting => crate::system_search::ENTRIES
                .iter()
                .find(|e| e.label.eq_ignore_ascii_case(label))
                .map(|e| match e.action {
                    crate::system_search::Action::Uri(uri) => Action::Uri {
                        uri: uri.to_string(),
                    },
                    crate::system_search::Action::Run { file, args } => Action::Run {
                        file: file.to_string(),
                        args: args.iter().map(|a| (*a).to_string()).collect(),
                    },
                }),
            Self::Command => crate::commands::COMMANDS
                .iter()
                .find(|c| c.label.eq_ignore_ascii_case(label))
                .map(|c| match c.action {
                    crate::commands::Action::Web { url } => Action::Web {
                        url: url.to_string(),
                    },
                    crate::commands::Action::OpenSettings => Action::Settings,
                    crate::commands::Action::CopyIp => Action::CopyIp,
                }),
        }
    }
}

/// What an entry does once chosen.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase", tag = "kind")]
pub enum Action {
    /// A web page with the box's text in place of `{query}`.
    Web { url: String },
    /// A `ms-settings:` page (or any URI the shell knows), opened as it is.
    Uri { uri: String },
    /// A program, a console or a document, with its arguments: what the Run box starts.
    Run {
        file: String,
        #[serde(default)]
        args: Vec<String>,
    },
    /// A command line of the user's own, run in `cmd.exe` with its window left open: `ping
    /// 8.8.8.8`, `ipconfig /all`. `{query}` stands for what was typed in the box. Only an entry
    /// the user made here gets one — an imported file's lines are asked about one by one.
    Cmd { line: String },
    /// Vitrine's own settings window.
    Settings,
    /// This computer's address, copied.
    CopyIp,
}

impl Action {
    /// Whether Vitrine starts this without asking: an address the shell resolves, an absolute
    /// path to a program, or a command line the user wrote here themselves. Worked out when the
    /// entry is saved, so a line the box cannot run is refused before it is stored.
    pub fn check(&self) -> Result<(), String> {
        match self {
            Self::Web { url } => {
                if url.starts_with("https://") || url.starts_with("http://") {
                    Ok(())
                } else {
                    Err(crate::i18n::format(
                        "{0}：web 命令要写 http 或 https 地址",
                        std::slice::from_ref(url),
                    ))
                }
            }
            Self::Uri { uri } => {
                let known = [
                    "ms-settings:",
                    "ms-",
                    "shell:",
                    "http://",
                    "https://",
                    "file://",
                ];
                if known.iter().any(|k| uri.starts_with(k)) || uri.contains("://") {
                    Ok(())
                } else {
                    Err(crate::i18n::format(
                        "{0}：shell 打不开这个地址",
                        std::slice::from_ref(uri),
                    ))
                }
            }
            Self::Run { file, .. } => {
                let path = std::path::Path::new(file);
                let absolute = path.is_absolute() || file.starts_with(r"\\");
                let named = path.extension().is_some_and(|e| {
                    !e.is_empty()
                        && e.to_string_lossy()
                            .chars()
                            .all(|c| c.is_ascii_alphanumeric())
                });
                if absolute && named {
                    Ok(())
                } else {
                    Err(crate::i18n::format(
                        "{0}：程序要写完整路径，带扩展名",
                        std::slice::from_ref(file),
                    ))
                }
            }
            // A command line the user typed here: theirs to run, so only its shape is checked.
            Self::Cmd { line } => {
                if line.trim().is_empty() {
                    Err(crate::i18n::text("命令行不能为空").to_string())
                } else if line.contains(['\r', '\n']) {
                    Err(crate::i18n::text("命令行只能写一行").to_string())
                } else {
                    Ok(())
                }
            }
            Self::Settings | Self::CopyIp => Ok(()),
        }
    }

    /// The Segoe MDL2 Assets character a command row draws.
    pub fn glyph(&self) -> &'static str {
        match self {
            Self::Web { .. } => "\u{E774}",
            Self::Settings => "\u{E713}",
            Self::Cmd { .. } => "\u{E756}",
            Self::CopyIp => "\u{E8C8}",
            Self::Uri { .. } | Self::Run { .. } => "\u{E8E5}",
        }
    }
}

/// An entry the user added, owned.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Entry {
    /// What 编辑 and 删除 name this entry by; empty in an entry saved before ids existed, in which
    /// case the label stands in.
    #[serde(default)]
    pub id: String,
    pub group: Group,
    /// The name the row shows.
    pub label: String,
    /// What else finds it.
    #[serde(default)]
    pub aliases: Vec<String>,
    /// The line under the name; empty leaves the group's own words.
    #[serde(default)]
    pub detail: String,
    /// A file whose icon the row shows; empty asks the action.
    #[serde(default)]
    pub icon: String,
    pub action: Action,
}

impl Entry {
    /// What identifies this entry in a list: its id, or the label for one saved before ids.
    pub fn key(&self) -> &str {
        if self.id.is_empty() {
            &self.label
        } else {
            &self.id
        }
    }

    /// The file the row's icon is read from, when the entry names one or starts a program by
    /// path.
    pub fn icon_file(&self) -> Option<&str> {
        if !self.icon.is_empty() {
            return Some(&self.icon);
        }
        match &self.action {
            Action::Run { file, .. } if std::path::Path::new(file).is_absolute() => Some(file),
            _ => None,
        }
    }
}

/// A target the user set for one of the program's own entries. The name, aliases and words stay
/// the program's; only where it goes changes.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Override {
    pub group: Group,
    /// The built-in entry's key — its id, not its label, so a reworded label keeps the override.
    #[serde(alias = "label")]
    pub key: String,
    pub action: Action,
}

/// Everything one group's table holds: 「还原」 and 「撤回」 move it as a whole.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct GroupState {
    /// Whether the group is on.
    pub on: bool,
    /// Keys the user switched off.
    #[serde(default)]
    pub hidden: Vec<String>,
    #[serde(default)]
    pub overrides: Vec<Override>,
    #[serde(default)]
    pub extras: Vec<Entry>,
}

/// One step back for one group: its table as it was before the last change.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[cfg_attr(feature = "schema", derive(schemars::JsonSchema))]
#[serde(rename_all = "camelCase")]
pub struct Undo {
    pub group: Group,
    pub state: GroupState,
}

/// One row of a group's table, as 设置 draws it: a built-in entry (with its switch and any
/// override) or an added one.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    /// The built-in entry's key (its id), or an added entry's key (its id, else its label).
    pub key: String,
    pub label: String,
    pub aliases: Vec<String>,
    pub detail: String,
    /// Whether the row is one of the program's own entries.
    pub builtin: bool,
    /// The target it opens now: the override, or the program's own.
    pub action: Option<Action>,
    /// Whether its target differs from the program's own (built-in rows only).
    pub overridden: bool,
    /// Whether the box offers it.
    pub enabled: bool,
}

/// A group's whole table, built-in entries first, in table order, then the added ones.
pub fn rows(settings: &SearchSettings, group: Group) -> Vec<Row> {
    let mut rows: Vec<Row> = Vec::new();
    for label in group.builtin_labels() {
        let key = group.key_of(label).unwrap_or(label);
        let default = group.builtin_action(label);
        let over = override_of(settings, group, key);
        rows.push(Row {
            key: key.to_string(),
            label: label.to_string(),
            aliases: Vec::new(),
            detail: String::new(),
            builtin: true,
            action: over.cloned().or(default),
            overridden: over.is_some(),
            enabled: !group.hidden(settings).iter().any(|h| h == key),
        });
    }
    for entry in settings.extras.iter().filter(|e| e.group == group) {
        rows.push(Row {
            key: entry.key().to_string(),
            label: entry.label.clone(),
            aliases: entry.aliases.clone(),
            detail: entry.detail.clone(),
            builtin: false,
            action: Some(entry.action.clone()),
            overridden: false,
            enabled: !group.hidden(settings).iter().any(|h| h == entry.key()),
        });
    }
    rows
}

/// The target the user gave a built-in entry (`key` is its id), when it differs from the program's
/// own.
pub fn override_of<'a>(
    settings: &'a SearchSettings,
    group: Group,
    key: &str,
) -> Option<&'a Action> {
    group
        .overridden(settings)
        .iter()
        .find(|o| o.group == group && o.key.eq_ignore_ascii_case(key))
        .map(|o| &o.action)
}

/// The target a built-in entry opens now: the override, else the program's own.
pub fn action_of(settings: &SearchSettings, group: Group, key: &str) -> Option<Action> {
    override_of(settings, group, key).cloned().or_else(|| {
        group
            .label_of_key(key)
            .and_then(|label| group.builtin_action(label))
    })
}

/// Points a built-in entry somewhere else (`Some`), or back at the program's own target
/// (`None`). A target equal to the program's own is the same as none.
pub fn set_override(
    settings: &mut SearchSettings,
    group: Group,
    key: &str,
    action: Option<Action>,
) -> Result<(), String> {
    let Some(label) = group.label_of_key(key) else {
        return Err(crate::i18n::format(
            "{0}：这条不是内置条目",
            &[key.to_string()],
        ));
    };
    let action = match action {
        Some(action) if group.builtin_action(label).as_ref() != Some(&action) => action,
        _ => {
            drop_override(settings, group, key);
            return Ok(());
        }
    };
    action.check()?;
    drop_override(settings, group, key);
    group.overridden_mut(settings).push(Override {
        group,
        key: key.to_string(),
        action,
    });
    Ok(())
}

fn drop_override(settings: &mut SearchSettings, group: Group, key: &str) {
    group
        .overridden_mut(settings)
        .retain(|o| !(o.group == group && o.key.eq_ignore_ascii_case(key)));
}

/// Saves an added entry, new or edited: the id (assigned for a new one), and the entry as it will
/// be searched. `draft.id` empty means a new entry.
pub fn save_entry(settings: &mut SearchSettings, draft: Entry) -> Result<String, String> {
    let group = draft.group;
    let label = draft.label.trim();
    if label.is_empty() {
        return Err(crate::i18n::text("名字不能为空").to_string());
    }
    // A name is taken once, by whichever table holds it: two rows reading the same name in the
    // results are a choice the user cannot make, even when one is a built-in of the other group.
    if Group::Setting.is_builtin(label) || Group::Command.is_builtin(label) {
        return Err(crate::i18n::format(
            "{0}：这个名字和内置条目重名了，换一个",
            &[label.to_string()],
        ));
    }
    // An added entry is identified by its group *and* its id: ids are handed out per group, so the
    // Static Table's first entry and the Commands' first one are both `e1`, and comparing the id
    // alone would take one for the other — which is how a rename could sneak a second row of the
    // same name in.
    let taken = settings.extras.iter().any(|e| {
        !(e.group == group && e.id.eq_ignore_ascii_case(&draft.id))
            && e.label.eq_ignore_ascii_case(label)
    });
    if taken {
        return Err(crate::i18n::format(
            "{0}：已经有一条同名的自建条目了",
            &[label.to_string()],
        ));
    }
    draft.action.check()?;
    let mut aliases: Vec<String> = Vec::new();
    for alias in &draft.aliases {
        let alias = alias.trim();
        if alias.is_empty() || alias.eq_ignore_ascii_case(label) {
            continue;
        }
        if group.is_builtin(alias) || builtin_alias(alias) {
            return Err(crate::i18n::format(
                "{0}：这个别名和内置条目重名了",
                &[alias.to_string()],
            ));
        }
        if !aliases.iter().any(|a| a.eq_ignore_ascii_case(alias)) {
            aliases.push(alias.to_string());
        }
    }
    let id = if draft.id.trim().is_empty() {
        next_id(settings, group)
    } else {
        draft.id.trim().to_string()
    };
    let entry = Entry {
        id: id.clone(),
        group,
        label: label.to_string(),
        aliases,
        detail: draft.detail.trim().to_string(),
        icon: draft.icon.trim().to_string(),
        action: draft.action,
    };
    match settings
        .extras
        .iter_mut()
        .find(|e| e.group == group && e.key() == id)
    {
        Some(existing) => *existing = entry,
        None => settings.extras.push(entry),
    }
    Ok(id)
}

/// Whether another row already reads this name — a built-in entry of either table, or another
/// added entry. `save_entry` refuses to create such a pair; a settings file written before it did
/// may hold one, and the box then shows the built-in row and keeps the added one out of its
/// results (it stays in the table, where it can be renamed or deleted).
pub fn name_is_taken_elsewhere(settings: &SearchSettings, entry: &Entry) -> bool {
    Group::Setting.is_builtin(&entry.label)
        || Group::Command.is_builtin(&entry.label)
        || settings.extras.iter().any(|e| {
            // By group and key: `e1` exists in both groups, so the key alone is not an identity.
            !(e.group == entry.group && e.key() == entry.key())
                && e.label.eq_ignore_ascii_case(&entry.label)
        })
}

/// Whether any of the program's own tables already answers to `alias`.
fn builtin_alias(alias: &str) -> bool {
    crate::system_search::ENTRIES
        .iter()
        .flat_map(|e| e.aliases.iter())
        .chain(
            crate::commands::COMMANDS
                .iter()
                .flat_map(|c| c.aliases.iter()),
        )
        .any(|a| a.eq_ignore_ascii_case(alias))
}

fn next_id(settings: &SearchSettings, group: Group) -> String {
    let mut n = 1;
    loop {
        let id = format!("e{n}");
        if !settings
            .extras
            .iter()
            .any(|e| e.group == group && e.key() == id)
        {
            return id;
        }
        n += 1;
    }
}

/// Removes an added entry. Returns whether there was one.
pub fn delete_entry(settings: &mut SearchSettings, group: Group, key: &str) -> bool {
    let before = settings.extras.len();
    settings
        .extras
        .retain(|e| !(e.group == group && e.key() == key));
    if settings.extras.len() != before {
        // The switch was written against the entry's key: it goes with the entry.
        Group::hidden_mut(group, settings).retain(|h| !h.eq_ignore_ascii_case(key));
    }
    settings.extras.len() != before
}

/// A group's table as it stands.
pub fn state(settings: &SearchSettings, group: Group) -> GroupState {
    GroupState {
        on: group.on(settings),
        hidden: group.hidden(settings).clone(),
        overrides: group
            .overridden(settings)
            .iter()
            .filter(|o| o.group == group)
            .cloned()
            .collect(),
        extras: settings
            .extras
            .iter()
            .filter(|e| e.group == group)
            .cloned()
            .collect(),
    }
}

/// Puts a whole table back: the switches, the overrides and the added entries of one group.
pub fn apply(settings: &mut SearchSettings, group: Group, state: &GroupState) {
    group.set_on(settings, state.on);
    *group.hidden_mut(settings) = state.hidden.clone();
    group.overridden_mut(settings).retain(|o| o.group != group);
    group
        .overridden_mut(settings)
        .extend(state.overrides.iter().cloned());
    settings.extras.retain(|e| e.group != group);
    settings.extras.extend(state.extras.iter().cloned());
}

/// Keeps the group's table as it is now, as the one step 「撤回」 goes back to. Each change calls
/// this first; the previous step is replaced.
pub fn snapshot(settings: &mut SearchSettings, group: Group) {
    let state = state(settings, group);
    remember(settings, group, state);
}

/// Keeps `state` as the group's step back — for a change already made on a copy of the settings.
pub fn remember(settings: &mut SearchSettings, group: Group, state: GroupState) {
    settings.undo.retain(|u| u.group != group);
    settings.undo.push(Undo { group, state });
}

/// Switches one row of a group on or off. `key` is the row's key either way: a built-in entry's id
/// or an added entry's own key.
pub fn set_row_enabled(settings: &mut SearchSettings, group: Group, key: &str, on: bool) {
    let known = group.is_builtin_key(key)
        || settings
            .extras
            .iter()
            .any(|e| e.group == group && e.key() == key);
    if !known {
        return;
    }
    let hidden = group.hidden_mut(settings);
    let pos = hidden.iter().position(|h| h.eq_ignore_ascii_case(key));
    match (on, pos) {
        (false, None) => hidden.push(key.to_string()),
        (true, Some(i)) => {
            hidden.remove(i);
        }
        _ => {}
    }
}

/// Rewrites switches and overrides saved against a label onto the entry's key, for a file written
/// before the tables carried ids. Returns whether anything moved (and the steps back had to go:
/// they hold the old form).
pub fn migrate(search: &mut SearchSettings) -> bool {
    let mut moved = false;
    for group in [Group::Setting, Group::Command] {
        // What each old value becomes: a built-in label → its id, an added entry's label → its key.
        let extras: Vec<(String, String)> = search
            .extras
            .iter()
            .filter(|e| e.group == group)
            .map(|e| (e.label.clone(), e.key().to_string()))
            .collect();
        let convert = |value: &str| -> Option<String> {
            if group.is_builtin_key(value) {
                return None;
            }
            if let Some(key) = group.key_of(value) {
                return Some(key.to_string());
            }
            extras
                .iter()
                .find(|(label, _)| label.eq_ignore_ascii_case(value))
                .map(|(_, key)| key.clone())
        };
        for value in group.hidden_mut(search).iter_mut() {
            if let Some(key) = convert(value) {
                *value = key;
                moved = true;
            }
        }
        for over in Group::Setting
            .overridden_mut(search)
            .iter_mut()
            .filter(|o| o.group == group)
        {
            if let Some(key) = convert(&over.key) {
                over.key = key;
                moved = true;
            }
        }
    }
    if moved {
        search.undo.clear();
    }
    moved
}

/// Whether 「撤回」 has anything to go back to.
pub fn can_undo(settings: &SearchSettings, group: Group) -> bool {
    settings.undo.iter().any(|u| u.group == group)
}

/// Goes back one step. Returns whether it did.
pub fn undo(settings: &mut SearchSettings, group: Group) -> bool {
    let Some(pos) = settings.undo.iter().position(|u| u.group == group) else {
        return false;
    };
    let step = settings.undo.remove(pos);
    apply(settings, group, &step.state);
    true
}

/// 「还原」: the group back to what the program ships — every built-in entry on and pointing at
/// its own target, no added entries.
pub fn reset(settings: &mut SearchSettings, group: Group) {
    apply(
        settings,
        group,
        &GroupState {
            on: true,
            hidden: Vec::new(),
            overrides: Vec::new(),
            extras: Vec::new(),
        },
    );
}

/// A row an added entry answers: which entry, how well, and the characters to highlight.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    pub index: usize,
    pub score: u32,
    pub marks: Vec<Range<usize>>,
}

/// The added entries of `group` that `query` finds, best first, at most `limit`. Same rules as
/// the built-in tables: a loose match (letters in order with gaps) lists nothing.
pub fn search(entries: &[Entry], group: Group, query: &str, limit: usize) -> Vec<Hit> {
    let query = query.trim();
    if query.is_empty() || limit == 0 {
        return Vec::new();
    }
    let mut hits: Vec<Hit> = Vec::new();
    for (index, entry) in entries.iter().enumerate() {
        if entry.group != group {
            continue;
        }
        let mut best: Option<(u32, Vec<Range<usize>>)> = None;
        for (name, shown) in std::iter::once((entry.label.as_str(), true))
            .chain(entry.aliases.iter().map(|a| (a.as_str(), false)))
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
    hits.sort_by(|a, b| b.score.cmp(&a.score).then(a.index.cmp(&b.index)));
    hits.truncate(limit);
    hits
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(group: Group, label: &str, action: Action) -> Entry {
        Entry {
            id: String::new(),
            group,
            label: label.to_string(),
            aliases: vec!["zhishiku".to_string()],
            detail: "公司知识库".to_string(),
            icon: String::new(),
            action,
        }
    }

    fn web(url: &str) -> Action {
        Action::Web {
            url: url.to_string(),
        }
    }

    /// Added entries are found in their own group only, and a loose match lists nothing.
    #[test]
    fn extras_are_searched_in_their_group() {
        let entries = vec![
            entry(
                Group::Command,
                "打开知识库",
                web("https://wiki.example/?q={query}"),
            ),
            entry(
                Group::Setting,
                "公司网络",
                Action::Uri {
                    uri: "ms-settings:network".to_string(),
                },
            ),
        ];
        let hits = search(&entries, Group::Command, "zhishiku", 5);
        assert_eq!(hits.len(), 1);
        assert_eq!(hits[0].index, 0);
        assert!(
            hits[0].marks.is_empty(),
            "the alias matched, the label is not marked"
        );
        assert_eq!(search(&entries, Group::Setting, "知识", 5).len(), 0);
        assert_eq!(search(&entries, Group::Setting, "gs", 5).len(), 1);
        assert!(search(&entries, Group::Command, "zzzz", 5).is_empty());
    }

    /// A saved entry is trimmed, given an id, and searchable at once; editing it again keeps its
    /// id and does not duplicate it.
    #[test]
    fn saving_an_entry_keeps_its_id() {
        let mut settings = SearchSettings::default();
        let id = save_entry(
            &mut settings,
            Entry {
                detail: "  说明  ".to_string(),
                ..entry(
                    Group::Command,
                    " 打开周报 ",
                    web("https://example.com/?q={query}"),
                )
            },
        )
        .expect("a valid entry");
        assert_eq!(settings.extras.len(), 1);
        assert_eq!(settings.extras[0].label, "打开周报");
        assert_eq!(settings.extras[0].detail, "说明");
        assert_eq!(settings.extras[0].id, id);

        let again = save_entry(
            &mut settings,
            Entry {
                id: id.clone(),
                ..entry(
                    Group::Command,
                    "打开周报",
                    web("https://example.com/2?q={query}"),
                )
            },
        )
        .expect("an edit");
        assert_eq!(again, id);
        assert_eq!(settings.extras.len(), 1, "edited, not added");
        assert_eq!(
            settings.extras[0].action,
            web("https://example.com/2?q={query}")
        );
    }

    /// What a saved entry may not be: no name, a name the program already uses, a target the
    /// shell cannot open, or an alias that belongs to a built-in entry.
    #[test]
    fn a_bad_entry_says_why() {
        let mut settings = SearchSettings::default();
        let empty = save_entry(
            &mut settings,
            entry(Group::Command, "   ", web("https://a.example/?q={query}")),
        )
        .expect_err("no name");
        assert!(empty.contains("名字不能为空"), "{empty}");

        let builtin = save_entry(
            &mut settings,
            entry(
                Group::Command,
                "打开设置",
                web("https://a.example/?q={query}"),
            ),
        )
        .expect_err("a built-in name");
        assert!(builtin.contains("内置条目"), "{builtin}");

        let bare = save_entry(
            &mut settings,
            entry(
                Group::Command,
                "跑个命令",
                Action::Run {
                    file: "cmd".to_string(),
                    args: vec![],
                },
            ),
        )
        .expect_err("a bare command");
        assert!(bare.contains("完整路径"), "{bare}");

        let alias = save_entry(
            &mut settings,
            Entry {
                aliases: vec!["wiki".to_string()],
                ..entry(
                    Group::Command,
                    "我的维基",
                    web("https://a.example/?q={query}"),
                )
            },
        )
        .expect_err("a built-in alias");
        assert!(alias.contains("别名"), "{alias}");

        assert!(settings.extras.is_empty(), "nothing was saved");
    }

    /// A name is taken across both tables: a command called 显示设置 would put a second row of
    /// that name in the results beside the settings table's own.
    #[test]
    fn a_name_another_group_ships_is_refused() {
        let mut settings = SearchSettings::default();
        let err = save_entry(
            &mut settings,
            entry(
                Group::Command,
                "显示设置",
                web("https://a.example/?q={query}"),
            ),
        )
        .expect_err("the settings table already ships that name");
        assert!(err.contains("内置条目"), "{err}");
        assert!(settings.extras.is_empty());

        // Two added entries may not share a name either, whichever group they are in.
        save_entry(
            &mut settings,
            entry(
                Group::Setting,
                "公司网络",
                Action::Uri {
                    uri: "ms-settings:network".to_string(),
                },
            ),
        )
        .expect("a new name");
        let err = save_entry(
            &mut settings,
            entry(
                Group::Command,
                "公司网络",
                web("https://a.example/?q={query}"),
            ),
        )
        .expect_err("the added one holds that name");
        assert!(err.contains("同名"), "{err}");
    }

    /// Ids are handed out per group, so `e1` exists in both tables: a name check that compares the
    /// id alone takes one group's `e1` for the other's, and a rename then slips a second row of
    /// one name in.
    #[test]
    fn ids_collide_across_groups_and_the_checks_still_tell_them_apart() {
        let mut settings = SearchSettings::default();
        save_entry(
            &mut settings,
            entry(
                Group::Setting,
                "公司网络",
                Action::Uri {
                    uri: "ms-settings:network".to_string(),
                },
            ),
        )
        .expect("the first entry of the settings table");
        save_entry(
            &mut settings,
            entry(
                Group::Command,
                "公司网络",
                web("https://a.example/?q={query}"),
            ),
        )
        .expect_err("the same name, in the other group");
        assert_eq!(settings.extras.len(), 1);

        // The other group's first entry has its own id, and its own name is free…
        let id = save_entry(
            &mut settings,
            entry(
                Group::Command,
                "查资料",
                web("https://b.example/?q={query}"),
            ),
        )
        .expect("a name of its own in the commands table");
        assert_eq!(id, "e1", "ids are per group");

        // …but renaming it to the settings entry's name is refused, even though both are `e1`.
        let err = save_entry(
            &mut settings,
            Entry {
                id,
                ..entry(
                    Group::Command,
                    "公司网络",
                    web("https://b.example/?q={query}"),
                )
            },
        )
        .expect_err("the other group's e1 holds that name");
        assert!(err.contains("同名"), "{err}");

        // And the box keeps one row of that name even if such a pair is already in the file.
        let mut clashing = settings.clone();
        clashing
            .extras
            .iter_mut()
            .find(|e| e.group == Group::Command)
            .unwrap()
            .label = "公司网络".to_string();
        let command = clashing
            .extras
            .iter()
            .find(|e| e.group == Group::Command)
            .unwrap();
        assert!(name_is_taken_elsewhere(&clashing, command));
    }

    /// A file written before names were checked holds both the built-in row and an added one of
    /// the same name: the box shows the built-in one and leaves the added one out, without
    /// touching what the user saved.
    #[test]
    fn a_duplicate_name_saved_earlier_keeps_the_builtin_row() {
        let mut settings = SearchSettings::default();
        settings.extras.push(Entry {
            id: "e9".to_string(),
            ..entry(
                Group::Command,
                "显示设置",
                web("https://a.example/?q={query}"),
            )
        });
        let added = &settings.extras[0];
        assert!(name_is_taken_elsewhere(&settings, added));
        assert!(
            !name_is_taken_elsewhere(
                &settings,
                &entry(
                    Group::Command,
                    "自己的一条",
                    web("https://a.example/?q={query}")
                )
            ),
            "a name of its own is free"
        );
        // The row is still in the table, where it can be renamed or deleted.
        assert_eq!(settings.extras.len(), 1);
    }

    /// A built-in target can be pointed elsewhere, and back again; anything the shell cannot open
    /// is refused.
    #[test]
    fn a_builtin_target_can_be_overridden() {
        let mut settings = SearchSettings::default();
        let key = Group::Setting.key_of("声音").expect("the built-in row");
        assert_eq!(
            action_of(&settings, Group::Setting, key),
            Some(Action::Run {
                file: "mmsys.cpl".to_string(),
                args: vec![],
            })
        );
        set_override(
            &mut settings,
            Group::Setting,
            key,
            Some(Action::Run {
                file: r"C:\Windows\System32\mmsys.cpl".to_string(),
                args: vec![],
            }),
        )
        .expect("a full path");
        assert!(override_of(&settings, Group::Setting, key).is_some());
        assert_eq!(
            action_of(&settings, Group::Setting, key),
            Some(Action::Run {
                file: r"C:\Windows\System32\mmsys.cpl".to_string(),
                args: vec![],
            })
        );

        let bad = set_override(
            &mut settings,
            Group::Setting,
            key,
            Some(Action::Run {
                file: "cmd.exe".to_string(),
                args: vec![],
            }),
        );
        assert!(bad.is_err(), "a bare command is refused");
        assert!(
            override_of(&settings, Group::Setting, key).is_some(),
            "the refused one did not replace the good one"
        );

        set_override(&mut settings, Group::Setting, key, None).expect("back to default");
        assert!(override_of(&settings, Group::Setting, key).is_none());

        let not_builtin = set_override(
            &mut settings,
            Group::Setting,
            "自己编的",
            Some(web("https://a.example/?q={query}")),
        );
        assert!(not_builtin.is_err());
    }

    /// 「还原」 empties both the switches and the added entries of one group and leaves the other
    /// alone.
    #[test]
    fn reset_puts_the_group_back() {
        let mut settings = SearchSettings::default();
        settings.hidden_settings.push("display".to_string());
        settings.extras.push(entry(
            Group::Setting,
            "公司网络",
            Action::Uri {
                uri: "ms-settings:network".to_string(),
            },
        ));
        settings.extras.push(entry(
            Group::Command,
            "打开知识库",
            web("https://wiki.example/?q={query}"),
        ));
        set_override(
            &mut settings,
            Group::Setting,
            Group::Setting.key_of("声音").unwrap(),
            Some(Action::Uri {
                uri: "ms-settings:sound".to_string(),
            }),
        )
        .expect("an override");
        settings.system_settings = false;

        reset(&mut settings, Group::Setting);
        assert!(settings.system_settings, "the group is on again");
        assert!(settings.hidden_settings.is_empty());
        assert!(override_of(&settings, Group::Setting, "mmsys").is_none());
        assert_eq!(settings.extras.len(), 1, "the command entry stays");
        assert_eq!(settings.extras[0].label, "打开知识库");

        reset(&mut settings, Group::Command);
        assert!(settings.extras.is_empty());
    }

    /// 「撤回」 goes back exactly one step, and only where there was a change.
    #[test]
    fn undo_goes_back_one_step() {
        let mut settings = SearchSettings::default();
        assert!(!can_undo(&settings, Group::Setting));
        assert!(!undo(&mut settings, Group::Setting));

        snapshot(&mut settings, Group::Setting);
        settings.hidden_settings.push("显示设置".to_string());
        assert!(can_undo(&settings, Group::Setting));
        assert!(undo(&mut settings, Group::Setting));
        assert!(settings.hidden_settings.is_empty());
        assert!(!can_undo(&settings, Group::Setting), "one step only");

        // A second change replaces the step, so one 撤回 still undoes the last one.
        snapshot(&mut settings, Group::Setting);
        reset(&mut settings, Group::Setting);
        settings.hidden_settings.push("声音".to_string());
        snapshot(&mut settings, Group::Setting);
        settings.hidden_settings.push("显示设置".to_string());
        assert!(undo(&mut settings, Group::Setting));
        assert_eq!(settings.hidden_settings, vec!["声音".to_string()]);

        // The groups keep their own step.
        snapshot(&mut settings, Group::Command);
        reset(&mut settings, Group::Command);
        assert!(undo(&mut settings, Group::Command));
        assert!(!can_undo(&settings, Group::Setting));
    }

    /// The table 设置 draws: built-ins in table order, then the added ones, each with the target
    /// it will open.
    #[test]
    fn the_table_lists_both_kinds() {
        let mut settings = SearchSettings::default();
        settings
            .hidden_commands
            .push(Group::Command.key_of("Google 搜索").unwrap().to_string());
        settings.extras.push(entry(
            Group::Command,
            "打开知识库",
            web("https://wiki.example/?q={query}"),
        ));
        let rows = rows(&settings, Group::Command);
        assert_eq!(rows.len(), crate::commands::COMMANDS.len() + 1);
        assert!(rows[0].builtin);
        assert!(!rows[0].overridden);
        let google = rows.iter().find(|r| r.label == "Google 搜索").unwrap();
        assert!(!google.enabled, "switched off");
        let added = rows.last().unwrap();
        assert!(!added.builtin);
        assert_eq!(added.label, "打开知识库");
        assert!(added.enabled);

        // A deleted entry is gone, and its switch with it.
        settings.hidden_commands.push(added.key.clone());
        assert!(delete_entry(&mut settings, Group::Command, &added.key));
        assert!(!settings.hidden_commands.contains(&added.key));
    }

    /// A row shows the built-in's label raw: the tables are compiled in, `rows()` hands their
    /// labels out untranslated, `ui/settings.html` prints `r.label` straight into the row, and
    /// search matches the label raw too. (Switches and overrides name the id, not the label.)
    /// This test pins that: it fails if a label ever starts going through `i18n::text`.
    #[test]
    fn builtin_labels_are_never_translated() {
        for group in [Group::Setting, Group::Command] {
            let listed: Vec<String> = rows(&SearchSettings::default(), group)
                .into_iter()
                .filter(|r| r.builtin)
                .map(|r| r.label)
                .collect();
            assert_eq!(listed, group.builtin_labels(), "{group:?}");
        }

        // The one label the catalogs happen to contain: English has 剪贴板 → Clipboard. Nothing
        // translates it today, so the row still reads 剪贴板 and its override still matches; wrap
        // a label in `i18n::text` and this entry — alone — would stop answering to its setting.
        assert_eq!(
            crate::i18n::text_in(crate::i18n::Language::English, "剪贴板"),
            "Clipboard"
        );
        let row = rows(&SearchSettings::default(), Group::Setting)
            .into_iter()
            .find(|r| r.label == "剪贴板")
            .expect("the built-in row");
        assert_eq!(row.label, "剪贴板", "shown raw, not as Clipboard");
    }

    /// Neither table ships two entries under one id: the key is what a switch and an override name, so
    /// a duplicate would make one row answer for the other.
    #[test]
    fn every_builtin_entry_has_its_own_key() {
        for group in [Group::Setting, Group::Command] {
            let labels = group.builtin_labels();
            let keys: Vec<&str> = labels
                .iter()
                .map(|label| group.key_of(label).expect("every built-in row has a key"))
                .collect();
            let mut sorted = keys.clone();
            sorted.sort_unstable();
            sorted.dedup();
            assert_eq!(sorted.len(), keys.len(), "{group:?} repeats a key");
            for (label, key) in labels.iter().zip(keys) {
                assert!(!key.is_empty(), "{label} has an empty key");
                assert_eq!(
                    group.label_of_key(key),
                    Some(*label),
                    "{key} must lead back to its label"
                );
                assert!(
                    !key.eq_ignore_ascii_case(label),
                    "{label}: the key is its label"
                );
            }
        }
    }

    /// An override is written under the entry's key, so a label reworded in a later version — the
    /// very thing that used to drop the user's target — cannot lose it. The row still shows the
    /// label the table carries.
    #[test]
    fn an_override_is_saved_by_key_not_label() {
        let mut settings = SearchSettings::default();
        let target = Action::Run {
            file: r"C:\Windows\notepad.exe".to_string(),
            args: Vec::new(),
        };
        let key = Group::Setting.key_of("声音设置").expect("the built-in row");
        set_override(&mut settings, Group::Setting, key, Some(target.clone()))
            .expect("a target for a built-in row");
        assert_eq!(settings.overrides[0].key, key);
        assert_eq!(override_of(&settings, Group::Setting, key), Some(&target));

        let row = rows(&settings, Group::Setting)
            .into_iter()
            .find(|r| r.label == "声音设置")
            .expect("the built-in row");
        assert_eq!(row.key, key);
        assert!(row.builtin && row.overridden);
        assert_eq!(row.action, Some(target));

        // Back to the program's own target, by the same key.
        set_override(&mut settings, Group::Setting, key, None).expect("back to the default");
        assert!(settings.overrides.is_empty());
    }

    /// The target an added row opens is not the built-in side's business: an unknown key is
    /// refused rather than silently saved.
    #[test]
    fn an_override_for_a_row_that_is_not_builtin_is_refused() {
        let mut settings = SearchSettings::default();
        let err = set_override(
            &mut settings,
            Group::Setting,
            "声音设置", // a label, not a key
            Some(Action::Settings),
        )
        .unwrap_err();
        assert!(err.contains("声音设置"), "{err}");
        assert!(settings.overrides.is_empty());
    }

    /// A file written before the tables carried ids holds labels in `hiddenSettings` and
    /// `overrides`: loading it moves both onto the keys, so nothing the user switched off or
    /// pointed elsewhere comes back on.
    #[test]
    fn switches_and_overrides_saved_by_label_move_to_their_keys() {
        let mut settings: SearchSettings = serde_json::from_value(serde_json::json!({
            "systemSettings": true,
            "hiddenSettings": ["声音设置", "e1"],
            "overrides": [
                { "group": "setting", "label": "显示设置", "action": { "kind": "settings" } }
            ],
        }))
        .expect("a settings block as an older version wrote it");
        settings.extras.push(Entry {
            id: "e1".to_string(),
            ..entry(Group::Setting, "公司网络", Action::Settings)
        });
        settings.undo.push(Undo {
            group: Group::Setting,
            state: state(&settings, Group::Setting),
        });

        assert!(migrate(&mut settings));
        assert_eq!(
            settings.hidden_settings,
            vec![
                Group::Setting.key_of("声音设置").unwrap().to_string(),
                "e1".to_string()
            ]
        );
        // The serde alias reads `label`, the value moves to the key.
        assert_eq!(
            settings.overrides[0].key,
            Group::Setting.key_of("显示设置").unwrap()
        );
        assert!(
            settings.undo.is_empty(),
            "a step back holds the old form: it cannot be replayed"
        );

        // Running it again changes nothing: keys are keys.
        assert!(!migrate(&mut settings));
        assert!(
            !rows(&settings, Group::Setting)
                .iter()
                .find(|r| r.label == "声音设置")
                .unwrap()
                .enabled
        );
        assert_eq!(
            override_of(
                &settings,
                Group::Setting,
                Group::Setting.key_of("显示设置").unwrap()
            ),
            Some(&Action::Settings)
        );
    }

    /// A switch the user put on an added entry by its label (the only thing an older file had)
    /// follows the entry to its key, so it stays off.
    #[test]
    fn an_added_entry_switch_follows_the_label_to_its_key() {
        let mut settings = SearchSettings::default();
        settings.extras.push(Entry {
            id: "e3".to_string(),
            ..entry(
                Group::Command,
                "打开知识库",
                web("https://wiki.example/?q={query}"),
            )
        });
        settings.hidden_commands.push("打开知识库".to_string());
        assert!(migrate(&mut settings));
        assert_eq!(settings.hidden_commands, vec!["e3".to_string()]);
    }

    /// An entry saved before ids existed is keyed by its label; editing it keeps that key, so the
    /// user does not end up with the same entry twice, and deleting by the key still works.
    #[test]
    fn an_entry_saved_before_ids_keeps_its_place() {
        let mut settings = SearchSettings::default();
        settings.extras.push(Entry {
            id: String::new(),
            ..entry(
                Group::Command,
                "测试条目",
                web("https://a.example/?q={query}"),
            )
        });
        let key = settings.extras[0].key().to_string();
        assert_eq!(key, "测试条目", "a label stands in for a missing id");

        let id = save_entry(
            &mut settings,
            Entry {
                id: key.clone(),
                ..entry(
                    Group::Command,
                    "改过的条目",
                    web("https://b.example/?q={query}"),
                )
            },
        )
        .expect("a rename");
        assert_eq!(settings.extras.len(), 1, "edited, not added");
        assert_eq!(
            id, "测试条目",
            "the key stays the one the settings file holds"
        );
        assert_eq!(settings.extras[0].label, "改过的条目");
        assert_eq!(settings.extras[0].key(), "测试条目");
        assert!(delete_entry(&mut settings, Group::Command, "测试条目"));
        assert!(settings.extras.is_empty());
    }
}
