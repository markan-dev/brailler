use implicit_clone::unsync::IString;
use stylist::yew::styled_component;
use yew::prelude::*;

use crate::{components::use_theme, core::Theme};

#[derive(Properties, PartialEq, Eq)]
pub struct TitleProps {
    pub default: IString,
    pub hover: IString,
}

#[styled_component]
pub fn Title(props: &TitleProps) -> Html {
    let TitleProps { default, hover } = props;

    let theme = use_theme();
    let Theme {
        braille_font_family,
        highlight_color,
        ..
    } = theme.cfg();

    let container_class = css!(
        r#"
        	display: flex;
        	align-items: center;
        	justify-content: center;
        	height: 2rem;
        	font-weight: normal;
        	cursor: default;
        	font-size: 2.2rem;
        "#
    );
    let text_class = css!(
        r#"
            .hover {
            	display: none;
            	font-family: ${braille_font_family};
            	color: ${highlight_color};
            	outline: 1px solid ${highlight_color};
            }

            :hover .hover {
            	display: initial;
            }

            :hover .default {
            	display: none;
            }
        "#,
        braille_font_family = braille_font_family,
        highlight_color = highlight_color,
    );

    html! {
        <div class={container_class}>
            <div class={text_class}>
                <span class="default">{ default }</span>
                <span class="hover">{ hover }</span>
            </div>
        </div>
    }
}
