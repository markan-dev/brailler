use implicit_clone::unsync::IArray;

use crate::core::{Token, translator::Translator};

pub struct ChemicalNotationTranslator;

impl Translator for ChemicalNotationTranslator {
    fn translate(&self, input: &[Token]) -> IArray<Token> {
        input
            .iter()
            .map(|token| Token {
                token_type: token.token_type,
                value: "c".into(),
            })
            .collect()
    }
}
