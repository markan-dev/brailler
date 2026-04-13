pub const BRAILLE_KEY_NAMES: &[&str] = &["f", "d", "s", "j", "k", "l"];

pub const INSERT_KEY_MAP: &[(&str, &str)] = &[(" ", "⠀"), ("Enter", "\n")];

pub const DELETE_KEY_MAP: &[(&str, isize)] =
    &[("Delete", 1), ("Backspace", -1)];

pub const INVALID_KEYS: &[&str] = &[
    "q", "w", "e", "r", "t", "y", "u", "i", "o", "p", "[", "]", "\\", "a", "g",
    "h", ";", "'", "z", "x", "c", "v", "b", "n", "m", ",", ".", "/",
];

pub const KEY_MODIFIERS: &[&str] = &["Meta", "Shift", "Alt", "Control"];

pub const MAX_CHAR_COUNT: usize = 3000;

pub const FILE_NAME: &str = "brailler.txt";

pub const MIME: &str = "text/plain";
