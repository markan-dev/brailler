use implicit_clone::unsync::IArray;
use yew::prelude::*;
use yew_autoprops::autoprops;
use yew_router::prelude::*;

use crate::cmp::InlineButton;
use crate::core::Route;

#[autoprops]
#[component]
pub fn MobileNav(links: IArray<Route>, toggle_mobile: Callback<()>) -> Html
{
    html! {
        <nav class="md:hidden p-4 flex flex-col gap-2">
            <ul>
                for route in links.iter() {
                    <li>
                        <Link<Route> key={route.to_string()} to={route}>
                            <InlineButton
                                class="px-3 py-2 w-full text-2xl"
                                onclick={&toggle_mobile}
                            >
                                { route.to_string() }
                            </InlineButton>
                        </Link<Route>>
                    </li>
                }
            </ul>
        </nav>
    }
}
