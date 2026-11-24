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

    let class = classes!((to == cur_route).then_some("underline"), "text-lg");

    let onclick = { Callback::from(move |()| navigator.push(&to)) };

    html! {
        <Button
            {onclick}
            {class}
            color={BtnColor::Transparent}
            value={to.to_string()}
        />
    }
}
