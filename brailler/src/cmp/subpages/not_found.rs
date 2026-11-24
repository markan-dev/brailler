use yew::prelude::*;
use yew_router::prelude::*;

use crate::cmp::{Button, Title};

#[component]
pub fn NotFound() -> Html {
    let navigator = use_navigator().unwrap();

    let onclick = Callback::from(move |()| navigator.back());

    html! {
        <>
            <Title text="Page not found." />
            <div class="flex justify-center">
                <Button {onclick} value="Back" />
            </div>
        </>
    }
}
