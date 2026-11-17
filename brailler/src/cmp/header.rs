use implicit_clone::unsync::IArray;
use yew::prelude::*;
use yew_autoprops::autoprops;
use yew_hooks::use_theme;
use yew_router::prelude::*;

use crate::cmp::{InlineButton, MobileNav, Nav};
use crate::core::Route;

pub static HEADER_LINKS: [Route; 1] = [Route::Home];
pub const LOGO_PATH: &str = "assets/images/favicon.png";

#[autoprops]
#[component]
pub fn Header() -> Html {
    let mobile_open = use_state(|| false);
    let theme = use_theme("theme".to_string());
    let links = HEADER_LINKS.into_iter().collect::<IArray<_>>();

    let toggle_mobile = {
        let mobile_open = mobile_open.clone();
        Callback::from(move |()| mobile_open.set(!*mobile_open))
    };

    let toggle_theme = {
        let theme = theme.clone();
        Callback::from(move |()| theme.toggle())
    };

    html! {
        <header
            class="fixed top-0 inset-x-0 z-40 bg-secondary/60 backdrop-blur border-b border-muted shadow-lg"
        >
            <div
                class="grid grid-cols-[1fr_3fr_1fr] h-16 items-center max-w-6xl mx-auto px-4 sm:px-6"
            >
                <div class="flex justify-start col-span-2 md:col-auto">
                    <Link<Route> to={Route::Home}>
                        <img src={LOGO_PATH} class="h-8" />
                    </Link<Route>>
                </div>
                <Nav links={links.clone()} />
                <div class="flex justify-end gap-3">
                    <InlineButton
                        class="w-9 h-9 text-lg"
                        onclick={toggle_theme}
                    >
                        { if theme.is_dark() { "" } else { "" } }
                    </InlineButton>
                    <InlineButton
                        class="w-9 h-9 text-2xl md:hidden"
                        onclick={&toggle_mobile}
                    >
                        { if *mobile_open { "" } else { "󰍜" } }
                    </InlineButton>
                </div>
            </div>
            if *mobile_open {
                <MobileNav {links} {toggle_mobile} />
            }
        </header>
    }
}
