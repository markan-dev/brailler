use crate::parser::Parser;
use crate::token::Token;

pub struct ChemicalParser;

impl Iterator for ChemicalParser {
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        None
    }
}

impl<'a> Parser<'a> for ChemicalParser {
    fn new(_: &'a str) -> Self {
        Self
    }
}
