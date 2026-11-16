use yew::prelude::*;
use crate::cmp::Button;
use yew_router::prelude::*;

#[component]
pub fn NotFound() -> Html {
    let navigator = use_navigator().unwrap();

    let onclick = Callback::from(move |()| navigator.back());

    html! {
        <>
            <div class="flex justify-center">
                <Button {onclick}>{ "Back" }</Button>
            </div>
        </>
    }
}
