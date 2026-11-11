use crate::token::TValue;

#[must_use]
pub fn digit(ch: char) -> Option<TValue> {
    let s = match ch {
        '⠚' => "0",
        '⠁' => "1",
        '⠃' => "2",
        '⠉' => "3",
        '⠙' => "4",
        '⠑' => "5",
        '⠋' => "6",
        '⠛' => "7",
        '⠓' => "8",
        '⠊' => "9",
        _ => return None,
    };
    Some(s.into())
}

#[must_use]
pub fn punct(ch: char) -> Option<TValue> {
    let s = match ch {
        '⠂' => ",",
        '⠆' => ";",
        '⠒' => ":",
        '⠢' => "?",
        '⠖' => "!",
        '⠦' => "„",
        '⠔' => "*",
        '⠴' => "”",
        '⠄' => ".",
        '⠤' => "-",
        _ => return None,
    };
    Some(s.into())
}

#[must_use]
pub fn letter(ch: char) -> Option<TValue> {
    let s = match ch {
        '⠁' => "a",
        '⠃' => "b",
        '⠉' => "c",
        '⠙' => "d",
        '⠑' => "e",
        '⠋' => "f",
        '⠛' => "g",
        '⠓' => "h",
        '⠊' => "i",
        '⠚' => "j",
        '⠅' => "k",
        '⠇' => "l",
        '⠍' => "m",
        '⠝' => "n",
        '⠕' => "o",
        '⠏' => "p",
        '⠟' => "q",
        '⠗' => "r",
        '⠎' => "s",
        '⠞' => "t",
        '⠥' => "u",
        '⠧' => "v",
        '⠺' => "w",
        '⠭' => "x",
        '⠽' => "y",
        '⠵' => "z",
        '⠡' => "ą",
        '⠩' => "ć",
        '⠱' => "ę",
        '⠣' => "ł",
        '⠹' => "ń",
        '⠬' => "ó",
        '⠪' => "ś",
        '⠮' => "ź",
        '⠯' => "ż",
        _ => return None,
    };
    Some(s.into())
}

#[must_use]
pub fn upper_letter(ch: char) -> Option<TValue> {
    letter(ch).map(|ch| ch.to_uppercase().into())
}
