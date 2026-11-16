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
    let onmousedown =
        no_focus.then(|| Callback::from(|e: MouseEvent| e.prevent_default()));

    let class = tw_merge!(
        "bg-primary",
        "text-background",
        "border",
        "border-primary",
        "cursor-pointer",
        "flex",
        "select-none",
        "focus:outline-none",
        "font-semibold",
        "hover:bg-primary/90",
        "items-center",
        "justify-center",
        "px-3",
        "py-1",
        "rounded-lg",
        "shadow",
        "text-lg",
        &class.to_string(),
    );

    html! {
        <button {class} {title} {tabindex} {onmousedown} {onclick}>
            { children }
        </button>
    }
}
