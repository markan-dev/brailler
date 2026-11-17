use braille_parser::token::{TStyle, TValue};
use yew::prelude::*;
use yew_autoprops::autoprops;

#[autoprops]
#[component]
pub fn TokenValue(value: &TValue, selected: bool) -> Html {
    let class = classes!(
        match value {
            TValue::Unknown => "text-danger",
            TValue::Text(_, TStyle::Italic) => "italic",
            TValue::Text(..) => "",
        },
        selected.then_some("bg-primary text-background")
    );

    let text = match value {
        TValue::Unknown => "#",
        TValue::Text(text, _) => text,
    };

    html! { <span {class}>{ text }</span> }
}
