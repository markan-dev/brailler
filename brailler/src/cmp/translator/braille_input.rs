use gloo::events::EventListener;
use implicit_clone::unsync::IString;
use wasm_bindgen::UnwrapThrowExt;
use web_sys::HtmlElement;
use yew::prelude::*;
use yew_autoprops::autoprops;

use crate::cmp::Badge;
use crate::core::node::{focus, textarea_from};

#[autoprops]
#[component]
pub fn BrailleInput(
    node_ref: NodeRef,
    onblur: Callback<FocusEvent>,
    oninput: Callback<InputEvent>,
    onkeydown: Callback<KeyboardEvent>,
    onkeyup: Callback<KeyboardEvent>,
    onselectionchange: Callback<()>,
    value: IString,
    max_char_count: usize,
    error: bool,
) -> Html {
    use_effect_with(node_ref.clone(), |node_ref| {
        let element = node_ref.cast::<HtmlElement>().unwrap_throw();
        focus(&element);
    });

    use_effect_with(node_ref.clone(), move |node_ref| {
        let textarea = textarea_from(node_ref);
        let listener =
            EventListener::new(&textarea, "selectionchange", move |_| {
                onselectionchange.emit(());
            });

        move || drop(listener)
    });

    let class = classes!(
        if error {
            "border-danger"
        } else {
            "border-muted focus:border-primary focus:border-primary"
        },
        "text-2xl",
        "lg:text-3xl",
        "resize-none",
        "font-[SimBraille]",
        "px-3",
        "py-2",
        "bg-secondary",
        "rounded-lg",
        "shadow",
        "border",
        "focus:outline-none",
        "relative",
        "h-full",
        "w-full",
    );

    let char_count = format!("{}/{}", value.chars().count(), max_char_count);

    html! {
        <div class="relative">
            <textarea
                ref={node_ref}
                inputmode="none"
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
            <Badge
                class="absolute bottom-2 right-2 bg-background/60 backdrop-blur"
            >
                { char_count }
            </Badge>
        </div>
    }
}
