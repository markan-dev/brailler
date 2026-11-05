use crate::core::parser::Parser;
use crate::core::{TStyle, TType, Token};

pub struct LiteraryG2NotationParser;

impl Parser for LiteraryG2NotationParser {
    fn parse(self, input: &str) -> Vec<Token> {
        input
            .chars()
            .map(|char| Token::new(char.into(), TType::Word, TStyle::Normal))
            .collect()
    }
}
