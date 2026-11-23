use implicit_clone::unsync::IArray;
use yew::prelude::*;
use yew_autoprops::autoprops;
use yew_router::prelude::*;

use crate::core::Route;
use crate::cmp::{BtnColor, BtnSize, Button};

#[autoprops]
#[component]
pub fn MobileNav(links: IArray<Route>, toggle_mobile: Callback<()>) -> Html
{
    html! {
        <nav class="md:hidden p-4">
            <ul class="flex flex-col gap-2">
                for route in links.iter() {
                    <li>
                        <Link<Route> key={route.to_string()} to={route}>
                            <Button
                                color={BtnColor::Transparent}
                                size={BtnSize::Wide}
                                class="text-2xl"
                                onclick={&toggle_mobile}
                            >
                                { route.to_string() }
                            </Button>
                        </Link<Route>>
                    </li>
                }
            </ul>
        </nav>
    }
}
