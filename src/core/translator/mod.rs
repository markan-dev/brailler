use implicit_clone::unsync::IArray;

use crate::core::Token;

mod chemical;
mod literary_g1;
mod literary_g2;
mod mathematical;

pub use chemical::*;
pub use literary_g1::*;
pub use literary_g2::*;
pub use mathematical::*;

pub trait Translator {
    #[must_use]
    fn translate(&self, input: &[Token]) -> IArray<Token>;
}
