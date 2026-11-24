use yew::prelude::*;

use crate::cmp::Title;
use crate::cmp::translator::{NotationProvider, Translator};

#[component]
pub fn Home() -> Html {
    html! {
        <NotationProvider>
            <Title text="Brailler" />
            <Translator />
        </NotationProvider>
    }
}
