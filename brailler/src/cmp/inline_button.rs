use implicit_clone::unsync::IString;
use tw_merge::tw_merge;
use yew::prelude::*;
use yew_autoprops::autoprops;

#[autoprops]
#[component]
pub fn InlineButton(
    #[prop_or_default] children: Html,
    #[prop_or_default] class: Classes,
    #[prop_or_default] no_focus: bool,
    #[prop_or_default] title: IString,
    onclick: Callback<()>,
) -> Html {
    let class = tw_merge!(
        "rounded-lg",
        "text-lg",
        "select-none",
        "hover:bg-muted/60",
        "cursor-pointer",
        "flex",
        "justify-center",
        "items-center",
        &class.to_string()
    );

    let tabindex = no_focus.then_some("-1");
    let onclick = Callback::from(move |_| onclick.emit(()));

    html! { <button {class} {title} {tabindex} {onclick}>{ children }</button> }
}
