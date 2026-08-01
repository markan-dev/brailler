use yew::prelude::*;

use crate::cmp::general::{NotationProvider, TranslatorNode};

#[component]
pub fn Home() -> Html {
    html! {
        <NotationProvider>
            <h1 class="text-5xl text-center py-10">{ "Brailler" }</h1>
            <TranslatorNode />
        </NotationProvider>
    }
}
