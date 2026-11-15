use std::iter::Enumerate;
use std::str::Chars;

use crate::literary_g1::ParserState;
use crate::parser::Parser;
use crate::token::{TStyle, TType, Token};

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
            (ParserState::Verse, ' ' | '\n') => {
                self.state = ParserState::Normal;
                self.style = TStyle::Normal;
                Some(Token::new(i, "", TType::Verse, self.style))
            }
            (_, ch) if ch.is_whitespace() => {
                let value = match ch {
                    '\n' => "\n",
                    _ => " ",
                };
                self.state = ParserState::Normal;
                self.style = TStyle::Normal;
                Some(Token::new(i, value, TType::Whitespace, self.style))
            }
            (_, '⠜') => {
                self.state = ParserState::Verse;
                self.next()
            }
            (_, '⠶') => {
                self.paren_open = !self.paren_open;
                let type_ = if self.paren_open {
                    TType::ParenL
                } else {
                    TType::ParenR
                };
                Some(Token::new(i, "", type_, self.style))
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
                let token = self.state.translate(ch).map_or_else(
                    || Token::new(i, "", TType::Unknown, self.style),
                    |val| {
                        let type_ = match self.state {
                            ParserState::Number => TType::Number,
                            _ => TType::Letter,
                        };
                        Token::new(i, val, type_, self.style)
                    },
                );
                if self.state == ParserState::CapitalNext {
                    self.state = ParserState::Normal;
                }
                Some(token)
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
