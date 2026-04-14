use implicit_clone::ImplicitClone;
use implicit_clone::unsync::{IArray, IString};
use yew::prelude::*;

use crate::core::{Token, TokenType};
use crate::node::{scroll_into_view, select_node, toggle_class};

fn toggle_hover_cb<T>(node_ref: NodeRef, enabled: bool) -> Callback<T> {
    Callback::from(move |_| {
        let node = node_ref.get().unwrap();
        toggle_class(&node, "hovered", enabled);
        scroll_into_view(&node);
    })
}

fn select_node_cb<T>(node_ref: NodeRef) -> Callback<T> {
    Callback::from(move |_| {
        let node = node_ref.get().unwrap();
        select_node(&node);
    })
}

fn create_io_token(
    tokens: (&Token, &Token),
) -> (TokenNodeProps, TokenNodeProps) {
    let (input, output) = tokens;
    let input_ref = NodeRef::default();
    let output_ref = NodeRef::default();

    let input_token = yew::props!(TokenNodeProps {
        value: input.value.clone(),
        token_type: input.token_type,
        node_ref: input_ref.clone(),
        onmouseover: toggle_hover_cb(output_ref.clone(), true),
        onmouseout: toggle_hover_cb(output_ref.clone(), false),
    });
    let output_token = yew::props!(TokenNodeProps {
        value: output.value.clone(),
        token_type: output.token_type,
        node_ref: output_ref,
        onmouseover: toggle_hover_cb(input_ref.clone(), true),
        onmouseout: toggle_hover_cb(input_ref.clone(), false),
        onclick: select_node_cb(input_ref),
    });

    (input_token, output_token)
}

pub fn create_io_tokens(
    input: &[Token],
    translated: &[Token],
) -> (IArray<TokenNodeProps>, IArray<TokenNodeProps>) {
    let (input_tokens, output_tokens): (Vec<_>, Vec<_>) =
        input.iter().zip(translated).map(create_io_token).unzip();
    (input_tokens.into(), output_tokens.into())
}

#[derive(Properties, Clone, ImplicitClone, PartialEq)]
pub struct TokenNodeProps {
    pub node_ref: NodeRef,
    pub value: IString,
    pub token_type: TokenType,
    #[prop_or_default]
    pub title: IString,
    #[prop_or_default]
    pub onmouseover: Callback<MouseEvent>,
    #[prop_or_default]
    pub onmouseout: Callback<MouseEvent>,
    #[prop_or_default]
    pub onclick: Callback<MouseEvent>,
}

#[component]
pub fn TokenNode(props: &TokenNodeProps) -> Html {
    let TokenNodeProps {
        node_ref,
        value,
        token_type,
        onmouseover,
        onmouseout,
        onclick,
        title,
    } = props;

    html! {
        <span
            class="token"
            ref={node_ref}
            data-type={token_type.to_string()}
            {title}
            {onmouseover}
            {onmouseout}
            {onclick}
        >
            { value }
        </span>
    }
}
