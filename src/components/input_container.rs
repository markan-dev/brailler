use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct InputContainerProps {
    #[prop_or_default]
    pub children: Html,
}

#[component]
pub fn InputContainer(props: &InputContainerProps) -> Html {
    let InputContainerProps { children } = props;
    html! { <section class="input-container">{ children }</section> }
}
