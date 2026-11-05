use implicit_clone::unsync::IArray;

use crate::core::parser::Parser;
use crate::core::{Token, TokenType};

pub struct LiteraryG1NotationParser;

impl Parser for LiteraryG1NotationParser {
    fn parse(&self, input: &str) -> IArray<Token> {
        input
            .chars()
            .map(|char| Token::new(TokenType::Word, char.into()))
            .collect()
    }
}
