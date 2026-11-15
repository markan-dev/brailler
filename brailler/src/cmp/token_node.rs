use std::rc::Rc;

use braille_parser::token::{TStyle, TType, Token};
use wasm_bindgen::UnwrapThrowExt;
use web_sys::HtmlTextAreaElement;
use yew::prelude::*;
use yew_autoprops::autoprops;

use crate::core::node::{focus, set_selection_end, set_selection_start};

#[autoprops]
#[component]
pub fn TokenNode(token: Rc<Token>, textarea_ref: NodeRef) -> Html {
    let onclick = (token.type_ != TType::Whitespace).then(|| {
        let token = token.clone();
        Callback::from(move |_| {
            let textarea =
                textarea_ref.cast::<HtmlTextAreaElement>().unwrap_throw();
            focus(&textarea);
            set_selection_start(&textarea, token.position as u32);
            set_selection_end(&textarea, (token.position + 1) as u32);
        })
    });

    let class = classes!(
        (token.type_ == TType::Unknown).then_some("text-danger"),
        (token.type_ != TType::Whitespace)
            .then_some("cursor-pointer hover:bg-primary hover:text-background"),
        (token.style == TStyle::Italic).then_some("italic"),
    );

    let value = match token.type_ {
        TType::Unknown => "#",
        TType::ParenL => "(",
        TType::ParenR => ")",
        TType::Verse => "\n",
        _ => &token.value,
    };

    html! { <span {class} {onclick}>{ value }</span> }
}
