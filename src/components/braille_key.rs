use implicit_clone::unsync::IString;
use stylist::yew::styled_component;
use yew::prelude::*;

use crate::{components::use_theme, core::Theme};

#[derive(Properties, PartialEq, Eq)]
pub struct BrailleKeyProps {
    pub name: IString,
    pub pressed: bool,
}

#[styled_component]
pub fn BrailleKey(props: &BrailleKeyProps) -> Html {
    let BrailleKeyProps { name, pressed } = props;

    let theme = use_theme();
    let Theme {
        border_color,
        bg_color,
        font_color,
        box_shadow,
        error_color,
        ..
    } = theme.cfg();

    let class = css!(
        r#"
            border: 2px solid ${border_color};
            border-radius: 50%;
            box-shadow: ${box_shadow};
            user-select: none;
            display: grid;
            place-content: center;
            font-size: 1rem;
            font-weight: bold;
            background-color: ${bg_color};
            color: ${color};
        "#,
        border_color = border_color,
        box_shadow = box_shadow,
        bg_color = if *pressed { error_color } else { bg_color },
        color = if *pressed { bg_color } else { font_color },
    );

    html! { <div {class}>{ name.to_uppercase() }</div> }
}
