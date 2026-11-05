use crate::config::{
    BRAILLE_ASCII_END, BRAILLE_ASCII_POSITION, BRAILLE_DOT_COUNT,
    MAX_CHAR_COUNT,
};

#[must_use]
#[allow(clippy::trivially_copy_pass_by_ref)]
pub const fn is_braille_char(ch: &char) -> bool {
    ch.is_whitespace() || {
        let code = *ch as u32;
        code >= BRAILLE_ASCII_POSITION && code < BRAILLE_ASCII_END
    }
}

pub fn parse_braille_str(input: &str) -> String {
    input
        .chars()
        .filter(is_braille_char)
        .take(MAX_CHAR_COUNT)
        .collect()
}

pub fn braille_char(dots: impl IntoIterator<Item = bool>) -> char {
    let offset = dots
        .into_iter()
        .take(BRAILLE_DOT_COUNT)
        .enumerate()
        .fold(0u32, |acc, (i, dot)| acc | (u32::from(dot) << i));
    char::from_u32(BRAILLE_ASCII_POSITION + offset).unwrap_or_default()
}
