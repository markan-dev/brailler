use implicit_clone::unsync::IString;
use yew::prelude::*;
use yew_autoprops::autoprops;

use crate::cmp::{Select, use_notation};
use crate::core::BrailleNotation;

#[autoprops]
#[component]
pub fn StatusBar(pressed_key_count: usize, invalid_key: IString) -> Html {
    let notation = use_notation().unwrap();

    let onchange = use_callback(notation.clone(), |selected, notation| {
        notation.set(selected);
    });

    let class = classes!(
        if invalid_key.is_empty() {
            "bg-gray-200 dark:bg-gray-800"
        } else {
            "bg-red-600 dark:bg-red-400 text-gray-900"
        },
        "border-2",
        "border-gray-900",
        "dark:border-gray-700",
        "grow",
        "px-2",
        "flex",
        "items-center",
        "rounded",
        "shadow",
    );

    let text = if invalid_key.is_empty() {
        format!("Naciśnięto {pressed_key_count} klawiszy")
    } else {
        format!("Naciśnięto niepoprawny klawisz -> {invalid_key}")
    };

    html! {
        <div class="flex gap-2">
            <Select<BrailleNotation> value={*notation} {onchange} />
            <div {class}>{ text }</div>
        </div>
    }
}
