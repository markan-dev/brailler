use implicit_clone::unsync::IString;
use tw_merge::tw_merge;
use web_sys::HtmlInputElement;
use web_sys::wasm_bindgen::UnwrapThrowExt;
use yew::prelude::*;
use yew_autoprops::autoprops;

#[autoprops]
#[component]
pub fn Checkbox(
    #[prop_or_default] class: Classes,
    #[prop_or_default] no_focus: bool,
    #[prop_or_default] title: IString,
    checked: bool,
    onchange: Callback<bool>,
) -> Html {
    let class = tw_merge!(
        "appearance-none",
        "inline-flex",
        "justify-center",
        "items-center",
        "h-5",
        "w-5",
        "cursor-pointer",
        "border",
        "border-muted",
        "bg-secondary",
        "rounded",
        "shadow",
        "hover:border-primary",
        "focus:outline-none",
        "checked:border-primary",
        "checked:bg-primary",
        "checked:before:content-['']",
        "before:w-[30%]",
        "before:h-[55%]",
        "before:-translate-y-[8%]",
        "before:rotate-45",
        "before:border-r-2",
        "before:border-b-2",
        "before:border-secondary",
        &class.to_string()
    );

    let tabindex = no_focus.then_some("-1");
    let onchange = Callback::from(move |e: Event| {
        let checkbox = e.target_dyn_into::<HtmlInputElement>().unwrap_throw();
        onchange.emit(checkbox.checked());
    });

    html! {
        <input type="checkbox" {class} {title} {checked} {tabindex} {onchange} />
    }
}
