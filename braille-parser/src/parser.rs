use crate::token::Token;

pub trait Parser<'a>: Iterator<Item = Token> {
    fn new(input: &'a str) -> Self;
}
