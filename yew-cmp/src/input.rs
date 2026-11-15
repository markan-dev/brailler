use implicit_clone::ImplicitClone;
use implicit_clone::unsync::IString;
use strum::Display;
use tw_merge::tw_merge;
use web_sys::HtmlInputElement;
use web_sys::wasm_bindgen::UnwrapThrowExt;
use yew::prelude::*;
use yew_autoprops::autoprops;

#[derive(Debug, Clone, PartialEq, Eq, Copy, Display, ImplicitClone)]
#[strum(serialize_all = "snake_case")]
pub enum InputType {
    Text,
    Email,
    Search,
    Tel,
}

#[autoprops]
#[component]
pub fn Input(
    #[prop_or_default] autofocus: bool,
    #[prop_or_default] class: Classes,
    #[prop_or_default] error: bool,
    #[prop_or_default] no_focus: bool,
    #[prop_or_default] placeholder: IString,
    #[prop_or_default] title: IString,
    onchange: Callback<IString>,
    type_: InputType,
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
        &class.to_string(),
    );

    let tabindex = no_focus.then_some("-1");

    let onkeyup = Callback::from(move |e: KeyboardEvent| {
        let input = e.target_dyn_into::<HtmlInputElement>().unwrap_throw();
        onchange.emit(input.value().into());
    });

    html! {
        <input
            {class}
            {autofocus}
            {title}
            {tabindex}
            {placeholder}
            {value}
            {onkeyup}
            type={type_.to_string()}
        />
    }
}
