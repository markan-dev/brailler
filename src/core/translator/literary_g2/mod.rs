use implicit_clone::unsync::IArray;

use crate::core::{Token, translator::Translator};

pub struct LiteraryG2NotationTranslator;

impl Translator for LiteraryG2NotationTranslator {
    fn translate(&self, input: &[Token]) -> IArray<Token> {
        input
            .iter()
            .map(|token| Token {
                token_type: token.token_type,
                value: "2".into(),
            })
            .collect()
    }
}
