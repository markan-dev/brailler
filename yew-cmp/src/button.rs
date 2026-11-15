use implicit_clone::unsync::IString;
use tw_merge::tw_merge;
use yew::prelude::*;
use yew_autoprops::autoprops;

#[autoprops]
#[component]
pub fn Button(
    #[prop_or_default] children: Html,
    #[prop_or_default] class: Classes,
    #[prop_or_default] no_focus: bool,
    #[prop_or_default] title: IString,
    onclick: Callback<()>,
) -> Html {
    let tabindex = no_focus.then_some("-1");
    let onclick = Callback::from(move |_| onclick.emit(()));

    let class = tw_merge!(
        "px-3",
        "py-1",
        "font-semibold",
        "text-lg",
        "border",
        "border-muted",
        "bg-secondary",
        "rounded-lg",
        "shadow",
        "hover:border-primary",
        "hover:bg-muted/60",
        "focus:outline-none",
        "flex",
        "justify-center",
        "items-center",
        "text-primary",
        &class.to_string(),
    );

    html! { <button {class} {title} {tabindex} {onclick}>{ children }</button> }
}
