use std::str::FromStr;

use implicit_clone::ImplicitClone;
use implicit_clone::unsync::IString;
use strum::IntoEnumIterator;
use tw_merge::tw_merge;
use web_sys::HtmlSelectElement;
use web_sys::wasm_bindgen::UnwrapThrowExt;
use yew::prelude::*;
use yew_autoprops::autoprops;

#[autoprops]
#[component]
pub fn Select<T>(
    #[prop_or_default] class: Classes,
    #[prop_or_default] no_focus: bool,
    #[prop_or_default] title: IString,
    onchange: Callback<T>,
    value: T,
) -> Html
where
    T: FromStr
        + ToString
        + IntoEnumIterator
        + ImplicitClone
        + PartialEq
        + 'static,
{
    let class = tw_merge!(
        "px-2",
        "py-1",
        "bg-secondary",
        "rounded-lg",
        "border",
        "border-muted",
        "hover:border-primary",
        "hover:bg-muted/60",
        "focus:border-primary",
        "focus:outline-none",
        "cursor-pointer",
        "shadow",
        &class.to_string(),
    );

    let tabindex = no_focus.then_some("-1");
    let options = T::iter().map(|option| IString::from(option.to_string()));
    let selected = value.to_string();

    let onchange = Callback::from(move |e: Event| {
        let select = e.target_dyn_into::<HtmlSelectElement>().unwrap_throw();
        if let Ok(value) = select.value().parse::<T>() {
            onchange.emit(value);
        }
    });

    html! {
        <select {class} {tabindex} {title} {onchange}>
            for opt in options {
                <option key={&*opt} value={&opt} selected={opt == selected}>
                    {opt}
                </option>
            }
        </select>
    }
}
