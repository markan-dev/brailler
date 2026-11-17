use std::iter::Enumerate;
use std::str::Chars;

use crate::literary_g1::ParserState;
use crate::parser::Parser;
use crate::token::{TStyle, TValue, Token};

pub struct LiteraryG1Parser<'a> {
    input: Enumerate<Chars<'a>>,
    state: ParserState,
    style: TStyle,
    paren_open: bool,
}

impl Iterator for LiteraryG1Parser<'_> {
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        let (i, ch) = self.input.next()?;
        match (self.state, ch) {
            (ParserState::Verse, ' ') => {
                self.state = ParserState::Normal;
                self.style = TStyle::Normal;
                let value = TValue::Text("\n".into(), self.style);
                Some(Token::new(i, value))
            }
            (_, ' ' | '\n') => {
                self.state = ParserState::Normal;
                self.style = TStyle::Normal;
                let value = TValue::Text(ch.to_string().into(), self.style);
                Some(Token::new(i, value))
            }
            (_, '⠜') => {
                self.state = ParserState::Verse;
                self.next()
            }
            (_, '⠶') => {
                self.paren_open = !self.paren_open;
                let ch = if self.paren_open { "(" } else { ")" };
                let value = TValue::Text(ch.into(), self.style);
                Some(Token::new(i, value))
            }
            (ParserState::Normal, '⠨') => {
                self.state = ParserState::CapitalNext;
                self.next()
            }
            (ParserState::Normal, '⠸') => {
                self.style = TStyle::Italic;
                self.next()
            }
            (ParserState::Normal, '⠼') => {
                self.state = ParserState::Number;
                self.next()
            }
            (ParserState::CapitalNext, '⠨') => {
                self.state = ParserState::CapsLock;
                self.next()
            }
            _ => {
                let value = self
                    .state
                    .translate(ch)
                    .map_or_default(|text| TValue::Text(text, self.style));
                if self.state == ParserState::CapitalNext {
                    self.state = ParserState::Normal;
                }
                Some(Token::new(i, value))
            }
        }
    }
}

impl<'a> Parser<'a> for LiteraryG1Parser<'a> {
    fn new(input: &'a str) -> Self {
        Self {
            input: input.chars().enumerate(),
            state: ParserState::Normal,
            style: TStyle::Normal,
            paren_open: false,
        }
    }
}
