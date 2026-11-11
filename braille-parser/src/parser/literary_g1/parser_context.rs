use crate::parser::literary_g1::ParserState;
use crate::token::TStyle;

#[derive(Debug, Clone, Default)]
pub struct ParserContext {
    pub state: ParserState,
    pub style: TStyle,
    pub paren: bool,
}
