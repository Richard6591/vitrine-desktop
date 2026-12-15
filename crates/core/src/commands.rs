//! Commands the search box offers beside programs and settings pages: a web search for the
//! box's text, and a few of Vitrine's own.
//!
//! Each entry is a fixed line of the table below, matched with the same name matcher as files:
//! 「百度」 finds 百度一下 by prefix and 「bd」 by pinyin. The box's text fills `{query}`, then goes
//! to the address as it is typed (no escaping is ever done twice: [`fill`] escapes once).
//!
//! The table is static and loaded once, like the settings one: a search stays a pass over short
//! strings, and nothing is opened until a row is chosen. Its labels are Simplified Chinese, the
//! same as the settings table's.

use crate::matcher;

/// What a command does once chosen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// A web page with the box's text in place of `{query}`.
    Web { url: &'static str },
    /// Vitrine's own settings window.
    OpenSettings,
    /// This computer's address, put on the clipboard: the one thing the box knows and cannot
    /// search for.
    CopyIp,
}

/// One command the box can offer.
pub struct Command {
    /// What the row is known by when its switch is saved: never the label, which a later version
    /// may reword (the switch would drop on upgrade).
    pub id: &'static str,
    /// The name the row shows.
    pub label: &'static str,
    /// What else finds it: the English words people type.
    pub aliases: &'static [&'static str],
    /// The line under the name.
    pub detail: &'static str,
    /// A Segoe MDL2 Assets character drawn in the row's icon column.
    pub glyph: &'static str,
    pub action: Action,
}

/// Every command the search box knows, most looked for first (the order settles equal matches).
pub static COMMANDS: &[Command] = &[
    Command {
        id: "bai",
        label: "百度一下",
        aliases: &["baidu", "search"],
        detail: "用百度搜索",
        glyph: "\u{E774}",
        action: Action::Web {
            url: "https://www.baidu.com/s?wd={query}",
        },
    },
    Command {
        id: "bing",
        label: "必应搜索",
        aliases: &["bing", "search"],
        detail: "用必应搜索",
        glyph: "\u{E774}",
        action: Action::Web {
            url: "https://www.bing.com/search?q={query}",
        },
    },
    Command {
        id: "google",
        label: "Google 搜索",
        aliases: &["google", "gg"],
        detail: "用 Google 搜索",
        glyph: "\u{E774}",
        action: Action::Web {
            url: "https://www.google.com/search?q={query}",
        },
    },
    Command {
        id: "github",
        label: "GitHub 搜索",
        aliases: &["github", "gh", "code"],
        detail: "在 GitHub 上搜代码和仓库",
        glyph: "\u{E774}",
        action: Action::Web {
            url: "https://github.com/search?q={query}",
        },
    },
    Command {
        id: "wikipedia",
        label: "维基百科",
        aliases: &["wiki", "wikipedia"],
        detail: "在维基百科上查条目",
        glyph: "\u{E774}",
        action: Action::Web {
            url: "https://zh.wikipedia.org/w/index.php?search={query}",
        },
    },
    Command {
        id: "zhihu",
        label: "知乎搜索",
        aliases: &["zhihu", "question"],
        detail: "在知乎上搜问题和回答",
        glyph: "\u{E774}",
        action: Action::Web {
            url: "https://www.zhihu.com/search?type=content&q={query}",
        },
    },
    Command {
        id: "settings",
        label: "打开设置",
        aliases: &["settings", "set", "options"],
        detail: "打开 Vitrine 的设置窗口",
        glyph: "\u{E713}",
        action: Action::OpenSettings,
    },
    Command {
        id: "ip",
        label: "复制本机 IP",
        aliases: &["ip", "ipaddress", "myip", "ipv4", "本机ip", "本地ip"],
        detail: "把这块网卡的地址放进剪贴板",
        glyph: "\u{E8C8}",
        action: Action::CopyIp,
    },
];

/// A row the box offers: which command, how well its name matched, and the characters of that
/// name to highlight (empty when the match was in an alias, which the row does not show).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Hit {
    pub index: usize,
    pub score: u32,
    pub marks: Vec<std::ops::Range<usize>>,
}

impl Hit {
    pub fn command(&self) -> &'static Command {
        &COMMANDS[self.index]
    }
}

/// The commands `query` finds, best match first, at most `limit`, leaving out the ones in
/// `hidden` (their ids, as the settings page writes them).
pub fn search(query: &str, hidden: &[String], limit: usize) -> Vec<Hit> {
    let query = query.trim();
    if query.is_empty() || limit == 0 {
        return Vec::new();
    }
    let mut hits: Vec<Hit> = Vec::new();
    for (index, command) in COMMANDS.iter().enumerate() {
        if hidden.iter().any(|h| h == command.id) {
            continue;
        }
        // The best of the label and the aliases; the label's own match is the one highlighted.
        let mut best: Option<(u32, Vec<std::ops::Range<usize>>)> = None;
        for (name, shown) in std::iter::once((command.label, true))
            .chain(command.aliases.iter().map(|alias| (*alias, false)))
        {
            let Some(m) = matcher::match_name(name, query) else {
                continue;
            };
            // 「bdd」 reaching 百度一下 through its pinyin is not an answer: two letters would
            // list the whole table otherwise.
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
    // The table's order settles equal matches: what people use most comes first.
    hits.sort_by(|a, b| b.score.cmp(&a.score).then(a.index.cmp(&b.index)));
    hits.truncate(limit);
    hits
}

/// `url` with `{query}` replaced by `query` as an address component. What the box's text already
/// spells as an escape stays as it is; everything else is escaped once.
pub fn fill(url: &str, query: &str) -> String {
    url.replace("{query}", &escape(query))
}

/// Percent-escapes `text` for the query part of an address: every byte outside the unreserved
/// set and the ones a query may carry. A percent sign already followed by two hex digits is
/// kept: the user may have written the escape on purpose.
fn escape(text: &str) -> String {
    let mut out = String::with_capacity(text.len());
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if b == b'%' && i + 2 < bytes.len() && is_hex(bytes[i + 1]) && is_hex(bytes[i + 2]) {
            out.push('%');
        } else if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else if b == b' ' {
            out.push('+');
        } else {
            out.push_str(&format!("%{b:02X}"));
        }
        i += 1;
    }
    out
}

fn is_hex(b: u8) -> bool {
    b.is_ascii_hexdigit()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(query: &str) -> Vec<&'static str> {
        search(query, &[], 20)
            .iter()
            .map(|h| h.command().label)
            .collect()
    }

    /// A Chinese label answers to its pinyin initials, and Windows' English words to the alias.
    #[test]
    fn pinyin_and_aliases_find_a_command() {
        assert_eq!(names("bd").first(), Some(&"百度一下"));
        assert_eq!(names("baidu").first(), Some(&"百度一下"));
        assert_eq!(names("google").first(), Some(&"Google 搜索"));
        assert_eq!(names("设置").first(), Some(&"打开设置"));
    }

    /// A hidden command is not offered; the others still are.
    #[test]
    fn hidden_commands_are_left_out() {
        let hidden = vec!["bing".to_string()];
        let hits = search("搜索", &hidden, 10);
        assert!(hits.iter().all(|h| h.command().id != "bing"));
        assert!(!hits.is_empty());
    }

    /// The text fills `{query}` escaped once: spaces as '+', Chinese as UTF-8 escapes, and an
    /// escape the user wrote stays whole.
    #[test]
    fn the_query_is_escaped_once() {
        assert_eq!(
            fill("https://www.bing.com/search?q={query}", "rust 教程"),
            "https://www.bing.com/search?q=rust+%E6%95%99%E7%A8%8B"
        );
        assert_eq!(fill("x?q={query}", "50%25"), "x?q=50%25");
        assert_eq!(fill("x?q={query}", "a&b"), "x?q=a%26b");
    }

    /// A loose match (two letters reaching a long name through gaps) lists nothing.
    #[test]
    fn loose_matches_are_left_out() {
        assert!(names("zzzz").is_empty());
        assert!(search("", &[], 5).is_empty());
        assert!(search("baidu", &[], 0).is_empty());
    }
}
