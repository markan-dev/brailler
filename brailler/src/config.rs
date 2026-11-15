use braille_parser::braille_char::BRAILLE_DOT_COUNT;

use crate::core::Route;

pub const SUPER_MODIFIERS: [&str; 2] = ["Meta", "Control"];

pub const BRAILLE_KEY_NAMES: [&str; BRAILLE_DOT_COUNT] =
    ["f", "d", "s", "j", "k", "l"];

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

pub static FOOTER_LINKS: [(&str, &str); 2] = [
    ("Matrix", "https://matrix.to/#/@supersas:matrix.org"),
    ("Codeberg", "https://codeberg.org/markan"),
];

pub static HEADER_LINKS: [Route; 1] = [Route::Home];

pub const LOGO_PATH: &str = "assets/images/favicon.png";
