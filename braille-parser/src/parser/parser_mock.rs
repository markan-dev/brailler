use crate::Parser;
use crate::token::{TStyle, TValue, Token};

pub struct ParserMock {
    is_first: bool,
}

impl Iterator for ParserMock {
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        if !self.is_first {
            return None;
        }
        self.is_first = false;
        let value = TValue::Text("Not Implemented".into(), TStyle::Normal);
        Some(Token::new(0, value))
    }
}

impl<'a> Parser<'a> for ParserMock {
    fn new(_: &'a str) -> Self {
        Self { is_first: true }
    }
}
