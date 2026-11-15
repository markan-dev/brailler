use implicit_clone::ImplicitClone;
use implicit_clone::unsync::{IArray, IString};
use yew::prelude::*;
use yew_autoprops::autoprops;
use yew_hooks::use_theme;
use yew_router::prelude::*;

use crate::{InlineButton, MobileNav, Nav};

#[autoprops]
#[component]
pub fn Header<T>(logo_src: IString, logo_route: T, links: IArray<T>) -> Html
where
    T: Routable + ToString + ImplicitClone + Default + 'static,
{
    let mobile_open = use_state(|| false);
    let theme = use_theme("theme".to_string());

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
                    <Link<T> to={logo_route}>
                        <img src={logo_src} class="h-8" />
                    </Link<T>>
                </div>
                <Nav<T> links={links.clone()} />
                <div class="flex justify-end gap-3">
                    <InlineButton class="w-9" onclick={toggle_theme}>
                        { if theme.is_dark() { "" } else { "" } }
                    </InlineButton>
                    <InlineButton
                        class="w-9 md:hidden"
                        onclick={&toggle_mobile}
                    >
                        { if *mobile_open { "" } else { "󰍜" } }
                    </InlineButton>
                </div>
            </div>
            if *mobile_open {
                <MobileNav<T> {links} {toggle_mobile} />
            }
        </header>
    }
}
