use crate::{config::CACHE, core::BrailleNotation};
use yew::prelude::*;
use yew_autoprops::autoprops;

#[hook]
pub fn use_notation() -> Option<UseStateHandle<BrailleNotation>> {
    use_context::<UseStateHandle<BrailleNotation>>()
}

#[autoprops]
#[component]
pub fn NotationProvider(#[prop_or_default] children: Html) -> Html {
    let notation = use_state(|| CACHE.notation.get());

    {
        use_effect_with(*notation, move |&notation| {
            CACHE.notation.set(notation);
        });
    }

    html! {
        <ContextProvider<UseStateHandle<BrailleNotation>> context={notation}>
            { children }
        </ContextProvider<UseStateHandle<BrailleNotation>>>
    }
}
