use stylist::yew::styled_component;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct InputContainerProps {
    #[prop_or_default]
    pub children: Html,
}

#[styled_component]
pub fn InputContainer(props: &InputContainerProps) -> Html {
    let InputContainerProps { children } = props;

    let class = css!(
        r#"
        	display: grid;
        	grid-template-columns: 1fr auto 1fr;
        	grid-auto-rows: 50vh;
        	gap: 1rem;
        "#
    );

    html! { <section {class}>{ children }</section> }
}
