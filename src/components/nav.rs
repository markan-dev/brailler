use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct NavProps {
    #[prop_or_default]
    pub children: Html,
}

#[component]
pub fn Nav(props: &NavProps) -> Html {
    let NavProps { children } = props;
    html! { <nav class="nav">{ children }</nav> }
}
