use serde::{Deserialize, Serialize};
use strum::{Display, EnumIter, EnumString};

use crate::core::parser::{
    BoxedParser, ChemicalNotationParser, LiteraryG1NotationParser,
    LiteraryG2NotationParser, MathematicalNotationParser,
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
    pub fn parser(self) -> Box<dyn BoxedParser> {
        match self {
            Self::LiteraryG1 => Box::new(LiteraryG1NotationParser::new()),
            Self::LiteraryG2 => Box::new(LiteraryG2NotationParser),
            Self::Mathematical => Box::new(MathematicalNotationParser),
            Self::Chemical => Box::new(ChemicalNotationParser),
        }
    }
}
