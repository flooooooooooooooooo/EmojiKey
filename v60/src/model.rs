//! Search, skin tones, recents/favorites and the section model shown by the panel.

use crate::emoji_data::{Emoji, CATEGORY_NAMES, EMOJIS};

pub const MAX_RECENT: usize = 27;

/// Applies a skin tone (0 = default yellow, 1..=5 = light..dark) to an emoji that supports it.
pub fn with_tone(e: &Emoji, tone: u8) -> String {
    if tone == 0 || tone > 5 || !e.tone {
        return e.s.to_string();
    }
    let modifier = char::from_u32(0x1F3FA + tone as u32).unwrap();
    let mut chars = e.s.chars().filter(|&c| c != '\u{FE0F}');
    let mut out = String::new();
    if let Some(first) = chars.next() {
        out.push(first);
        out.push(modifier);
    }
    out.extend(chars);
    out
}

/// Strips skin-tone modifiers and variation selectors, for matching stored strings to entries.
fn base_form(s: &str) -> String {
    s.chars().filter(|&c| c != '\u{FE0F}' && !('\u{1F3FB}'..='\u{1F3FF}').contains(&c)).collect()
}

/// Finds the dataset entry for an emoji string (any skin tone).
pub fn find_index(s: &str) -> Option<usize> {
    let b = base_form(s);
    EMOJIS.iter().position(|e| base_form(e.s) == b)
}

fn words(s: &str) -> impl Iterator<Item = &str> {
    s.split(|c: char| !c.is_alphanumeric() && c != '+' && c != '-').filter(|w| !w.is_empty())
}

/// Every whitespace-separated term must prefix-match a word in the name or keywords.
/// Results are ranked: whole-name prefix, then name-word match, then keyword-only match.
pub fn search(query: &str, include: impl Fn(usize) -> bool) -> Vec<usize> {
    let q = query.trim().to_lowercase();
    if q.is_empty() {
        return Vec::new();
    }
    let terms: Vec<&str> = q.split_whitespace().collect();
    let mut hits: Vec<(u8, usize)> = Vec::new();
    for (i, e) in EMOJIS.iter().enumerate() {
        if !include(i) {
            continue;
        }
        let name = e.name.to_lowercase();
        let all = terms.iter().all(|t| words(&name).chain(words(e.kw)).any(|w| w.starts_with(t)));
        if !all {
            continue;
        }
        let rank = if terms.iter().all(|t| words(&name).any(|w| w == *t)) {
            0
        } else if name.starts_with(&q) {
            1
        } else if terms.iter().all(|t| words(&name).any(|w| w.starts_with(t))) {
            2
        } else {
            3
        };
        hits.push((rank, i));
    }
    hits.sort_by_key(|h| h.0);
    hits.into_iter().map(|h| h.1).collect()
}

/// Persistent user state.
#[derive(Default, Debug, Clone, PartialEq)]
pub struct History {
    pub recent: Vec<String>,
    pub favorites: Vec<String>,
}

impl History {
    pub fn push_recent(&mut self, s: &str) {
        self.recent.retain(|r| r != s);
        self.recent.insert(0, s.to_string());
        self.recent.truncate(MAX_RECENT);
    }

    /// Returns true if `s` is now a favorite.
    pub fn toggle_favorite(&mut self, s: &str) -> bool {
        let b = base_form(s);
        if let Some(p) = self.favorites.iter().position(|f| base_form(f) == b) {
            self.favorites.remove(p);
            false
        } else {
            self.favorites.push(s.to_string());
            true
        }
    }

    pub fn is_favorite(&self, s: &str) -> bool {
        let b = base_form(s);
        self.favorites.iter().any(|f| base_form(f) == b)
    }

    pub fn parse(text: &str) -> History {
        let mut h = History::default();
        for line in text.lines() {
            if let Some((k, v)) = line.split_once('=') {
                let list: Vec<String> = v.split_whitespace().map(str::to_string).collect();
                match k.trim() {
                    "recent" => h.recent = list.into_iter().take(MAX_RECENT).collect(),
                    "favorites" => h.favorites = list,
                    _ => {}
                }
            }
        }
        h
    }

    pub fn serialize(&self) -> String {
        format!("recent={}\nfavorites={}\n", self.recent.join(" "), self.favorites.join(" "))
    }
}

/// One emoji cell ready to draw / insert (text pre-encoded as UTF-16 for Win32).
#[derive(Debug, Clone)]
pub struct Cell {
    pub text: Vec<u16>,
    pub idx: Option<usize>,
    /// Text shown in the cell when it differs from what is inserted (GIF topics). Empty = show `text`.
    pub label: Vec<u16>,
    /// true = clicking opens `text` as a link in the browser instead of inserting it.
    pub open: bool,
}

impl Cell {
    fn new(s: &str, idx: Option<usize>) -> Cell {
        Cell { text: s.encode_utf16().collect(), idx, label: Vec::new(), open: false }
    }
    fn extra(text: &str, label: &str, open: bool) -> Cell {
        Cell { text: text.encode_utf16().collect(), idx: None, label: label.encode_utf16().collect(), open }
    }
    pub fn as_string(&self) -> String {
        String::from_utf16_lossy(&self.text)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SectionKind {
    Recent,
    Favorites,
    Category(u8),
    Results,
    /// Extras tab: text symbols, kaomoji and GIF shortcuts.
    Symbols,
    Kaomoji,
    Gifs,
}

impl SectionKind {
    pub fn is_extra(self) -> bool {
        matches!(self, SectionKind::Symbols | SectionKind::Kaomoji | SectionKind::Gifs)
    }
}

#[derive(Debug, Clone)]
pub struct Section {
    pub kind: SectionKind,
    pub title: String,
    pub cells: Vec<Cell>,
    pub empty_hint: &'static str,
    /// Cells per row (8 for emoji, fewer = wider cells for kaomoji / GIF labels).
    pub cols: u8,
}

/// Builds the browsable sections (or one "Results" section when searching).
/// `supported(i)` lets the UI hide emojis the active font cannot render.
pub fn build_sections(history: &History, query: &str, tone: u8, supported: &dyn Fn(usize) -> bool) -> Vec<Section> {
    let cell_for = |i: usize| Cell::new(&with_tone(&EMOJIS[i], tone), Some(i));
    if !query.trim().is_empty() {
        let cells = search(query, supported).into_iter().map(cell_for).collect();
        return vec![Section {
            kind: SectionKind::Results,
            title: "Search results".into(),
            cells,
            empty_hint: "No emoji found",
            cols: 8,
        }];
    }
    let stored = |list: &[String]| -> Vec<Cell> { list.iter().map(|s| Cell::new(s, find_index(s))).collect() };
    let mut out = vec![
        Section {
            kind: SectionKind::Recent,
            title: "Recently used".into(),
            cells: stored(&history.recent),
            empty_hint: "Emojis you use will show up here",
            cols: 8,
        },
        Section {
            kind: SectionKind::Favorites,
            title: "Favorites".into(),
            cells: stored(&history.favorites),
            empty_hint: "Right-click any emoji to add it to favorites",
            cols: 8,
        },
    ];
    for (c, name) in CATEGORY_NAMES.iter().enumerate() {
        let cells = (0..EMOJIS.len())
            .filter(|&i| EMOJIS[i].cat as usize == c && supported(i))
            .map(cell_for)
            .collect();
        out.push(Section { kind: SectionKind::Category(c as u8), title: (*name).into(), cells, empty_hint: "", cols: 8 });
    }
    out
}


// ---- Extras tab: text symbols, kaomoji, GIF shortcuts --------------------------------------------

const SYMBOLS: &str = "★☆✦✧✩✪✯♥♡❤❣♠♣♦♤♧♢♪♫♬♩♭♯✓✔✕✖✗✘✚✜✝☮☯☸☺☻☹♀♂⚡⚠✂✎←↑→↓↔↕↖↗↘↙⇐⇒⇑⇓⇔➔➜➤©®™°±×÷≈≠≤≥∞√∑∏∆π∫µΩ€£¥¢§¶†‡•…‰«»‹›‘’“”–—¡¿№℃℉½¼¾²³¹⁰░▒▓█▀▄■□▪▫▲△▶▷▼▽◀◁◆◇○●◎◐◑☐☑☒";

const KAOMOJI: &[(&str, &str)] = &[
    ("¯\\_(ツ)_/¯", "shrug idk whatever"),
    ("(╯°□°)╯︵ ┻━┻", "table flip angry rage"),
    ("┬─┬ ノ( ゜-゜ノ)", "unflip table calm"),
    ("ಠ_ಠ", "disapprove look stare"),
    ("( ͡° ͜ʖ ͡°)", "lenny smirk"),
    ("(⌐■_■)", "cool sunglasses"),
    ("(•_•)", "neutral blank"),
    ("(¬_¬)", "annoyed side eye"),
    ("(¬‿¬)", "smirk sly"),
    ("(≖_≖)", "suspicious"),
    ("(￣ω￣)", "smug"),
    ("(◕‿◕)", "happy cute"),
    ("(＾▽＾)", "happy smile"),
    ("(≧◡≦)", "happy joy"),
    ("٩(◕‿◕)۶", "joy yay"),
    ("＼(^o^)／", "cheer yay hooray"),
    ("(*^‿^*)", "smile blush"),
    ("(｡♥‿♥｡)", "love heart"),
    ("(ღ˘⌣˘ღ)", "love"),
    ("(づ｡◕‿‿◕｡)づ", "hug"),
    ("(☞ﾟヮﾟ)☞", "point you"),
    ("(ʘᴗʘ✿)", "cute flower"),
    ("ʕ•ᴥ•ʔ", "bear cute"),
    ("(ᵔᴥᵔ)", "dog cute puppy"),
    ("(=^･ω･^=)", "cat neko"),
    ("(╥_╥)", "cry sad"),
    ("(ಥ﹏ಥ)", "cry sad"),
    ("(｡•́︿•̀｡)", "sad upset"),
    ("(>_<)", "pain frustrated"),
    ("(⊙_⊙)", "shock surprised wow"),
    ("(ノಠ益ಠ)ノ", "rage angry furious"),
    ("(ง'̀-'́)ง", "fight ready"),
    ("(っ˘ω˘ς)", "sleepy tired"),
    ("(;¬_¬)", "nervous awkward"),
    ("m(_ _)m", "sorry bow thanks"),
    ("orz", "fail sorry bow"),
];

const GIF_TOPICS: &[&str] = &[
    "happy", "lol", "love", "sad", "angry", "wow", "thumbs up", "clap", "dance", "facepalm", "hello", "bye",
    "thanks", "good night", "morning", "party", "cat", "dog", "no", "yes", "ok", "cool", "shrug", "hug",
];

/// "thumbs up" -> "thumbs-up", anything non-ASCII is percent-encoded (for tenor.com/search/<slug>-gifs).
pub fn slug(q: &str) -> String {
    let mut out = String::new();
    for ch in q.trim().to_lowercase().chars() {
        if ch.is_ascii_alphanumeric() {
            out.push(ch);
        } else if ch.is_whitespace() || ch == '-' {
            if !out.ends_with('-') {
                out.push('-');
            }
        } else {
            let mut b = [0u8; 4];
            for byte in ch.encode_utf8(&mut b).bytes() {
                out.push_str(&format!("%{byte:02X}"));
            }
        }
    }
    out.trim_matches('-').to_string()
}

/// gifs.txt: one `label | https://...` per line (a bare URL works too, `#` starts a comment).
pub fn parse_gifs(text: &str) -> Vec<(String, String)> {
    let mut v = Vec::new();
    for line in text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#')) {
        let (label, url) = match line.split_once('|') {
            Some((l, u)) => (l.trim(), u.trim()),
            None => ("GIF", line),
        };
        if url.starts_with("http") {
            v.push((label.chars().take(12).collect(), url.to_string()));
        }
    }
    v
}

fn sec(kind: SectionKind, title: &str, cells: Vec<Cell>, cols: u8) -> Section {
    Section { kind, title: title.into(), cells, empty_hint: "", cols }
}

fn tenor(q: &str) -> String {
    format!("https://tenor.com/search/{}-gifs", slug(q))
}

/// Sections of the Extras tab (shown after the emoji categories).
pub fn extra_sections(user_gifs: &[(String, String)]) -> Vec<Section> {
    let mut gifs: Vec<Cell> = GIF_TOPICS.iter().map(|t| Cell::extra(&tenor(t), t, true)).collect();
    gifs.extend(user_gifs.iter().map(|(l, u)| Cell::extra(u, l, false)));
    vec![
        sec(SectionKind::Symbols, "Text symbols", SYMBOLS.chars().map(|c| Cell::extra(&c.to_string(), "", false)).collect(), 8),
        sec(SectionKind::Kaomoji, "Kaomoji", KAOMOJI.iter().map(|(k, _)| Cell::extra(k, "", false)).collect(), 3),
        sec(SectionKind::Gifs, "GIFs (opens Tenor)", gifs, 4),
    ]
}

/// Extra results while searching: matching kaomoji plus a "search GIFs" shortcut.
pub fn search_extras(query: &str) -> Vec<Section> {
    let q = query.trim().to_lowercase();
    let terms: Vec<&str> = q.split_whitespace().collect();
    if terms.is_empty() {
        return Vec::new();
    }
    let kao: Vec<Cell> = KAOMOJI
        .iter()
        .filter(|(_, kw)| terms.iter().all(|t| words(kw).any(|w| w.starts_with(t))))
        .map(|(k, _)| Cell::extra(k, "", false))
        .collect();
    vec![
        sec(SectionKind::Kaomoji, "Kaomoji", kao, 3),
        sec(SectionKind::Gifs, "GIFs", vec![Cell::extra(&tenor(&q), &format!("Search GIFs: {}", query.trim()), true)], 1),
    ]
}

/// Capitalises the first letter for display ("face with tears of joy" -> "Face with tears of joy").
pub fn display_name(idx: usize) -> String {
    let n = EMOJIS[idx].name;
    let mut c = n.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => String::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_finds_common_emojis() {
        let r = search("joy", |_| true);
        assert_eq!(EMOJIS[r[0]].s, "\u{1F602}");
        let r = search("thumbs up", |_| true);
        assert_eq!(EMOJIS[r[0]].s, "\u{1F44D}");
        let r = search("lol", |_| true);
        assert!(r.iter().any(|&i| EMOJIS[i].s == "\u{1F602}"));
        assert!(!search("heart", |_| true).is_empty());
        assert!(!search("turkey", |_| true).is_empty());
        assert!(search("zzzzqqq", |_| true).is_empty());
    }

    #[test]
    fn skin_tones() {
        let i = EMOJIS.iter().position(|e| e.s == "\u{1F44D}").unwrap();
        assert_eq!(with_tone(&EMOJIS[i], 3), "\u{1F44D}\u{1F3FD}");
        let i = EMOJIS.iter().position(|e| e.s == "\u{261D}\u{FE0F}").unwrap();
        assert_eq!(with_tone(&EMOJIS[i], 1), "\u{261D}\u{1F3FB}");
        let i = EMOJIS.iter().position(|e| e.s == "\u{1F600}").unwrap();
        assert_eq!(with_tone(&EMOJIS[i], 2), "\u{1F600}");
        assert_eq!(find_index("\u{1F44D}\u{1F3FD}"), EMOJIS.iter().position(|e| e.s == "\u{1F44D}"));
    }

    #[test]
    fn history_roundtrip() {
        let mut h = History::default();
        for e in EMOJIS.iter().take(40) {
            h.push_recent(e.s);
        }
        h.push_recent(EMOJIS[5].s);
        assert_eq!(h.recent.len(), MAX_RECENT);
        assert_eq!(h.recent[0], EMOJIS[5].s);
        assert!(h.toggle_favorite("\u{1F44D}"));
        assert!(h.is_favorite("\u{1F44D}\u{1F3FE}"));
        assert_eq!(History::parse(&h.serialize()), h);
        assert!(!h.toggle_favorite("\u{1F44D}"));
    }

    #[test]
    fn extras() {
        assert_eq!(slug("Thumbs  up"), "thumbs-up");
        assert_eq!(slug("ăb"), "%C4%83b");
        assert_eq!(parse_gifs("# c\nwow | https://x.y/a.gif\nhttps://x.y/b\nnope"), vec![("wow".into(), "https://x.y/a.gif".into()), ("GIF".into(), "https://x.y/b".into())]);
        assert_eq!(extra_sections(&[]).len(), 3);
        assert!(!search_extras("shrug")[0].cells.is_empty());
    }

    #[test]
    fn dataset_is_sane() {
        assert!(EMOJIS.len() > 1500);
        let secs = build_sections(&History::default(), "", 0, &|_| true);
        assert_eq!(secs.len(), 2 + CATEGORY_NAMES.len());
        let mut seen = std::collections::HashSet::new();
        for e in EMOJIS.iter() {
            assert!(seen.insert(e.s), "duplicate {}", e.name);
        }
    }
}
