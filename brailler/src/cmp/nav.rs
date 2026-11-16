use implicit_clone::unsync::IArray;
use yew::prelude::*;
use yew_autoprops::autoprops;

use crate::cmp::NavLink;
use crate::core::Route;

#[autoprops]
#[component]
pub fn Nav(links: IArray<Route>) -> Html
{
    html! {
        <nav class="hidden md:block">
            <ul class="flex justify-center gap-6">
                for to in links {
                    <li>
                        <NavLink {to} />
                    </li>
                }
            </ul>
        </nav>
    }
}
