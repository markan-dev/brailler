use implicit_clone::unsync::IArray;

use crate::core::Token;

mod chemical;
mod literary;
mod mathematical;

pub use chemical::*;
pub use literary::*;
pub use mathematical::*;

pub trait Translator {
    #[must_use]
    fn translate(&self, input: &[Token]) -> IArray<Token>;
}
