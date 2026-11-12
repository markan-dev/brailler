use yew::prelude::*;
use yew_autoprops::autoprops;
use yew_hooks::use_local_storage;

use crate::core::BrailleNotation;

type NotationHandle = UseStateHandle<BrailleNotation>;

#[hook]
pub fn use_notation() -> Option<NotationHandle> {
    use_context::<NotationHandle>()
}

#[autoprops]
#[component]
pub fn NotationProvider(#[prop_or_default] children: Html) -> Html {
    let storage = use_local_storage::<BrailleNotation>("notation".to_string());
    let notation = use_state(|| storage.unwrap_or_default());

    use_effect_with(notation.clone(), move |notation| storage.set(**notation));

    html! {
        <ContextProvider<NotationHandle> context={notation}>
            { children }
        </ContextProvider<NotationHandle>>
    }
}
