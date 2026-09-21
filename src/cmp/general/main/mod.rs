use yew::prelude::*;
use yew_autoprops::autoprops;

#[autoprops]
#[component]
pub fn Main(#[prop_or_default] children: Html) -> Html {
    html! {
        <main class="container mx-auto px-6 py-16 min-h-screen">
            { children }
        </main>
    }
}
