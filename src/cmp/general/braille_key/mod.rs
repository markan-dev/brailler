use implicit_clone::unsync::IString;
use yew::prelude::*;
use yew_autoprops::autoprops;

#[autoprops]
#[component]
pub fn BrailleKey(name: IString, pressed: bool) -> Html {
    let class = classes!(
        if pressed {
            "bg-blue-600 dark:bg-blue-400 border-blue-600 dark:border-blue-400 text-gray-100 dark:text-gray-900"
        } else {
            "border-gray-300 dark:border-gray-700 bg-gray-200 dark:bg-gray-800"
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

    html! { <div {class}>{ name.to_uppercase() }</div> }
}
