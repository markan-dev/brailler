use crate::{config::NOTATION_KEY, core::BrailleNotation};
use gloo::storage::{LocalStorage, Storage};
use yew::prelude::*;
use yew_autoprops::autoprops;

#[hook]
pub fn use_notation() -> Option<UseStateHandle<BrailleNotation>> {
    use_context::<UseStateHandle<BrailleNotation>>()
}

#[autoprops]
#[component]
pub fn NotationProvider(#[prop_or_default] children: Html) -> Html {
    let notation = use_state(|| {
        LocalStorage::get::<BrailleNotation>(NOTATION_KEY).unwrap_or_default()
    });

    {
        use_effect_with(*notation, move |&notation| {
            LocalStorage::set(NOTATION_KEY, notation).unwrap();
        });
    }

    html! {
        <ContextProvider<UseStateHandle<BrailleNotation>> context={notation}>
            { children }
        </ContextProvider<UseStateHandle<BrailleNotation>>>
    }
}
