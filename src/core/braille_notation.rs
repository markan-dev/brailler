use serde::{Deserialize, Serialize};
use strum::{Display, EnumIter, EnumString};

use crate::core::{
    Token,
    parser::{
        parse_chemical, parse_literary_g1, parse_literary_g2,
        parse_mathematical,
    },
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
    pub fn parser(self) -> fn(&str) -> Vec<Token> {
        match self {
            Self::LiteraryG1 => parse_literary_g1,
            Self::LiteraryG2 => parse_literary_g2,
            Self::Mathematical => parse_mathematical,
            Self::Chemical => parse_chemical,
        }
    }
}
