use yew::prelude::*;
use yew_autoprops::autoprops;
use yew_hooks::use_theme;
use yew_router::prelude::*;

use crate::cmp::{NavButton};
use crate::core::Route;

#[autoprops]
#[component]
pub fn Header() -> Html {
    let mobile_open = use_state(|| false);
    let theme = use_theme("theme".to_string());
    let cur_route = use_route().unwrap_or_default();

    let toggle_mobile = {
        let mobile_open = mobile_open.clone();
        Callback::from(move |_| mobile_open.set(!*mobile_open))
    };

    let toggle_theme = {
        let theme = theme.clone();
        Callback::from(move |_| theme.toggle())
    };

let nav_links = [Route::Home];

    let link_cls = "text-lg px-2 py-px hover:text-gray-100 hover:dark:text-gray-900 hover:bg-blue-600 hover:dark:bg-blue-400";

    let cur_link_cls = "text-gray-100 dark:text-gray-900 bg-blue-600 dark:bg-blue-400";

    html! {
        <header
            class="fixed top-0 inset-x-0 z-40 bg-gray-100/60 dark:bg-gray-900/60 backdrop-blur border-b-2 border-gray-900 dark:border-gray-600 shadow-lg"
        >
            <div
                class="grid grid-cols-[1fr_3fr_1fr] h-16 items-center max-w-6xl mx-auto px-4 sm:px-6"
            >
                <div class="flex justify-start col-span-2 md:col-auto">
                    <Link<Route> to={Route::Home}>
                        <img src="assets/images/favicon.png" class="h-8" />
                    </Link<Route>>
                </div>
                <nav class="hidden md:flex justify-center gap-6">
                for route in nav_links {
                    <Link<Route>
                        key={route.to_string()}
                        to={route}
                        classes={classes!(
                            link_cls,
                            (route==cur_route).then_some(cur_link_cls)
                        )}
                    >
                        { route.to_string() }
                    </Link<Route>>
                }
                </nav>
                <div class="flex justify-end gap-3">
                    <NavButton onclick={toggle_theme}>
                        { if theme.is_dark() { "" } else { "" } }
                    </NavButton>
                    <NavButton class="md:hidden" onclick={&toggle_mobile}>
                        { if *mobile_open { "" } else { "󰍜" } }
                    </NavButton>
                </div>
            </div>
            if *mobile_open {
                <div class="md:hidden p-4 flex flex-col gap-2">
                    for route in nav_links {
                        <div onclick={&toggle_mobile}>
                            <Link<Route>
                                key={route.to_string()}
                                to={route}
                                classes="block text-2xl px-3 py-2 rounded hover:bg-gray-300/60 dark:hover:bg-gray-700/60"
                            >
                                { route.to_string() }
                            </Link<Route>>
                        </div>
                    }
                </div>
            }
        </header>
    }
}
