use tw_merge::tw_merge;
use yew::prelude::*;
use yew_autoprops::autoprops;

#[autoprops]
#[component]
pub fn Box(
    #[prop_or_default] children: Html,
    #[prop_or_default] class: Classes,
) -> Html {
    let class = tw_merge!(
        "px-3",
        "py-1",
        "bg-secondary",
        "rounded-lg",
        "border",
        "border-muted",
        "shadow",
        &class.to_string(),
    );

    html! { <div {class}>{ children }</div> }
}
