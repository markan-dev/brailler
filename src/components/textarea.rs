use implicit_clone::unsync::IArray;
use stylist::yew::styled_component;
use yew::prelude::*;

use crate::components::{TokenNode, TokenProps, use_theme};
use crate::core::{BrailleNotation, Theme};

#[derive(Properties, PartialEq)]
pub struct TextAreaProps {
    pub node_ref: NodeRef,
    pub onblur: Callback<FocusEvent>,
    pub onkeydown: Callback<KeyboardEvent>,
    pub onkeyup: Callback<KeyboardEvent>,
    pub tokens: IArray<TokenProps>,
    pub is_error: bool,
}

#[styled_component]
pub fn TextArea(props: &TextAreaProps) -> Html {
    let TextAreaProps {
        node_ref,
        onblur,
        onkeydown,
        onkeyup,
        tokens,
        is_error,
    } = props;

    let notation = use_context::<BrailleNotation>().unwrap();
    let notation_color = notation.cfg().color;

    let theme = use_theme();
    let Theme {
        braille_font_family,
        border_color,
        box_shadow,
        error_color,
        scrollbar,
        ..
    } = theme.cfg();

    let class = css!(
        r#"
        	font-size: 2rem;
        	font-family: ${braille_font_family};
        	padding: 0.5rem;
        	margin: 0;
            border: 2px solid ${border_color};
        	box-shadow: ${box_shadow};
        	white-space: pre-wrap;
        	word-wrap: break-word;
        	overflow-y: scroll;
        	outline: none;
        	cursor: default;
        	scrollbar-color: ${scrollbar};
        	scrollbar-width: thin;

            :focus-visible {
            	border-color: ${focus_color};
            }
        "#,
        braille_font_family = braille_font_family,
        border_color = border_color,
        box_shadow = box_shadow,
        scrollbar = scrollbar,
        focus_color = if *is_error {
            error_color
        } else {
            notation_color
        }
    );

    let keyed_tokens = tokens.iter().enumerate();

    html! {
        <pre
            ref={node_ref}
            {class}
            {onblur}
            {onkeydown}
            {onkeyup}
            onbeforeinput="return false;"
            autofocus=true
            contenteditable=true
            spellcheck=false
            autocapitalize="off"
            autocorrect="off"
        >
            for (key, props) in keyed_tokens {
                <TokenNode {key} ..props.clone() />
            }
            <br />
        </pre>
    }
}
