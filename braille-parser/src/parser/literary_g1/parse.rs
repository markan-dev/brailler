use crate::parser::literary_g1::{ParserContext, ParserState};
use crate::token::{TStyle, Token};

pub fn parse(input: &str) -> impl Iterator<Item = Token> {
    input
        .chars()
        .enumerate()
        .scan(ParserContext::default(), |ctx, (i, ch)| {
            match (ctx.state, ch) {
                (state, ch @ (' ' | '\n')) => {
                    let ch = if state == ParserState::Verse {
                        '\n'
                    } else {
                        ch
                    };
                    ctx.state = ParserState::Normal;
                    ctx.style = TStyle::Normal;
                    Some(Some(Token::whitespace(i, ch)))
                }
                (_, '⠜') => {
                    ctx.state = ParserState::Verse;
                    Some(None)
                }
                (_, '⠶') => {
                    ctx.paren = !ctx.paren;
                    Some(Some(Token::paren(i, ctx.paren, ctx.style)))
                }
                (ParserState::Normal, '⠨') => {
                    ctx.state = ParserState::CapitalNext;
                    Some(None)
                }
                (ParserState::Normal, '⠸') => {
                    ctx.style = TStyle::Italic;
                    Some(None)
                }
                (ParserState::Normal, '⠼') => {
                    ctx.state = ParserState::Number;
                    Some(None)
                }
                (ParserState::CapitalNext, '⠨') => {
                    ctx.state = ParserState::CapsLock;
                    Some(None)
                }
                _ => {
                    let token = ctx.state.translate(ch).map_or_else(
                        || Token::unknown(i),
                        |val| Token::new(i, val, ctx.state.into(), ctx.style),
                    );
                    if ctx.state == ParserState::CapitalNext {
                        ctx.state = ParserState::Normal;
                    }
                    Some(Some(token))
                }
            }
        })
        .flatten()
}
