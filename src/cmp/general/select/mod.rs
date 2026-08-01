use std::str::FromStr;

use implicit_clone::unsync::IString;
use strum::IntoEnumIterator;
use web_sys::HtmlSelectElement;
use yew::prelude::*;
#[derive(PartialEq, Properties)]
pub struct SelectProps<T>
where
    T: Default + PartialEq,
{
    #[prop_or_default]
    pub onchange: Callback<T>,
    #[prop_or_default]
    pub value: T,
}

#[component]
pub fn Select<T>(props: &SelectProps<T>) -> Html
where
    T: FromStr + ToString + IntoEnumIterator + PartialEq + Default + 'static,
{
    let SelectProps { onchange, value } = props;

    let options = T::iter()
        .map(|option| option.to_string())
        .map(IString::from);

    let selected = value.to_string();


let onchange = {
    let onchange = onchange.clone();
    Callback::from(move |e: Event| {
        let select = e.target_dyn_into::<HtmlSelectElement>().unwrap();
        let value = select.value().parse::<T>().unwrap_or_default();
        onchange.emit(value);
    })
};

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
