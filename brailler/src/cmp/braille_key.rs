use implicit_clone::unsync::IString;
use yew::prelude::*;
use yew_autoprops::autoprops;

#[autoprops]
#[component]
pub fn BrailleKey(
    name: IString,
    pressed: bool,
    set_state: Callback<bool>,
) -> Html {
    let class = classes!(
        if pressed {
            "bg-blue-600 dark:bg-blue-400 border-blue-600 dark:border-blue-400 text-gray-100 dark:text-gray-900"
        } else {
            "border-gray-300 dark:border-gray-700 bg-gray-200 dark:bg-gray-800 hover:border-blue-600 hover:dark:border-blue-400"
        },
        "font-semibold",
        "rounded-lg",
        "shadow",
        "w-8",
        "h-8",
        "flex",
        "justify-center",
        "items-center",
        "text-lg",
        "border",
    );

    let onclick = Callback::from(move |_| set_state.emit(!pressed));

    html! {
        <button tabindex="-1" {class} {onclick}>{ name.to_uppercase() }</button>
    }
}
