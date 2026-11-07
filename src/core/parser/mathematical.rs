use crate::core::{TStyle, TType, Token};

pub fn parse_mathematical(input: &str) -> Vec<Token> {
    input
        .chars()
        .enumerate()
        .map(|(i, ch)| Token::new(i, ch, TType::Word, TStyle::Normal))
        .collect()
}
