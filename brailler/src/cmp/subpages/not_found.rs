use yew::prelude::*;
use yew_router::prelude::*;

#[component]
pub fn NotFound() -> Html {
    let navigator = use_navigator().unwrap();

    let onclick = Callback::from(move |_| navigator.back());

    html! {
        <>
            <div class="flex justify-center">
                <input type="button" value="Back" {onclick} />
            </div>
        </>
    }
}
