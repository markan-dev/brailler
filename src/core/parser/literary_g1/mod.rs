use std::mem;

use crate::core::parser::Parser;
use crate::core::{TStyle, TType, Token};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum State {
    #[default]
    Normal,
    CapitalNext,
    CapsLock,
    Number,
    Verse,
}

#[derive(Debug, Clone, Default)]
pub struct LiteraryG1NotationParser {
    state: State,
    tokens: Vec<Token>,
    value: String,
    style: TStyle,
    paren: bool,
}

impl LiteraryG1NotationParser {
    pub fn new() -> Self {
        Self::default()
    }

    fn flush(&mut self) {
        if !self.value.is_empty() {
            let value = mem::take(&mut self.value);
            let type_ = match self.state {
                State::Number => TType::Number,
                _ => TType::Word,
            };
            self.tokens.push(Token::new(value, type_, self.style));
        }
    }

    fn process_char(&mut self, ch: char) {
        let sets = translate_sets(self.state);
        if let Some(translated) = translate(ch, sets) {
            self.value.push(translated);
        } else {
            self.flush();
            self.tokens.push(Token::unknown(ch));
        }
    }
}

impl Parser for LiteraryG1NotationParser {
    fn parse(mut self, input: &str) -> Vec<Token> {
        for ch in input.chars() {
            match (self.state, ch) {
                (state, ch @ (' ' | '\n')) => {
                    self.flush();
                    let token = match state {
                        State::Verse => Token::verse(),
                        _ => Token::whitespace(ch),
                    };
                    self.tokens.push(token);
                    self.state = State::Normal;
                    self.style = TStyle::Normal;
                }
                (_, '⠜') => {
                    self.flush();
                    self.state = State::Verse;
                }
                (_, '⠶') => {
                    self.flush();
                    self.paren = !self.paren;
                    self.tokens.push(Token::paren(self.paren, self.style));
                }
                (State::Normal, '⠨') => self.state = State::CapitalNext,
                (State::Normal, '⠸') => {
                    self.flush();
                    self.style = TStyle::Italic;
                }
                (State::Normal, '⠼') => {
                    self.flush();
                    self.state = State::Number;
                }
                (State::CapitalNext, '⠨') => self.state = State::CapsLock,
                (State::CapitalNext, ch) => {
                    self.process_char(ch);
                    self.state = State::Normal;
                }
                _ => self.process_char(ch),
            }
        }

        self.flush();
        self.tokens
    }
}

#[must_use]
fn translate(
    ch: char,
    sets: impl IntoIterator<Item = fn(char) -> Option<char>>,
) -> Option<char> {
    sets.into_iter().find_map(|t| t(ch))
}

#[must_use]
fn translate_sets(
    state: State,
) -> impl IntoIterator<Item = fn(char) -> Option<char>> {
    match state {
        State::Normal => vec![letter, punct],
        State::Number => vec![digit, punct],
        State::CapitalNext => vec![upper_letter as _],
        State::CapsLock => vec![upper_letter, punct],
        State::Verse => vec![],
    }
}

#[must_use]
const fn digit(ch: char) -> Option<char> {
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
const fn punct(ch: char) -> Option<char> {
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
fn upper_letter(ch: char) -> Option<char> {
    letter(ch).map(|c| c.to_uppercase().next().unwrap())
}

#[must_use]
const fn letter(ch: char) -> Option<char> {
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
