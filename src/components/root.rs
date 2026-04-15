use stylist::yew::styled_component;
use yew::prelude::*;

use crate::components::{App, GlobalStyle, ThemeProvider};

#[styled_component]
pub fn Root() -> Html {
    html! {
        <ThemeProvider>
            <GlobalStyle />
            <App />
        </ThemeProvider>
    }
}
