//! Settings file (INI-style) and global-hotkey parsing.

pub const MOD_ALT: u32 = 0x1;
pub const MOD_CONTROL: u32 = 0x2;
pub const MOD_SHIFT: u32 = 0x4;
pub const MOD_WIN: u32 = 0x8;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Hotkey {
    pub mods: u32,
    pub vk: u32,
}

impl Default for Hotkey {
    fn default() -> Self {
        Hotkey { mods: MOD_WIN | MOD_SHIFT, vk: b'E' as u32 }
    }
}

const NAMED_KEYS: &[(&str, u32)] = &[
    ("Space", 0x20), ("Enter", 0x0D), ("Tab", 0x09), ("Backspace", 0x08), ("Insert", 0x2D),
    ("Delete", 0x2E), ("Home", 0x24), ("End", 0x23), ("PageUp", 0x21), ("PageDown", 0x22),
    ("Up", 0x26), ("Down", 0x28), ("Left", 0x25), ("Right", 0x27), ("Pause", 0x13),
    (";", 0xBA), ("=", 0xBB), (",", 0xBC), ("-", 0xBD), (".", 0xBE), ("/", 0xBF), ("`", 0xC0),
    ("[", 0xDB), ("\\", 0xDC), ("]", 0xDD), ("'", 0xDE),
];

pub fn key_name(vk: u32) -> String {
    match vk {
        0x30..=0x39 | 0x41..=0x5A => char::from_u32(vk).unwrap().to_string(),
        0x70..=0x87 => format!("F{}", vk - 0x6F),
        0x60..=0x69 => format!("Num{}", vk - 0x60),
        _ => NAMED_KEYS
            .iter()
            .find(|k| k.1 == vk)
            .map(|k| k.0.to_string())
            .unwrap_or_else(|| format!("0x{vk:02X}")),
    }
}

impl Hotkey {
    pub fn parse(s: &str) -> Option<Hotkey> {
        let mut mods = 0;
        let mut vk = None;
        for part in s.split('+').map(str::trim).filter(|p| !p.is_empty()) {
            match part.to_ascii_lowercase().as_str() {
                "win" | "windows" | "super" | "meta" => mods |= MOD_WIN,
                "ctrl" | "control" => mods |= MOD_CONTROL,
                "alt" => mods |= MOD_ALT,
                "shift" => mods |= MOD_SHIFT,
                lower => {
                    let k = if lower.len() == 1 && lower.chars().next()?.is_ascii_alphanumeric() {
                        Some(lower.to_ascii_uppercase().as_bytes()[0] as u32)
                    } else if let Some(n) = lower.strip_prefix('f').and_then(|n| n.parse::<u32>().ok()) {
                        (1..=24).contains(&n).then_some(0x6F + n)
                    } else if let Some(n) = lower.strip_prefix("num").and_then(|n| n.parse::<u32>().ok()) {
                        (n <= 9).then_some(0x60 + n)
                    } else {
                        NAMED_KEYS.iter().find(|k| k.0.eq_ignore_ascii_case(part)).map(|k| k.1)
                    };
                    vk = Some(k?);
                }
            }
        }
        let vk = vk?;
        // A bare key would hijack normal typing; require a modifier unless it's a function key.
        if mods == 0 && !(0x70..=0x87).contains(&vk) {
            return None;
        }
        Some(Hotkey { mods, vk })
    }

    pub fn format(&self) -> String {
        let mut parts = Vec::new();
        if self.mods & MOD_WIN != 0 {
            parts.push("Win".to_string());
        }
        if self.mods & MOD_CONTROL != 0 {
            parts.push("Ctrl".to_string());
        }
        if self.mods & MOD_ALT != 0 {
            parts.push("Alt".to_string());
        }
        if self.mods & MOD_SHIFT != 0 {
            parts.push("Shift".to_string());
        }
        parts.push(key_name(self.vk));
        parts.join("+")
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InsertMode {
    /// Types the emoji into the focused app (SendInput, Unicode).
    Type,
    /// Puts it on the clipboard and sends Ctrl+V (most compatible).
    Paste,
    /// Only copies to the clipboard.
    Copy,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Theme {
    System,
    Light,
    Dark,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Config {
    pub hotkey: Hotkey,
    pub insert_mode: InsertMode,
    pub close_on_select: bool,
    pub theme: Theme,
    /// "auto" picks an installed Apple-style font ("Apple Color Emoji") if present, else Segoe UI Emoji.
    pub emoji_font: String,
    pub skin_tone: u8,
    /// Translucent Liquid Glass / acrylic backdrop behind the panel.
    pub acrylic: bool,
    /// Saved custom window position in physical screen pixels (None = follow caret/cursor).
    pub window_x: Option<i32>,
    pub window_y: Option<i32>,
    /// false = animations are capped at 60 Hz, true = they follow the monitor refresh rate (144 Hz...).
    pub unlimited_fps: bool,
    /// 0 = insert emoji as text, 1 = as iPhone-style image, 2 = as Android-style image (clipboard PNG + Ctrl+V).
    pub insert_image: u8,
    /// Insert the emoji as a picture in the panel's iPhone/Android style (for chat apps that draw their own emoji).
    pub insert_picture: bool,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            hotkey: Hotkey::default(),
            insert_mode: InsertMode::Type,
            close_on_select: false,
            theme: Theme::System,
            emoji_font: "auto".into(),
            skin_tone: 0,
            acrylic: true,
            window_x: None,
            window_y: None,
            unlimited_fps: false,
            insert_image: 0,
            insert_picture: false,
        }
    }
}

fn parse_bool(v: &str) -> Option<bool> {
    match v.to_ascii_lowercase().as_str() {
        "true" | "yes" | "on" | "1" => Some(true),
        "false" | "no" | "off" | "0" => Some(false),
        _ => None,
    }
}

impl Config {
    pub fn parse(text: &str) -> Config {
        let mut c = Config::default();
        for line in text.lines() {
            let line = line.split(['#', ';']).next().unwrap_or("").trim();
            let Some((k, v)) = line.split_once('=') else { continue };
            let (k, v) = (k.trim().to_ascii_lowercase(), v.trim());
            match k.as_str() {
                "hotkey" => c.hotkey = Hotkey::parse(v).unwrap_or(c.hotkey),
                "insert_mode" => {
                    c.insert_mode = match v.to_ascii_lowercase().as_str() {
                        "paste" => InsertMode::Paste,
                        "copy" => InsertMode::Copy,
                        _ => InsertMode::Type,
                    }
                }
                "close_on_select" => c.close_on_select = parse_bool(v).unwrap_or(c.close_on_select),
                "theme" => {
                    c.theme = match v.to_ascii_lowercase().as_str() {
                        "light" => Theme::Light,
                        "dark" => Theme::Dark,
                        _ => Theme::System,
                    }
                }
                "emoji_font" if !v.is_empty() => c.emoji_font = v.to_string(),
                "skin_tone" => c.skin_tone = v.parse::<u8>().ok().filter(|t| *t <= 5).unwrap_or(0),
                "acrylic" => c.acrylic = parse_bool(v).unwrap_or(c.acrylic),
                "window_x" => c.window_x = v.parse::<i32>().ok(),
                "window_y" => c.window_y = v.parse::<i32>().ok(),
                "insert_image" => {
                    c.insert_image = match v.to_ascii_lowercase().as_str() {
                        "iphone" | "apple" => 1,
                        "android" => 2,
                        "windows" => 3,
                        _ => 0,
                    }
                }
                "insert_picture" => c.insert_picture = parse_bool(v).unwrap_or(false),
                "apple_images" if parse_bool(v) == Some(true) => c.insert_image = 1, // old versions
                "refresh_rate" => c.unlimited_fps = v.eq_ignore_ascii_case("unlimited"),
                _ => {}
            }
        }
        c
    }

    pub fn serialize(&self) -> String {
        let mode = match self.insert_mode {
            InsertMode::Type => "type",
            InsertMode::Paste => "paste",
            InsertMode::Copy => "copy",
        };
        let theme = match self.theme {
            Theme::System => "system",
            Theme::Light => "light",
            Theme::Dark => "dark",
        };
        let mut pos_lines = String::new();
        if let (Some(x), Some(y)) = (self.window_x, self.window_y) {
            pos_lines = format!("window_x = {x}\nwindow_y = {y}\n");
        }
        format!(
            "# EmojiKey settings. Edit here or use the Settings tab inside the app.\n\
             [general]\n\
             # Global shortcut, e.g. Win+Shift+E, Ctrl+Alt+Space, Ctrl+;\n\
             hotkey = {}\n\
             # type = type into the focused app, paste = clipboard + Ctrl+V, copy = clipboard only\n\
             insert_mode = {}\n\
             close_on_select = {}\n\
             # system | light | dark\n\
             theme = {}\n\
             # auto = an installed Apple-style emoji font if available, otherwise Segoe UI Emoji.\n\
             # Or the family name of any installed color emoji font.\n\
             emoji_font = {}\n\
             # 0 = default, 1-5 = light to dark\n\
             skin_tone = {}\n\
             # Translucent Liquid Glass / acrylic backdrop\n\
             acrylic = {}\n\
             # 60 = animations capped at 60 Hz, unlimited = follow the monitor (144 Hz, ...)\n\
             refresh_rate = {}\n\
             # off | iphone | android | windows: insert emoji as images in that style (needs the matching font file)\n\
             insert_image = {}\n\
             # true = paste the emoji as a picture in the panel's iPhone/Android style (WhatsApp, Discord, ...)\n\
             insert_picture = {}\n\
             {}",
            self.hotkey.format(),
            mode,
            self.close_on_select,
            theme,
            self.emoji_font,
            self.skin_tone,
            self.acrylic,
            if self.unlimited_fps { "unlimited" } else { "60" },
            match self.insert_image {
                1 => "iphone",
                2 => "android",
                3 => "windows",
                _ => "off",
            },
            self.insert_picture,
            pos_lines
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hotkeys() {
        assert_eq!(Hotkey::parse("Win+Shift+E"), Some(Hotkey::default()));
        assert_eq!(Hotkey::parse("ctrl + alt + space"), Some(Hotkey { mods: MOD_CONTROL | MOD_ALT, vk: 0x20 }));
        assert_eq!(Hotkey::parse("Ctrl+;").unwrap().vk, 0xBA);
        assert_eq!(Hotkey::parse("F9").unwrap().vk, 0x78);
        assert_eq!(Hotkey::parse("E"), None);
        assert_eq!(Hotkey::parse("Ctrl+Shift"), None);
        for s in ["Win+Shift+E", "Ctrl+Alt+Space", "Ctrl+;", "Win+Alt+F12", "Ctrl+Num5"] {
            assert_eq!(Hotkey::parse(s).unwrap().format(), s);
        }
    }

    #[test]
    fn config_roundtrip() {
        let c = Config {
            hotkey: Hotkey::parse("Ctrl+Alt+E").unwrap(),
            insert_mode: InsertMode::Paste,
            theme: Theme::Dark,
            skin_tone: 4,
            close_on_select: true,
            emoji_font: "Apple Color Emoji".into(),
            acrylic: false,
            window_x: Some(320),
            window_y: Some(180),
            unlimited_fps: true,
            insert_image: 2,
            insert_picture: true,
        };
        assert_eq!(Config::parse(&c.serialize()), c);
        assert_eq!(Config::parse("garbage\nhotkey = nope"), Config::default());
    }
}
