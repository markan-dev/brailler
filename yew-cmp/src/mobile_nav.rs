use implicit_clone::ImplicitClone;
use implicit_clone::unsync::IArray;
use yew::prelude::*;
use yew_autoprops::autoprops;
use yew_router::prelude::*;

use crate::InlineButton;

#[autoprops]
#[component]
pub fn MobileNav<T>(links: IArray<T>, toggle_mobile: Callback<()>) -> Html
where
    T: Routable + ToString + ImplicitClone + 'static,
{
    html! {
        <nav class="md:hidden p-4 flex flex-col gap-2">
            <ul>
                for route in links.iter() {
                    <li>
                        <Link<T> key={route.to_string()} to={route}>
                            <InlineButton
                                class="px-3 py-2 w-full"
                                onclick={&toggle_mobile}
                            >
                                { route.to_string() }
                            </InlineButton>
                        </Link<T>>
                    </li>
                }
            </ul>
        </nav>
    }
}
