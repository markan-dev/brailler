use crate::token::{TStyle, TType, Token};

pub fn parse_mathematical(input: &str) -> impl Iterator<Item = Token> {
    input
        .chars()
        .map(String::from)
        .enumerate()
        .map(|(i, value)| Token::new(i, value, TType::Letter, TStyle::Normal))
}
