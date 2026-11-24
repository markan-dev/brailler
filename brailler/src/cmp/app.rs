use yew::prelude::*;
use yew_router::prelude::*;

use crate::cmp::layout::{Content, Footer, Header};
use crate::cmp::subpages::{Home, NotFound};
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
            <Content>
                <Switch<Route> render={switch} />
            </Content>
            <Footer />
        </BrowserRouter>
    }
}
