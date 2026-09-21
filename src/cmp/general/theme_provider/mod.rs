use crate::config::THEME_KEY;
use crate::core::Theme;
use gloo::storage::{LocalStorage, Storage};
use gloo::utils::document_element;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct ThemeProviderProps {
    #[prop_or_default]
    pub children: Html,
}

#[hook]
pub fn use_theme() -> Option<UseStateHandle<Theme>> {
    use_context::<UseStateHandle<Theme>>()
}

#[component]
pub fn ThemeProvider(props: &ThemeProviderProps) -> Html {
    let ThemeProviderProps { children } = props;
    let theme =
        use_state(|| LocalStorage::get::<Theme>(THEME_KEY).unwrap_or_default());

    {
        use_effect_with(*theme, move |&theme| {
            document_element()
                .class_list()
                .toggle_with_force("dark", theme.is_dark())
                .unwrap();
            LocalStorage::set(THEME_KEY, theme).unwrap();
        });
    }

    html! {
        <ContextProvider<UseStateHandle<Theme>> context={theme}>
            { children }
        </ContextProvider<UseStateHandle<Theme>>>
    }
}
