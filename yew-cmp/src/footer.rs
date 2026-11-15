use implicit_clone::unsync::{IArray, IString};
use yew::prelude::*;
use yew_autoprops::autoprops;

use crate::Anchor;

#[autoprops]
#[component]
pub fn Footer(
    author: IString,
    links: IArray<(&'static str, &'static str)>,
) -> Html {
    html! {
        <footer
            class="w-full mb-[9.5rem] lg:mb-0 bg-secondary text-foreground/60 px-4 py-10 text-sm"
        >
            <ul class="flex flex-col sm:flex-row items-center justify-center gap-3">
                <li>
                    <strong>{ author }</strong>
                </li>
                for (value, href) in links {
                    <li>{ "·" }</li>
                    <li>
                        <Anchor {href}>{ value }</Anchor>
                    </li>
                }
            </ul>
        </footer>
    }
}
