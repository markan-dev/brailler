use yew::prelude::*;

use crate::core::ThemeKind;

#[derive(Properties, PartialEq)]
pub struct ThemeProviderProps {
    #[prop_or_default]
    pub children: Html,
}

#[hook]
pub fn use_theme() -> UseStateHandle<ThemeKind> {
    use_context::<UseStateHandle<ThemeKind>>().unwrap()
}

#[component]
pub fn ThemeProvider(props: &ThemeProviderProps) -> Html {
    let ThemeProviderProps { children } = props;

    let theme = use_state(ThemeKind::default);

    html! {
        <ContextProvider<UseStateHandle<ThemeKind>> context={theme}>
            { children }
        </ContextProvider<UseStateHandle<ThemeKind>>>
    }
}
