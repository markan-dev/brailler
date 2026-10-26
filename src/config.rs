use crate::core::{Cache, CacheEntry};

pub const BRAILLE_KEY_NAMES: [&str; 6] = ["f", "d", "s", "j", "k", "l"];

pub const INSERT_KEY_MAP: [(&str, &str); 2] = [(" ", "⠀"), ("Enter", "\n")];

pub const DELETE_KEY_MAP: [(&str, isize); 2] =
    [("Delete", 1), ("Backspace", -1)];

pub const INVALID_KEYS: [&str; 28] = [
    "q", "w", "e", "r", "t", "y", "u", "i", "o", "p", "[", "]", "\\", "a", "g",
    "h", ";", "'", "z", "x", "c", "v", "b", "n", "m", ",", ".", "/",
];

pub const MAX_CHAR_COUNT: usize = 3000;

pub const LOGO_URL: &str = "assets/img/icon.png";

pub const NAV_LINKS: [(&str, &str); 1] =
    [("Repozytorium", "https://codeberg.org/markan/brailler")];

pub const HOST_PATHNAME: &str = "/brailler";

pub const SCROLL_OFFSET: i32 = 10;

pub const HISTORY_CAP: usize = 30;

pub static CACHE: Cache = Cache {
    notation: CacheEntry::new("notation"),
    theme: CacheEntry::new("theme"),
    textarea: CacheEntry::new("textarea"),
};
