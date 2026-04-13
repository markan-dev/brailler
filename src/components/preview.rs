use implicit_clone::unsync::IArray;
use yew::prelude::*;

use crate::components::{TokenNode, TokenNodeProps};

#[derive(Properties, PartialEq)]
pub struct PreviewProps {
    pub tokens: IArray<TokenNodeProps>,
}

#[component]
pub fn Preview(props: &PreviewProps) -> Html {
    let PreviewProps { tokens } = props;
    let keyed_tokens = tokens.iter().enumerate();
    html! {
        <pre tabindex="-1" class="preview">
            for (key, props) in keyed_tokens {
                <TokenNode {key} title="Zaznacz" ..props.clone() />
            }
        </pre>
    }
}
