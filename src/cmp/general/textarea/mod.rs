use implicit_clone::unsync::IString;
use wasm_bindgen::UnwrapThrowExt;
use web_sys::HtmlElement;
use yew::prelude::*;
use yew_autoprops::autoprops;

use crate::core::node::focus;

#[autoprops]
#[component]
pub fn TextArea(
    node_ref: NodeRef,
    onblur: Callback<FocusEvent>,
    oninput: Callback<InputEvent>,
    onkeydown: Callback<KeyboardEvent>,
    onkeyup: Callback<KeyboardEvent>,
    value: IString,
    max_char_count: usize,
    error: bool,
) -> Html {
    {
        let node_ref = node_ref.clone();
        use_effect_with((), move |()| {
            let element = node_ref.cast::<HtmlElement>().unwrap_throw();
            focus(&element);
        });
    }

    let class = classes!(
        if error {
            "border-red-600 dark:border-red-400"
        } else {
            "border-gray-300 dark:border-gray-700 focus:border-blue-600 dark:focus:border-blue-400"
        },
        "text-3xl",
        "resize-none",
        "font-[SimBraille]",
        "px-3",
        "py-2",
        "bg-gray-200",
        "dark:bg-gray-800",
        "rounded-lg",
        "shadow",
        "border",
        "focus:outline-none",
        "scrollbar-thin",
        "relative",
        "h-full",
        "w-full",
    );

    let char_count = format!("{}/{}", value.chars().count(), max_char_count);

    html! {
        <div class="relative">
            <textarea
                ref={node_ref}
                {class}
                {onblur}
                {oninput}
                {onkeydown}
                {onkeyup}
                {value}
                spellcheck=false
                autocapitalize="off"
                autocorrect="off"
            />
            <div
                class="text-sm absolute bottom-2 right-2 px-2 py-1 backdrop-blur rounded-lg bg-gray-200/60 dark:bg-gray-800/60 "
            >
                { char_count }
            </div>
        </div>
    }
}
