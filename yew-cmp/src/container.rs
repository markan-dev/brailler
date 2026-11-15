use tw_merge::tw_merge;
use yew::prelude::*;
use yew_autoprops::autoprops;

#[autoprops]
#[component]
pub fn Container(
    #[prop_or_default] children: Html,
    #[prop_or_default] class: Classes,
) -> Html {
    let class =
        tw_merge!("mx-auto", "max-w-6xl", "grid", "gap-6", &class.to_string());

    html! { <div {class}>{ children }</div> }
}
