mod chemical;
mod literary;
mod mathematical;

pub use chemical::*;
pub use literary::*;
pub use mathematical::*;

use implicit_clone::unsync::IArray;

use crate::core::Token;

pub trait Parser {
    #[must_use]
    fn parse(&self, input: &str) -> IArray<Token>;
}
