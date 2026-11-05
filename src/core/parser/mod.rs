mod chemical;
mod literary_g1;
mod literary_g2;
mod mathematical;

pub use chemical::*;
pub use literary_g1::*;
pub use literary_g2::*;
pub use mathematical::*;

use crate::core::Token;

pub trait Parser {
    #[must_use]
    fn parse(self, input: &str) -> Vec<Token>;
}

pub trait BoxedParser {
    #[must_use]
    fn parse_boxed(self: Box<Self>, input: &str) -> Vec<Token>;
}

impl<T: Parser> BoxedParser for T {
    fn parse_boxed(self: Box<Self>, input: &str) -> Vec<Token> {
        (*self).parse(input)
    }
}
