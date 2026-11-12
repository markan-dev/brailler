use implicit_clone::ImplicitClone;
use strum::Display;
use yew_router::Routable;

#[derive(Clone, Copy, Routable, PartialEq, ImplicitClone, Display)]
pub enum Route {
    #[at("/")]
    #[strum(serialize = "HOME")]
    Home,
    #[not_found]
    #[at("/404")]
    #[strum(serialize = "404")]
    NotFound,
}
