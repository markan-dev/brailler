use braille_parser::parser::{
    parse_chemical,
    parse_literary_g1,
    parse_literary_g2,
    parse_mathematical,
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
            Self::LiteraryG1 => Box::new(parse_literary_g1(input)),
            Self::LiteraryG2 => Box::new(parse_literary_g2(input)),
            Self::Mathematical => Box::new(parse_mathematical(input)),
            Self::Chemical => Box::new(parse_chemical(input)),
        }
    }
}
