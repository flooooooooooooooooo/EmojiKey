//! Platform-independent core of EmojiKey: emoji data, search, history and configuration.
//! Everything in here is pure Rust so it can be unit-tested on any OS.

pub mod config;
pub mod fontname;
pub mod emoji_data;
pub mod icon_art;
pub mod bitmap_font;
pub mod model;
pub mod png;
