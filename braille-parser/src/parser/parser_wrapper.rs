use crate::chemical::ChemicalParser;
use crate::literary_g1::LiteraryG1Parser;
use crate::literary_g2::LiteraryG2Parser;
use crate::mathematical::MathematicalParser;
use crate::token::Token;

pub enum ParserWrapper<'a> {
    LiteraryG1(LiteraryG1Parser<'a>),
    LiteraryG2(LiteraryG2Parser),
    Mathematical(MathematicalParser),
    Chemical(ChemicalParser),
}

impl Iterator for ParserWrapper<'_> {
    type Item = Token;

    fn next(&mut self) -> Option<Self::Item> {
        match self {
            Self::LiteraryG1(p) => p.next(),
            Self::LiteraryG2(p) => p.next(),
            Self::Mathematical(p) => p.next(),
            Self::Chemical(p) => p.next(),
        }
    }
}
