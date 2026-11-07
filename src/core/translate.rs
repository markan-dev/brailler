#[must_use]
pub const fn digit(ch: char) -> Option<char> {
    Some(match ch {
        '⠚' => '0',
        '⠁' => '1',
        '⠃' => '2',
        '⠉' => '3',
        '⠙' => '4',
        '⠑' => '5',
        '⠋' => '6',
        '⠛' => '7',
        '⠓' => '8',
        '⠊' => '9',
        _ => return None,
    })
}

#[must_use]
pub const fn punct(ch: char) -> Option<char> {
    Some(match ch {
        '⠂' => ',',
        '⠆' => ';',
        '⠒' => ':',
        '⠢' => '?',
        '⠖' => '!',
        '⠦' => '„',
        '⠔' => '*',
        '⠴' => '”',
        '⠄' => '.',
        '⠤' => '-',
        _ => return None,
    })
}

#[must_use]
pub const fn letter(ch: char) -> Option<char> {
    Some(match ch {
        '⠁' => 'a',
        '⠃' => 'b',
        '⠉' => 'c',
        '⠙' => 'd',
        '⠑' => 'e',
        '⠋' => 'f',
        '⠛' => 'g',
        '⠓' => 'h',
        '⠊' => 'i',
        '⠚' => 'j',
        '⠅' => 'k',
        '⠇' => 'l',
        '⠍' => 'm',
        '⠝' => 'n',
        '⠕' => 'o',
        '⠏' => 'p',
        '⠟' => 'q',
        '⠗' => 'r',
        '⠎' => 's',
        '⠞' => 't',
        '⠥' => 'u',
        '⠧' => 'v',
        '⠺' => 'w',
        '⠭' => 'x',
        '⠽' => 'y',
        '⠵' => 'z',
        '⠡' => 'ą',
        '⠩' => 'ć',
        '⠱' => 'ę',
        '⠣' => 'ł',
        '⠹' => 'ń',
        '⠬' => 'ó',
        '⠪' => 'ś',
        '⠮' => 'ź',
        '⠯' => 'ż',
        _ => return None,
    })
}

#[must_use]
pub fn upper_letter(ch: char) -> Option<char> {
    letter(ch).map(|c| c.to_uppercase().next().unwrap())
}
