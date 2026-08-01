use serde::{Deserialize, Serialize};
use strum::{Display, EnumIter, EnumString};

use crate::core::parser::{
    ChemicalNotationParser, LiteraryNotationParser, MathematicalNotationParser,
    Parser,
};
use crate::core::translator::{
    ChemicalNotationTranslator, LiteraryNotationTranslator,
    MathematicalNotationTranslator, Translator,
};

#[derive(
    Clone,
    Copy,
    Serialize,
    Deserialize,
    Default,
    PartialEq,
    EnumString,
    EnumIter,
    Display,
)]
pub enum BrailleNotation {
    #[default]
    #[strum(serialize = "literacka")]
    Literary,
    #[strum(serialize = "matematyczna")]
    Mathematical,
    #[strum(serialize = "chemiczna")]
    Chemical,
}

impl BrailleNotation {
    #[must_use]
    pub const fn cfg(self) -> (&'static dyn Parser, &'static dyn Translator) {
        match self {
            Self::Literary => {
                (&LiteraryNotationParser, &LiteraryNotationTranslator)
            }
            Self::Mathematical => {
                (&MathematicalNotationParser, &MathematicalNotationTranslator)
            }
            Self::Chemical => {
                (&ChemicalNotationParser, &ChemicalNotationTranslator)
            }
        }
    }

    #[must_use]
    pub const fn cycle_next(self) -> Self {
        match self {
            Self::Literary => Self::Mathematical,
            Self::Mathematical => Self::Chemical,
            Self::Chemical => Self::Literary,
        }
    }
}
