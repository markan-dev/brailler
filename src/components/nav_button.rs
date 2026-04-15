use implicit_clone::unsync::IString;
use stylist::yew::styled_component;
use yew::prelude::*;

use crate::components::use_theme;
use crate::core::{BrailleNotation, Theme};

#[derive(Properties, PartialEq)]
pub struct NavButtonProps {
    #[prop_or_default]
    pub children: Html,
    #[prop_or_default]
    pub title: IString,
    #[prop_or_default]
    pub onclick: Callback<MouseEvent>,
}

#[styled_component]
pub fn NavButton(props: &NavButtonProps) -> Html {
    let NavButtonProps {
        children,
        title,
        onclick,
    } = props;

    let notation = use_context::<BrailleNotation>().unwrap();
    let notation_color = notation.cfg().color;

    let theme = use_theme();
    let Theme {
        border_color,
        bg_color,
        ..
    } = theme.cfg();

    let class = css!(
        r#"
        	width: ${size};
        	height: ${size};
        	background-color: ${notation_color};
            border: 2px solid ${border_color};
        	color: ${bg_color};
        	outline: none;
        	cursor: pointer;
        	padding: 0;
        	font-size: 2rem;
        	font-family: inherit;

            :hover {
            	color: ${border_color};
            }

            :focus-visible {
            	outline: 2px solid ${notation_color};
            }
        "#,
        size = "3rem",
        notation_color = notation_color,
        bg_color = bg_color,
        border_color = border_color,
    );

    html! { <button {class} {title} {onclick}>{ children }</button> }
}
