use std::rc::Rc;

use implicit_clone::unsync::IArray;
use yew::prelude::*;
use yew_autoprops::autoprops;

use braille_parser::token::Token;

use crate::cmp::TokenNode;

#[autoprops]
#[component]
pub fn Preview(#[prop_or_default] tokens: IArray<Rc<Token>>, textarea_ref: NodeRef) -> Html {
    html! {
        <pre
            tabindex="-1"
            class="font-[JetBrainsNL] row-span-2 text-3xl border-gray-300 dark:border-gray-700 px-3 py-2 bg-gray-200 dark:bg-gray-800 rounded-lg shadow border whitespace-pre-wrap break-word overflow-y-scroll scrollbar-thin relative"
        >
            for (i, token) in tokens.iter().enumerate() {
                <TokenNode key={i} {token} textarea_ref={&textarea_ref} />
            }
        </pre>
    }
}
