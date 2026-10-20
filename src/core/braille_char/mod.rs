const BRAILLE_ASCII_POSITION: u32 = 0x2800;
const BRAILLE_ASCII_END: u32 = BRAILLE_ASCII_POSITION + 64;
const BRAILLE_DOT_COUNT: usize = 6;

#[must_use]
#[allow(clippy::trivially_copy_pass_by_ref)]
pub const fn is_braille_char(ch: &char) -> bool {
    ch.is_whitespace() || {
        let code = *ch as u32;
        code >= BRAILLE_ASCII_POSITION && code < BRAILLE_ASCII_END
    }
}

pub fn braille_char(dots: impl IntoIterator<Item = bool>) -> char {
    let offset = dots
        .into_iter()
        .take(BRAILLE_DOT_COUNT)
        .enumerate()
        .fold(0u32, |acc, (i, dot)| acc | (u32::from(dot) << i));
    char::from_u32(BRAILLE_ASCII_POSITION + offset).unwrap_or_default()
}
