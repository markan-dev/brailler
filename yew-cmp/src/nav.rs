use implicit_clone::ImplicitClone;
use implicit_clone::unsync::IArray;
use yew::prelude::*;
use yew_autoprops::autoprops;
use yew_router::prelude::*;

use crate::Button;

#[autoprops]
#[component]
pub fn Nav<T>(links: IArray<T>) -> Html
where
    T: Routable + Default + ToString + ImplicitClone + 'static,
{
    let navigator = use_navigator().unwrap();
    let cur_route = use_route().unwrap_or_default();

    let mk_class = |route: &T| {
        classes!(
            (*route == cur_route)
                .then_some("bg-primary text-background border-primary"),
            "hover:bg-primary",
            "hover:text-background",
        )
    };

    let mk_onclick = |route: &T| {
        let navigator = navigator.clone();
        let route = route.clone();
        Callback::from(move |()| navigator.push(&route))
    };

    html! {
        <nav class="hidden md:block">
            <ul class="flex justify-center gap-6">
                for route in links.iter() {
                    <li>
                        <Button
                            onclick={mk_onclick(route)}
                            class={mk_class(route)}
                        >
                            { route.to_string() }
                        </Button>
                    </li>
                }
            </ul>
        </nav>
    }
}
