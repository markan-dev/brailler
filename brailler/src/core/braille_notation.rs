use braille_parser::parser::{
    chemical,
    literary_g1,
    literary_g2,
    mathematical,
};
use braille_parser::token::Token;
use serde::{Deserialize, Serialize};
use strum::{Display, EnumIter, EnumString};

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
    pub fn parse(self, input: &str) -> Box<dyn Iterator<Item = Token> + '_> {
        match self {
            Self::LiteraryG1 => Box::new(literary_g1::parse(input)),
            Self::LiteraryG2 => Box::new(literary_g2::parse(input)),
            Self::Mathematical => Box::new(mathematical::parse(input)),
            Self::Chemical => Box::new(chemical::parse(input)),
        }
    }
}
