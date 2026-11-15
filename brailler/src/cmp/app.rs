use implicit_clone::unsync::IArray;
use yew::prelude::*;
use yew_cmp::{Content, Footer, Header};
use yew_router::prelude::*;

use crate::cmp::subpages::{Home, NotFound};
use crate::config::{FOOTER_LINKS, HEADER_LINKS, LOGO_PATH};
use crate::core::Route;

fn switch(routes: Route) -> Html {
    match routes {
        Route::Home => html! { <Home /> },
        Route::NotFound => html! { <NotFound /> },
    }
}

#[component]
pub fn App() -> Html {
    let footer_links = FOOTER_LINKS.into_iter().collect::<IArray<_>>();
    let header_links = HEADER_LINKS.into_iter().collect::<IArray<_>>();

    html! {
        <BrowserRouter>
            <Header<Route>
                logo_src={LOGO_PATH}
                logo_route={Route::Home}
                links={header_links}
            />
            <Content>
                <Switch<Route> render={switch} />
            </Content>
            <Footer author="Marek Kandulski" links={footer_links} />
        </BrowserRouter>
    }
}
