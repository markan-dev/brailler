use implicit_clone::unsync::IString;
use yew::prelude::*;
use yew_autoprops::autoprops;
use yew_cmp::Button;

#[autoprops]
#[component]
pub fn BrailleKey(
    name: IString,
    pressed: bool,
    set_state: Callback<bool>,
) -> Html {
    let class = classes!(
        pressed.then_some(
            "bg-primary text-background border-primary hover:bg-primary"
        ),
        "w-10",
        "h-10",
    );

    let onclick = Callback::from(move |()| set_state.emit(!pressed));

    html! {
        <Button no_focus=true {class} {onclick}>{ name.to_uppercase() }</Button>
    }
}
