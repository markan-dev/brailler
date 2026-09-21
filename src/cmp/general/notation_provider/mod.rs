use crate::{config::NOTATION_KEY, core::BrailleNotation};
use gloo::storage::{LocalStorage, Storage};
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct NotationProviderProps {
    #[prop_or_default]
    pub children: Html,
}

#[hook]
pub fn use_notation() -> Option<UseStateHandle<BrailleNotation>> {
    use_context::<UseStateHandle<BrailleNotation>>()
}

#[component]
pub fn NotationProvider(props: &NotationProviderProps) -> Html {
    let NotationProviderProps { children } = props;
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
