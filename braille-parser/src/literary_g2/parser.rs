use crate::parser::Parser;
use crate::token::Token;

pub struct LiteraryG2Parser;

impl Iterator for LiteraryG2Parser {
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        None
    }
}

impl<'a> Parser<'a> for LiteraryG2Parser {
    fn new(_: &'a str) -> Self {
        Self
    }
}
