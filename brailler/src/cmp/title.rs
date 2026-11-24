use implicit_clone::unsync::IString;
use yew::prelude::*;
use yew_autoprops::autoprops;

#[autoprops]
#[component]
pub fn Title(text: IString) -> Html {
    html! { <h1 class="text-5xl text-center pb-12">{ text }</h1> }
}
