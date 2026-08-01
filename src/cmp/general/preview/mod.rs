use implicit_clone::unsync::IArray;
use yew::prelude::*;

use crate::cmp::general::{TokenNode, TokenProps};

#[derive(Properties, PartialEq)]
pub struct PreviewProps {
    pub tokens: IArray<TokenProps>,
}

#[component]
pub fn Preview(props: &PreviewProps) -> Html {
    let PreviewProps { tokens } = props;

    let keyed_tokens = tokens.iter().enumerate();

    html! {
        <pre tabindex="-1" class="row-span-2 text-3xl border-gray-300 dark:border-gray-700 px-3 py-2 bg-gray-200 dark:bg-gray-800 rounded-lg shadow border whitespace-pre-wrap break-all overflow-y-scroll cursor-pointer scrollbar-thin relative">
            for (key, props) in keyed_tokens {
                <TokenNode {key} title="Zaznacz" ..props.clone() />
            }
        </pre>
    }
}
