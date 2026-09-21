use implicit_clone::unsync::IArray;
use yew::prelude::*;
use yew_autoprops::autoprops;

use crate::core::node::focus;
use crate::cmp::general::{TokenNode, TokenProps};

#[autoprops]
#[component]
pub fn TextArea(
    node_ref: NodeRef,
    onblur: Callback<FocusEvent>,
    onkeydown: Callback<KeyboardEvent>,
    onkeyup: Callback<KeyboardEvent>,
    tokens: IArray<TokenProps>,
    char_count: usize,
    max_char_count: usize,
    error: bool,
) -> Html {
    {
        let node_ref = node_ref.clone();
        use_effect_with((), move |()| {
            let node = node_ref.get().unwrap();
            focus(&node);
        });
    }

    let keyed_tokens = tokens.iter().enumerate();

    let class = classes!(
        if error {
            "border-red-600 dark:border-red-400"
        } else {
            "border-gray-300 dark:border-gray-700 focus:border-blue-600 dark:focus:border-blue-400"
        },
        "text-3xl",
        "whitespace-pre-wrap",
        "break-all",
        "font-[SimBraille]",
        "px-3",
        "py-2",
        "bg-gray-200",
        "dark:bg-gray-800",
        "rounded-lg",
        "shadow",
        "border",
        "focus:outline-none",
        "overflow-y-scroll",
        "scrollbar-thin",
        "relative",
        "h-full"
    );

    html! {
        <div class="relative">
            <pre
                ref={node_ref}
                {class}
                {onblur}
                {onkeydown}
                {onkeyup}
                onbeforeinput="return false;"
                contenteditable=true
                spellcheck=false
                autocapitalize="off"
                autocorrect="off"
            >
                for (key, props) in keyed_tokens {
                    <TokenNode {key} ..props.clone() />
                }
                <br />
            </pre>
            <div class="text-sm absolute bottom-2 right-2 px-2 py-1 backdrop-blur rounded-lg bg-gray-200/60 dark:bg-gray-800/60 ">
                { format!("{}/{}", char_count, max_char_count) }
            </div>
        </div>

    }
}
