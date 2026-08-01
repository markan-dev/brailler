use yew::prelude::*;

#[derive(PartialEq, Properties)]
pub struct NavButtonProps {
    #[prop_or_default]
    pub class: Classes,
    #[prop_or_default]
    pub onclick: Callback<MouseEvent>,
    #[prop_or_default]
    pub children: Html,
}

#[component]
pub fn NavButton(props: &NavButtonProps) -> Html {
    let NavButtonProps {
        class,
        onclick,
        children,
    } = props;

    let class = classes!(
        class,
        "inline-block",
        "text-3xl",
        "overflow-hidden",
        "w-9",
        "h-9",
        "rounded-lg",
        "hover:bg-gray-300/60",
        "dark:hover:bg-gray-700/60",
    );

    html! { <button {onclick} {class}>{ children }</button> }
}
