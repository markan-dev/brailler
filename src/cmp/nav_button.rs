use yew::prelude::*;
use yew_autoprops::autoprops;

#[autoprops]
#[component]
pub fn NavButton(
    #[prop_or_default] class: Classes,
    #[prop_or_default] onclick: Callback<MouseEvent>,
    #[prop_or_default] children: Html,
) -> Html {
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
