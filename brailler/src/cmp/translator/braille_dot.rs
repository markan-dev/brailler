use implicit_clone::unsync::IString;
use yew::prelude::*;
use yew_autoprops::autoprops;

use crate::cmp::{BtnColor, BtnSize, Button};

#[autoprops]
#[component]
pub fn BrailleDot(
    id: usize,
    name: IString,
    pressed: bool,
    onclick: Callback<()>,
) -> Html {
    let color = if pressed {
        BtnColor::Active
    } else {
        BtnColor::Inversed
    };

    let value = if pressed {
        &id.to_string()
    } else {
        &name.to_uppercase()
    };

    html! {
        <Button
            {color}
            {onclick}
            no_focus=true
            class="lg:pointer-events-none"
            size={BtnSize::Square}
        >
            <span class="lg:hidden">{ id }</span>
            <span class="hidden lg:inline">{ value }</span>
        </Button>
    }
}
