use implicit_clone::unsync::IArray;
use yew::prelude::*;
use yew_autoprops::autoprops;

use crate::cmp::general::{TokenNode, TokenProps};

#[autoprops]
#[component]
pub fn Preview(tokens: IArray<TokenProps>) -> Html {
    let keyed_tokens = tokens.iter().enumerate();

    html! {
        <pre tabindex="-1" class="row-span-2 text-3xl border-gray-300 dark:border-gray-700 px-3 py-2 bg-gray-200 dark:bg-gray-800 rounded-lg shadow border whitespace-pre-wrap break-all overflow-y-scroll cursor-pointer scrollbar-thin relative">
            for (key, props) in keyed_tokens {
                <TokenNode {key} title="Zaznacz" ..props.clone() />
            }
        </pre>
    }
}
