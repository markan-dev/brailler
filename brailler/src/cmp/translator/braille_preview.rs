use std::rc::Rc;

use implicit_clone::unsync::IArray;
use yew::prelude::*;
use yew_autoprops::autoprops;
use crate::cmp::Box;

use braille_parser::token::Token;

use crate::cmp::TokenNode;

#[autoprops]
#[component]
pub fn BraillePreview(
    #[prop_or_default] tokens: IArray<Rc<Token>>,
    input_ref: &NodeRef
) -> Html {
    html! {
        <Box
            class="font-[JetBrainsNL] lg:row-span-2 text-2xl lg:text-3xl px-3 py-2 whitespace-pre-wrap break-word scrollbar-thin overflow-scroll"
        >
            for (i, token) in tokens.iter().enumerate() {
                <TokenNode key={i} {token} {input_ref} />
            }
        </Box>
    }
}
