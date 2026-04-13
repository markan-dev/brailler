use implicit_clone::unsync::IArray;

use crate::core::parser::Parser;
use crate::core::{Token, TokenType};

pub struct MathematicalNotationParser;

impl Parser for MathematicalNotationParser {
    fn parse(&self, input: &str) -> IArray<Token> {
        input
            .chars()
            .map(|char| Token::new(TokenType::Word, char.to_string().into()))
            .collect()
    }
}
