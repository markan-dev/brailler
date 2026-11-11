use wasm_bindgen::UnwrapThrowExt;
use web_sys::HtmlTextAreaElement;
use yew::prelude::*;
use yew_autoprops::autoprops;

use crate::core::node::{focus, set_selection_end, set_selection_start};
use crate::core::{TStyle, TType, Token};

#[autoprops]
#[component]
pub fn TokenNode(token: Token, textarea_ref: NodeRef) -> Html {
    let onclick = if token.type_ == TType::Whitespace {
        Callback::from(|_| {})
    } else {
        Callback::from(move |_| {
            let textarea =
                textarea_ref.cast::<HtmlTextAreaElement>().unwrap_throw();
            focus(&textarea);
            set_selection_start(&textarea, token.position as u32);
            set_selection_end(&textarea, (token.position + 1) as u32);
        })
    };

    let class = classes!(
        (token.type_ == TType::Unknown)
            .then_some("text-red-600 dark:text-red-400"),
        (token.type_ != TType::Whitespace)
            .then_some("cursor-pointer hover:bg-blue-500 hover:text-gray-50"),
        (token.style == TStyle::Italic).then_some("italic"),
    );

    html! { <span {class} {onclick}>{ token.value }</span> }
}
