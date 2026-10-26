use crate::config::CACHE;
use crate::core::Theme;
use gloo::utils::document_element;
use yew::prelude::*;
use yew_autoprops::autoprops;

#[hook]
pub fn use_theme() -> Option<UseStateHandle<Theme>> {
    use_context::<UseStateHandle<Theme>>()
}

#[autoprops]
#[component]
pub fn ThemeProvider(#[prop_or_default] children: Html) -> Html {
    let theme = use_state(|| CACHE.theme.get());

    {
        use_effect_with(*theme, move |&theme| {
            document_element()
                .class_list()
                .toggle_with_force("dark", theme.is_dark())
                .unwrap();
            CACHE.theme.set(theme);
        });
    }

    html! {
        <ContextProvider<UseStateHandle<Theme>> context={theme}>
            { children }
        </ContextProvider<UseStateHandle<Theme>>>
    }
}
