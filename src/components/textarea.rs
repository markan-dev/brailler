use implicit_clone::unsync::IArray;
use yew::prelude::*;

use crate::components::{TokenNode, TokenNodeProps};

#[derive(Properties, PartialEq)]
pub struct BrailleTextAreaProps {
    pub node_ref: NodeRef,
    pub onblur: Callback<FocusEvent>,
    pub onkeydown: Callback<KeyboardEvent>,
    pub onkeyup: Callback<KeyboardEvent>,
    pub tokens: IArray<TokenNodeProps>,
    pub is_error: bool,
}

#[component]
pub fn TextArea(props: &BrailleTextAreaProps) -> Html {
    let BrailleTextAreaProps {
        node_ref,
        onblur,
        onkeydown,
        onkeyup,
        tokens,
        is_error,
    } = props;

    let class = classes!("textarea", is_error.then_some("error"));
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
