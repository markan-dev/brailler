use yew::prelude::*;
use yew_router::prelude::*;

use crate::cmp::subpages::{Home, NotFound};
use crate::cmp::{Footer, Header, Main};
use crate::core::Route;

fn switch(routes: Route) -> Html {
    match routes {
        Route::Home => html! { <Home /> },
        Route::NotFound => html! { <NotFound /> },
    }
}

#[component]
pub fn App() -> Html {
    html! {
        <BrowserRouter>
            <Header />
            <Main>
                <Switch<Route> render={switch} />
            </Main>
            <Footer />
        </BrowserRouter>
    }
}
