use implicit_clone::unsync::IArray;

use crate::core::{Token, translator::Translator};

pub struct LiteraryG1NotationTranslator;

impl Translator for LiteraryG1NotationTranslator {
    fn translate(&self, input: &[Token]) -> IArray<Token> {
        input.iter().cloned().collect()
    }
}
