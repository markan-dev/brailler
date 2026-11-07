use crate::core::translate::{digit, letter, punct, upper_letter};
use crate::core::{TStyle, TType, Token};

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum State {
    #[default]
    Normal,
    CapitalNext,
    CapsLock,
    Number,
    Verse,
}

impl State {
    #[must_use]
    fn translate(self, ch: char) -> Option<char> {
        let sets = match self {
            Self::Normal => vec![letter, punct],
            Self::Number => vec![digit, punct],
            Self::CapitalNext => vec![upper_letter as _],
            Self::CapsLock => vec![upper_letter, punct],
            Self::Verse => vec![],
        };
        sets.into_iter().find_map(|t| t(ch))
    }
}

impl From<State> for TType {
    fn from(value: State) -> Self {
        match value {
            State::Number => Self::Number,
            _ => Self::Word,
        }
    }
}

#[derive(Debug, Clone, Default)]
pub struct LiteraryG1ParserContext {
    state: State,
    style: TStyle,
    paren: bool,
}

pub fn parse_literary_g1(input: &str) -> Vec<Token> {
    input
        .chars()
        .enumerate()
        .scan(LiteraryG1ParserContext::default(), |ctx, (i, ch)| {
            match (ctx.state, ch) {
                (state, ch @ (' ' | '\n')) => {
                    let token = match state {
                        State::Verse => Token::verse(i),
                        _ => Token::whitespace(i, ch),
                    };
                    ctx.state = State::Normal;
                    ctx.style = TStyle::Normal;
                    Some(Some(token))
                }
                (_, '⠜') => {
                    ctx.state = State::Verse;
                    Some(None)
                }
                (_, '⠶') => {
                    ctx.paren = !ctx.paren;
                    Some(Some(Token::paren(i, ctx.paren, ctx.style)))
                }
                (State::Normal, '⠨') => {
                    ctx.state = State::CapitalNext;
                    Some(None)
                }
                (State::Normal, '⠸') => {
                    ctx.style = TStyle::Italic;
                    Some(None)
                }
                (State::Normal, '⠼') => {
                    ctx.state = State::Number;
                    Some(None)
                }
                (State::CapitalNext, '⠨') => {
                    ctx.state = State::CapsLock;
                    Some(None)
                }
                _ => {
                    let token = ctx.state.translate(ch).map_or_else(
                        || Token::unknown(i),
                        |ch| Token::new(i, ch, ctx.state.into(), ctx.style),
                    );
                    if ctx.state == State::CapitalNext {
                        ctx.state = State::Normal;
                    }
                    Some(Some(token))
                }
            }
        })
        .flatten()
        .collect()
}
