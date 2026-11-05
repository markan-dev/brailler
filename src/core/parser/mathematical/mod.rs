use crate::core::parser::Parser;
use crate::core::{TStyle, TType, Token};

pub struct MathematicalNotationParser;

impl Parser for MathematicalNotationParser {
    fn parse(self, input: &str) -> Vec<Token> {
        input
            .chars()
            .map(|char| Token::new(char.into(), TType::Word, TStyle::Normal))
            .collect()
    }
}
