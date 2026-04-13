use implicit_clone::unsync::IString;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct NavButtonProps {
    #[prop_or_default]
    pub children: Html,
    #[prop_or_default]
    pub title: IString,
    #[prop_or_default]
    pub onclick: Callback<MouseEvent>,
}

#[component]
pub fn NavButton(props: &NavButtonProps) -> Html {
    let NavButtonProps {
        children,
        title,
        onclick,
    } = props;
    html! { <button class="nav-button" {title} {onclick}>{ children }</button> }
}
