use implicit_clone::unsync::IArray;

use crate::core::{Token, translator::Translator};

pub struct LiteraryNotationTranslator;

impl Translator for LiteraryNotationTranslator {
    fn translate(&self, input: &[Token]) -> IArray<Token> {
        input
            .iter()
            .map(|token| Token {
                token_type: token.token_type,
                value: "l".into(),
            })
            .collect()
    }
}
