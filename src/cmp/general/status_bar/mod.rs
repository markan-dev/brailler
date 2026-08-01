use implicit_clone::unsync::IString;
use yew::prelude::*;

use crate::cmp::general::{Select, use_notation};
use crate::core::BrailleNotation;

#[derive(Properties, PartialEq, Eq)]
pub struct StatusBarProps {
    pub pressed_key_count: usize,
    pub invalid_key: IString,
}

#[component]
pub fn StatusBar(props: &StatusBarProps) -> Html {
    let StatusBarProps {
        pressed_key_count,
        invalid_key,
    } = props;

    let notation = use_notation().unwrap();

    let onchange = {
        let notation = notation.clone();
        Callback::from(move |_| {
            notation.set(notation.cycle_next());
        })
    };

    let class = classes!(
        if invalid_key.is_empty() {
            "border border-gray-300 dark:border-gray-700 bg-gray-200 dark:bg-gray-800"
        } else {
            "bg-red-600 dark:bg-red-400 text-gray-100 dark:text-gray-900"
        },
        "grow",
        "px-2",
        "flex",
        "items-center",
        "rounded-lg",
        "shadow",
    );

    let text = if invalid_key.is_empty() {
        format!("Naciśnięto {pressed_key_count} klawiszy")
    } else {
        let key = invalid_key.to_uppercase();
        format!("Naciśnięto niepoprawny klawisz -> {key}")
    };

    html! {
        <div class="flex gap-2">
            <Select<BrailleNotation> value={*notation} {onchange} />
            <div {class}>{ text }</div>
        </div>
    }
}
