use implicit_clone::unsync::IArray;
use stylist::yew::styled_component;
use yew::prelude::*;

use crate::components::{TokenNode, TokenProps, use_theme};
use crate::core::Theme;

#[derive(Properties, PartialEq)]
pub struct PreviewProps {
    pub tokens: IArray<TokenProps>,
}

#[styled_component]
pub fn Preview(props: &PreviewProps) -> Html {
    let PreviewProps { tokens } = props;

    let theme = use_theme();
    let Theme {
        border_color,
        box_shadow,
        scrollbar,
        ..
    } = theme.cfg();

    let class = css!(
        r#"
        	font-size: 2rem;
        	padding: 0.5rem;
        	margin: 0;
            border: 2px solid ${border_color};
        	box-shadow: ${box_shadow};
        	white-space: pre-wrap;
        	word-wrap: break-word;
        	overflow-y: scroll;
        	cursor: default;
        	scrollbar-color: ${scrollbar};
        	scrollbar-width: thin;
        "#,
        border_color = border_color,
        box_shadow = box_shadow,
        scrollbar = scrollbar,
    );

    let keyed_tokens = tokens.iter().enumerate();

    html! {
        <pre tabindex="-1" {class}>
            for (key, props) in keyed_tokens {
                <TokenNode {key} title="Zaznacz" ..props.clone() />
            }
        </pre>
    }
}
