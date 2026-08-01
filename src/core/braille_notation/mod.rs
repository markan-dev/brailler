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

pub struct BrailleNotationConfig {
    pub parser: &'static dyn Parser,
    pub translator: &'static dyn Translator,
}

impl BrailleNotation {
    const LITERARY: BrailleNotationConfig = BrailleNotationConfig {
        parser: &LiteraryNotationParser,
        translator: &LiteraryNotationTranslator,
    };
    const MATHEMATICAL: BrailleNotationConfig = BrailleNotationConfig {
        parser: &MathematicalNotationParser,
        translator: &MathematicalNotationTranslator,
    };
    const CHEMICAL: BrailleNotationConfig = BrailleNotationConfig {
        parser: &ChemicalNotationParser,
        translator: &ChemicalNotationTranslator,
    };

    #[must_use]
    pub const fn cfg(self) -> &'static BrailleNotationConfig {
        match self {
            Self::Literary => &Self::LITERARY,
            Self::Mathematical => &Self::MATHEMATICAL,
            Self::Chemical => &Self::CHEMICAL,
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
