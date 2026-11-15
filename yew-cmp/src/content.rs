use tw_merge::tw_merge;
use yew::prelude::*;
use yew_autoprops::autoprops;

#[autoprops]
#[component]
pub fn Content(
    #[prop_or_default] children: Html,
    #[prop_or_default] class: Classes,
) -> Html {
    let class = tw_merge!(
        "container",
        "relative",
        "mx-auto",
        "px-6",
        "py-28",
        "min-h-screen",
        &class.to_string(),
    );

    html! { <main {class}>{ children }</main> }
}
