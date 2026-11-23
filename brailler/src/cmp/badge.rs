use tw_merge::tw_merge;
use yew::prelude::*;
use yew_autoprops::autoprops;

#[autoprops]
#[component]
pub fn Badge(
    #[prop_or_default] children: Html,
    #[prop_or_default] class: Classes,
) -> Html {
    let class = tw_merge!(
        "text-sm",
        "px-3",
        "py-1",
        "rounded-full",
        "bg-background/60",
        "backdrop-blur",
        "select-none",
        "shadow",
        &class.to_string(),
    );

    html! { <span {class}>{ children }</span> }
}
