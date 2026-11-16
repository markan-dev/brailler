use yew::prelude::*;
use yew_autoprops::autoprops;

use crate::cmp::Anchor;

const AUTHOR: &str = "Marek Kandulski";
static FOOTER_LINKS: [(&str, &str); 2] = [
    ("Matrix", "https://matrix.to/#/@supersas:matrix.org"),
    ("Codeberg", "https://codeberg.org/markan"),
];

#[autoprops]
#[component]
pub fn Footer() -> Html {
    html! {
        <footer
            class="w-full mb-[9.5rem] lg:mb-0 bg-secondary text-foreground/60 px-4 py-10 text-sm"
        >
            <ul class="flex flex-col sm:flex-row items-center justify-center gap-3">
                <li>
                    <strong>{ AUTHOR }</strong>
                </li>
                for (value, href) in FOOTER_LINKS {
                    <li>{ "·" }</li>
                    <li>
                        <Anchor {href}>{ value }</Anchor>
                    </li>
                }
            </ul>
        </footer>
    }
}
