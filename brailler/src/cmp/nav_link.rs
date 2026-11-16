use yew::prelude::*;
use yew_autoprops::autoprops;
use yew_router::hooks::{use_navigator, use_route};

use crate::cmp::Button;
use crate::core::Route;

#[autoprops]
#[component]
pub fn NavLink(to: Route) -> Html {
    let navigator = use_navigator().unwrap();
    let cur_route = use_route().unwrap_or_default();

    let class = classes!(
        (to != cur_route)
            .then_some("bg-background text-foreground border-muted"),
        "hover:bg-primary",
        "hover:border-primary",
        "hover:text-background",
    );

    let onclick = { Callback::from(move |()| navigator.push(&to)) };

    html! { <Button {onclick} {class}>{ to.to_string() }</Button> }
}
