use yew::prelude::*;

use crate::cmp::subpages::Home;
use crate::cmp::{Footer, Header, Main};

#[component]
pub fn App() -> Html {
    html! {
        <>
            <Header />
            <Main>
                <Home />
            </Main>
            <Footer />
        </>
    }
}
