use stylist::yew::{Global, styled_component};
use yew::prelude::*;

use crate::components::use_theme;
use crate::core::Theme;

#[styled_component]
pub fn GlobalStyle() -> Html {
    let theme = use_theme();
    let Theme {
        font_family,
        font_color,
        bg_color,
        border_color,
        ..
    } = theme.cfg();

    let css = css!(
        r#"
            body {
            	margin: 0;
            	min-height: 100vh;
            	display: flex;
            	flex-flow: column;
            	font-family: ${font_family};
            	color: ${font_color};
            	font-weight: 500;
            	background-color: ${bg_color};
            }

            *,
            *::after,
            *::before {
            	box-sizing: border-box;
            }

            ::selection {
            	background-color: ${border_color};
            	color: ${font_color};
            }
        "#,
        font_family = font_family,
        font_color = font_color,
        bg_color = bg_color,
        border_color = border_color,
    );

    html! { <Global {css} /> }
}
