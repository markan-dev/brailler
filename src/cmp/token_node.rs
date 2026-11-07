use wasm_bindgen::UnwrapThrowExt;
use web_sys::HtmlTextAreaElement;
use yew::prelude::*;
use yew_autoprops::autoprops;

use crate::core::node::{focus, set_selection_end, set_selection_start};
use crate::core::{TStyle, TType, Token};

#[autoprops]
#[component]
pub fn TokenNode(token: Token, textarea_ref: NodeRef) -> Html {
    let onclick = use_callback((), move |_, ()| {
        let textarea =
            textarea_ref.cast::<HtmlTextAreaElement>().unwrap_throw();
        focus(&textarea);
        set_selection_start(&textarea, token.position as u32);
        set_selection_end(&textarea, (token.position + 1) as u32);
    });

    let class = classes!(
        if matches!(token.type_, TType::Unknown) {
            "text-red-600 dark:text-red-400"
        } else {
            ""
        },
        match token.style {
            TStyle::Normal => "",
            TStyle::Italic => "italic",
        },
        "hover:bg-blue-600",
        "dark:hover:bg-blue-400",
        "hover:text-gray-100",
    );

    html! { <span {class} {onclick}>{ token.value }</span> }
}
