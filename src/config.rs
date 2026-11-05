use crate::core::{Cache, CacheEntry};

pub const SUPER_MODIFIERS: [&str; 2] = ["Meta", "Control"];

pub const BRAILLE_KEY_NAMES: [&str; 6] = ["f", "d", "s", "j", "k", "l"];

pub const IGNORED_KEYS: [&str; 31] = [
    " ",
    "0",
    "1",
    "2",
    "3",
    "4",
    "5",
    "6",
    "7",
    "8",
    "9",
    "ArrowDown",
    "ArrowLeft",
    "ArrowRight",
    "ArrowUp",
    "Backspace",
    "Delete",
    "Enter",
    "F1",
    "F10",
    "F11",
    "F12",
    "F2",
    "F3",
    "F4",
    "F5",
    "F6",
    "F7",
    "F8",
    "F9",
    "Tab",
];

pub const INVALID_KEYS: [&str; 28] = [
    "q", "w", "e", "r", "t", "y", "u", "i", "o", "p", "[", "]", "\\", "a", "g",
    "h", ";", "'", "z", "x", "c", "v", "b", "n", "m", ",", ".", "/",
];

pub const MAX_CHAR_COUNT: usize = 3000;

pub const LOGO_URL: &str = "assets/img/icon.png";

pub const NAV_LINKS: [(&str, &str); 1] =
    [("Repozytorium", "https://codeberg.org/markan/brailler")];

pub const HOST_PATHNAME: &str = "/brailler";

pub const BRAILLE_ASCII_POSITION: u32 = 0x2800;
pub const BRAILLE_ASCII_END: u32 = BRAILLE_ASCII_POSITION + 64;
pub const BRAILLE_DOT_COUNT: usize = 6;

pub static CACHE: Cache = Cache {
    notation: CacheEntry::new("notation"),
    theme: CacheEntry::new("theme"),
    input: CacheEntry::new("input"),
};
