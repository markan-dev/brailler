use implicit_clone::unsync::IString;
use yew::prelude::*;
use yew_autoprops::autoprops;

use crate::cmp::translator::use_notation;
use crate::cmp::{Box, Select};
use crate::core::BrailleNotation;

#[autoprops]
#[component]
pub fn TranslatorStatusBar(
    pressed_key_count: usize,
    invalid_key: IString,
) -> Html {
    let notation = use_notation().unwrap();

    let onchange = use_callback(notation.clone(), |selected, notation| {
        notation.set(selected);
    });

    let text = if invalid_key.is_empty() {
        format!("Naciśnięto klawiszy {pressed_key_count}")
    } else {
        format!("Nieprawidłowy klawisz {}", invalid_key.to_uppercase())
    };

    let class = classes!(
        (!invalid_key.is_empty()).then_some("text-danger border-danger"),
        "hidden",
        "xl:flex",
        "items-center",
        "grow",
    );

    html! {
        <div class="flex gap-2 row-start-2 lg:row-start-auto">
            <Select<BrailleNotation>
                class="grow xl:flex-none"
                value={*notation}
                {onchange}
            />
            <Box {class}>{ text }</Box>
        </div>
    }
}
