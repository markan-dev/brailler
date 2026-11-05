use std::str::FromStr;

use implicit_clone::unsync::IString;
use strum::IntoEnumIterator;
use web_sys::HtmlSelectElement;
use yew::prelude::*;
use yew_autoprops::autoprops;


#[autoprops]
#[component]
pub fn Select<T>(
    #[prop_or_default] onchange: Callback<T>,
    #[prop_or_default] value: &T
) -> Html
where
    T: FromStr + ToString + IntoEnumIterator + PartialEq + Default + 'static,
{
    let onchange = use_callback((), move |e: Event, ()| {
        let select = e.target_dyn_into::<HtmlSelectElement>().unwrap();
        let value = select.value().parse::<T>().unwrap_or_default();
        onchange.emit(value);
    });

    let options = T::iter()
        .map(|option| option.to_string())
        .map(IString::from);

    let selected = value.to_string();

    html! {
        <select
            class="cursor-pointer px-2 py-1 bg-gray-200 dark:bg-gray-800 font-semibold rounded-lg border border-gray-300 dark:border-gray-700 hover:border-blue-600 dark:hover:border-blue-400 focus:border-blue-600 dark:focus:border-blue-400 focus:outline-none shadow"
            {onchange}
        >
            for opt in options {
                <option key={&*opt} value={&opt} selected={opt == selected}>
                    {opt}
                </option>
            }
        </select>
    }
}
