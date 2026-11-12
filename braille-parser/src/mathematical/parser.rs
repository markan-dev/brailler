use crate::parser::Parser;
use crate::token::Token;

pub struct MathematicalParser;

impl Iterator for MathematicalParser {
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        None
    }
}

impl<'a> Parser<'a> for MathematicalParser {
    fn new(_: &'a str) -> Self {
        Self
    }
}
