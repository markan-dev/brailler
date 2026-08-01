use yew::prelude::*;

use crate::cmp::general::{Footer, Header, Main, ThemeProvider};
use crate::cmp::subpages::Home;

#[component]
pub fn App() -> Html {
    html! {
        <ThemeProvider>
            <Header />
            <Main>
                <Home />
            </Main>
            <Footer />
        </ThemeProvider>
    }
}
