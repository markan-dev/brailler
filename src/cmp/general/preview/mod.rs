use implicit_clone::unsync::IString;
use yew::prelude::*;
use yew_autoprops::autoprops;

#[autoprops]
#[component]
pub fn Preview(value: IString) -> Html {
    html! {
        <pre
            tabindex="-1"
            class="row-span-2 text-3xl border-gray-300 dark:border-gray-700 px-3 py-2 bg-gray-200 dark:bg-gray-800 rounded-lg shadow border whitespace-pre-wrap break-all overflow-y-scroll cursor-pointer scrollbar-thin relative"
        >
            { value }
        </pre>
    }
}
