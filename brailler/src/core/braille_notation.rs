use auto_enums::auto_enum;
use braille_parser::literary_g1::LiteraryG1Parser;
use braille_parser::token::Token;
use braille_parser::{Parser, ParserMock};
use implicit_clone::ImplicitClone;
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
    ImplicitClone,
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
            _ => ParserMock::new(input),
        }
    }
}
