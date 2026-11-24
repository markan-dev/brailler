use yew::prelude::*;
use yew_autoprops::autoprops;

use crate::cmp::{BtnColor, BtnSize, Button};

#[autoprops]
#[component]
pub fn BrailleDot(id: usize, pressed: bool, onclick: Callback<()>) -> Html {
    let color = if pressed {
        BtnColor::Active
    } else {
        BtnColor::Inversed
    };

    html! {
        <Button
            {color}
            {onclick}
            value={id.to_string()}
            no_focus=true
            class="text-lg"
            size={BtnSize::Square}
        />
    }
}
