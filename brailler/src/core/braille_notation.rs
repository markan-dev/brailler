use auto_enums::auto_enum;
use braille_parser::Parser;
use braille_parser::chemical::ChemicalParser;
use braille_parser::literary_g1::LiteraryG1Parser;
use braille_parser::literary_g2::LiteraryG2Parser;
use braille_parser::mathematical::MathematicalParser;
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
    #[auto_enum(Iterator)]
    pub fn parse(self, input: &str) -> impl Iterator<Item = Token> {
        match self {
            Self::LiteraryG1 => LiteraryG1Parser::new(input),
            Self::LiteraryG2 => LiteraryG2Parser::new(input),
            Self::Mathematical => MathematicalParser::new(input),
            Self::Chemical => ChemicalParser::new(input),
        }
    }
}
