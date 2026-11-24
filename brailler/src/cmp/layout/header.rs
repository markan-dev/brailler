use implicit_clone::unsync::IArray;
use yew::prelude::*;
use yew_autoprops::autoprops;
use yew_hooks::{use_bool_toggle, use_theme};
use yew_router::prelude::*;

use crate::cmp::layout::{MobileNav, Nav};
use crate::cmp::{BtnColor, BtnSize, Button};
use crate::core::Route;

pub static HEADER_LINKS: [Route; 1] = [Route::Home];
pub const LOGO_PATH: &str = "assets/images/favicon.png";

#[autoprops]
#[component]
pub fn Header() -> Html {
    let links = HEADER_LINKS.into_iter().collect::<IArray<_>>();
    let mobile_open = use_bool_toggle(false);
    let theme = use_theme("theme".to_string());

    let toggle_mobile = use_callback(mobile_open.clone(), |(), mobile_open| {
        mobile_open.toggle();
    });
    let toggle_theme = use_callback(theme.clone(), |(), theme| theme.toggle());

    html! {
        <header
            class="fixed top-0 inset-x-0 z-40 bg-secondary/60 backdrop-blur border-b border-muted shadow-lg"
        >
            <div
                class="grid grid-cols-[1fr_3fr_1fr] h-16 items-center max-w-6xl mx-auto px-4 sm:px-6"
            >
                <div class="flex justify-start col-span-2 md:col-auto">
                    <Link<Route>
                        to={Route::Home}
                        classes="p-1 focus-visible:border-primary border border-transparent rounded-lg"
                    >
                        <img src={LOGO_PATH} class="h-8" />
                    </Link<Route>>
                </div>
                <Nav links={&links} />
                <div class="flex justify-end gap-3">
                    <Button
                        size={BtnSize::Square}
                        color={BtnColor::Transparent}
                        class="text-3xl"
                        onclick={toggle_theme}
                        value={if theme.is_dark() { "" } else { "" }}
                    />
                    <Button
                        size={BtnSize::Square}
                        color={BtnColor::Transparent}
                        class="text-3xl md:hidden"
                        onclick={&toggle_mobile}
                        value={if *mobile_open { "" } else { "󰍜" }}
                    />
                </div>
            </div>
            if *mobile_open {
                <MobileNav {links} {toggle_mobile} />
            }
        </header>
    }
}
