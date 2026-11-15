use tw_merge::tw_merge;
use yew::prelude::*;
use yew_autoprops::autoprops;

#[autoprops]
#[component]
pub fn Separator(#[prop_or_default] class: Classes) -> Html {
    let class = tw_merge!("h-px", "bg-muted", "border-0", &class.to_string());

    html! { <hr {class} /> }
}
