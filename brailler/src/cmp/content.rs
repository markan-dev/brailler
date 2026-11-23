use yew::prelude::*;
use yew_autoprops::autoprops;

#[autoprops]
#[component]
pub fn Content(#[prop_or_default] children: Html) -> Html {
    html! {
        <main class="container relative mx-auto px-6 py-28 min-h-screen">
            { children }
        </main>
    }
}
