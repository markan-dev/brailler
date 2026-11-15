use implicit_clone::unsync::IString;
use tw_merge::tw_merge;
use web_sys::HtmlTextAreaElement;
use web_sys::wasm_bindgen::UnwrapThrowExt;
use yew::prelude::*;
use yew_autoprops::autoprops;

#[autoprops]
#[component]
pub fn TextArea(
    #[prop_or_default] autofocus: bool,
    #[prop_or_default] class: Classes,
    #[prop_or_default] error: bool,
    #[prop_or_default] no_focus: bool,
    #[prop_or_default] placeholder: IString,
    #[prop_or_default] title: IString,
    onchange: Callback<IString>,
    value: IString,
) -> Html {
    let class = tw_merge!(
        if error {
            "border-danger"
        } else {
            "border-muted hover:border-primary focus:border-primary"
        },
        "px-2",
        "py-1",
        "border",
        "bg-secondary",
        "rounded-lg",
        "shadow",
        "focus:outline-none",
        "resize-none",
        "scrollbar-thin",
        &class.to_string(),
    );

    let tabindex = no_focus.then_some("-1");

    let onkeyup = Callback::from(move |e: KeyboardEvent| {
        let input = e.target_dyn_into::<HtmlTextAreaElement>().unwrap_throw();
        onchange.emit(input.value().into());
    });

    html! {
        <textarea
            {class}
            {autofocus}
            {title}
            {tabindex}
            {placeholder}
            {value}
            {onkeyup}
        />
    }
}
