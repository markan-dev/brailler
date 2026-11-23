use yew::prelude::*;
use yew_autoprops::autoprops;
use yew_router::hooks::{use_navigator, use_route};

use crate::cmp::{BtnColor, Button};
use crate::core::Route;

#[autoprops]
#[component]
pub fn NavLink(to: Route) -> Html {
    let navigator = use_navigator().unwrap();
    let cur_route = use_route().unwrap_or_default();

    let color = if to == cur_route {
        BtnColor::Active
    } else {
        BtnColor::Inversed
    };

    let onclick = { Callback::from(move |()| navigator.push(&to)) };

    html! { <Button {onclick} {color}>{ to.to_string() }</Button> }
}
