use std::rc::Rc;

use implicit_clone::unsync::IArray;
use yew::prelude::*;
use yew_autoprops::autoprops;
use yew_cmp::Box;

use braille_parser::token::Token;

use crate::cmp::TokenNode;

#[autoprops]
#[component]
pub fn Preview(#[prop_or_default] tokens: IArray<Rc<Token>>, textarea_ref: NodeRef) -> Html {
    html! {
        <Box
            class="font-[JetBrainsNL] row-span-2 text-2xl lg:text-3xl px-3 py-2 whitespace-pre-wrap scrollbar-thin overflow-scroll"
        >
            for (i, token) in tokens.iter().enumerate() {
                <TokenNode key={i} {token} textarea_ref={&textarea_ref} />
            }
        </Box>
    }
}
