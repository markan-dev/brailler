use yew::prelude::*;

use crate::config::{HOST_PATHNAME, LOGO_URL, NAV_LINKS};
use crate::cmp::general::{NavButton, use_theme};

#[component]
pub fn Header() -> Html {
    let mobile_open = use_state(|| false);
    let theme = use_theme().unwrap();

    let toggle_mobile = {
        let mobile_open = mobile_open.clone();
        Callback::from(move |_| mobile_open.set(!*mobile_open))
    };

    let toggle_theme = {
        let theme = theme.clone();
        Callback::from(move |_| {
            let new_theme = theme.cycle_next();
            theme.set(new_theme);
        })
    };

    html! {
        <header
            class="fixed inset-x-0 top-0 z-40 bg-gray-100/60 dark:bg-gray-900/60 backdrop-blur border-b border-gray-300 dark:border-gray-700 shadow overflow-y-auto max-h-screen"
        >
            <div
                class="grid grid-cols-2 md:grid-cols-3 h-16 items-center max-w-6xl mx-auto px-4 sm:px-6"
            >
                <div class="flex justify-start">
                    <a
                        href={HOST_PATHNAME}
                        class="px-2 py-1 rounded flex items-center gap-3 overflow-hidden"
                    >
                        <img class="w-8 h-8" src={LOGO_URL} />
                        <div class="truncate font-semibold text-lg">
                            { "Brailler" }
                        </div>
                    </a>
                </div>
                <nav class="hidden md:flex justify-center gap-6">
                for (name, href) in NAV_LINKS.iter() {
                    <a
                        key={*name}
                        href={*href}
                        class="p-2 hover:underline hover:text-accent-light rounded"
                    >
                        { name }
                    </a>
                }
                </nav>
                <div class="flex justify-end gap-3">
                    <NavButton onclick={toggle_theme}>
                        { theme.icon() }
                    </NavButton>
                    <NavButton class="md:hidden" onclick={&toggle_mobile}>
                        { if *mobile_open { "" } else { "󰍜" } }
                    </NavButton>
                </div>
            </div>
            if *mobile_open {
                <div class="md:hidden p-4 flex flex-col gap-2">
                    for (name, href) in NAV_LINKS.iter() {
                        <a
                            key={*name}
                            href={*href}
                            onclick={&toggle_mobile}
                            class="block text-2xl px-3 py-2 rounded-lg hover:bg-gray-300/60 dark:hover:bg-gray-700/60"
                        >
                            { name }
                        </a>
                    }
                </div>
            }
        </header>
    }
}
