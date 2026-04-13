use enum_iterator::{Sequence, first};
use implicit_clone::ImplicitClone;
use serde::{Deserialize, Serialize};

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
    Eq,
    Sequence,
    ImplicitClone,
)]
pub enum BrailleNotation {
    #[default]
    Literary,
    Mathematical,
    Chemical,
}

pub struct BrailleNotationConfig {
    pub color: &'static str,
    pub name: &'static str,
    pub icon: &'static str,
    pub favicon_path: &'static str,
    pub parser: &'static dyn Parser,
    pub translator: &'static dyn Translator,
}

impl BrailleNotation {
    const LITERARY: BrailleNotationConfig = BrailleNotationConfig {
        color: "#61afef",
        name: "literacka",
        icon: "󰉾",
        favicon_path: "./assets/img/icon/literary.png",
        parser: &LiteraryNotationParser,
        translator: &LiteraryNotationTranslator,
    };
    const MATHEMATICAL: BrailleNotationConfig = BrailleNotationConfig {
        color: "#98c379",
        name: "matematyczna",
        icon: "󰏿",
        favicon_path: "./assets/img/icon/mathematical.png",
        parser: &MathematicalNotationParser,
        translator: &MathematicalNotationTranslator,
    };
    const CHEMICAL: BrailleNotationConfig = BrailleNotationConfig {
        color: "#c678dd",
        name: "chemiczna",
        icon: "",
        favicon_path: "./assets/img/icon/chemical.png",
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
    pub fn cycle(self) -> Self {
        self.next().unwrap_or_else(|| first().unwrap())
    }
}
