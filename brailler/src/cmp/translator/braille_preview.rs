use std::{ops::Range, rc::Rc};

use implicit_clone::unsync::IArray;
use yew::prelude::*;
use yew_autoprops::autoprops;
use crate::cmp::Box;
use crate::cmp::translator::TokenValue;

use braille_parser::token::Token;

#[autoprops]
#[component]
pub fn BraillePreview(tokens: IArray<Rc<Token>>, selection: &Range<usize>) -> Html {
    html! {
        <Box
            class="lg:row-span-2 text-2xl lg:text-3xl px-3 py-2 whitespace-pre-wrap scrollbar-thin overflow-scroll"
        >
            for (i, token) in tokens.iter().enumerate() {
                <TokenValue
                    key={i}
                    value={token.value.clone()}
                    selected={selection.contains(&token.position)}
                />
            }
        </Box>
    }
}
