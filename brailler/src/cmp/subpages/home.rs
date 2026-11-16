use yew::prelude::*;

use crate::cmp::NotationProvider;
use crate::cmp::translator::Translator;

#[component]
pub fn Home() -> Html {
    html! {
        <NotationProvider>
            <h1 class="text-5xl text-center pb-12">{ "Brailler" }</h1>
            <Translator />
        </NotationProvider>
    }
}
