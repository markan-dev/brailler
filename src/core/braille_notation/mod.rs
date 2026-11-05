use serde::{Deserialize, Serialize};
use strum::{Display, EnumIter, EnumString};

use crate::core::parser::{
    ChemicalNotationParser, LiteraryG1NotationParser, LiteraryG2NotationParser,
    MathematicalNotationParser, Parser,
};
use crate::core::translator::{
    ChemicalNotationTranslator, LiteraryG1NotationTranslator,
    LiteraryG2NotationTranslator, MathematicalNotationTranslator, Translator,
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
    #[strum(serialize = "literacka (1 stopień)")]
    LiteraryG1,
    #[strum(serialize = "literacka (2 stopień)")]
    LiteraryG2,
    #[strum(serialize = "matematyczna")]
    Mathematical,
    #[strum(serialize = "chemiczna")]
    Chemical,
}

impl BrailleNotation {
    #[must_use]
    pub const fn cfg(self) -> (&'static dyn Parser, &'static dyn Translator) {
        match self {
            Self::LiteraryG1 => {
                (&LiteraryG1NotationParser, &LiteraryG1NotationTranslator)
            }
            Self::LiteraryG2 => {
                (&LiteraryG2NotationParser, &LiteraryG2NotationTranslator)
            }
            Self::Mathematical => {
                (&MathematicalNotationParser, &MathematicalNotationTranslator)
            }
            Self::Chemical => {
                (&ChemicalNotationParser, &ChemicalNotationTranslator)
            }
        }
    }
}
