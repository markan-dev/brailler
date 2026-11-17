use std::rc::Rc;

use implicit_clone::unsync::{IArray, IString};
use wasm_bindgen::UnwrapThrowExt;
use web_sys::HtmlElement;
use yew::prelude::*;
use yew_hooks::use_local_storage;

use crate::cmp::translator::{
    BrailleInput,
    BrailleKeyboard,
    BraillePreview,
    TranslatorStatusBar,
};
use crate::cmp::use_notation;
use crate::config::{IGNORED_KEYS, INVALID_KEYS, MAX_CHAR_COUNT};
use crate::core::node::{focus, super_pressed};
use crate::state::{
    BInputAction,
    BKeyboardAction,
    BrailleInputState,
    BrailleKeyboardState,
};

#[component]
pub fn Translator() -> Html {
    let input_storage = use_local_storage::<String>("input".to_string());
    let notation = use_notation().unwrap();
    let invalid_key = use_state(IString::default);
    let keyboard = use_reducer_eq(BrailleKeyboardState::default);

    let initial_value = (*input_storage).clone().unwrap_or_default();
    let input = use_reducer_eq(|| BrailleInputState::new(initial_value));

    use_effect_with(input.value(), move |value| {
        input_storage.set(value.to_string());
    });

    let output = use_memo((input.value(), *notation), |(input, notation)| {
        notation.parse(input).map(Rc::from).collect::<IArray<_>>()
    });

    let onblur = use_callback(
        (invalid_key.clone(), keyboard.clone()),
        |_, (invalid_key, keyboard)| {
            invalid_key.set("".into());
            keyboard.dispatch(BKeyboardAction::Reset);
        },
    );

    let onkeydown = use_callback(
        (keyboard.clone(), invalid_key.clone()),
        move |event: KeyboardEvent, (keyboard, invalid_key)| {
            invalid_key.set("".into());

            let key = event.key();
            if !super_pressed(&event) {
                if !IGNORED_KEYS.contains(&key.as_str()) {
                    event.prevent_default();
                }
                keyboard.dispatch(BKeyboardAction::Press(key.clone().into()));
                if INVALID_KEYS.contains(&key.as_str()) {
                    invalid_key.set(key.into());
                }
            }
        },
    );

    let resolve_chord = use_callback(
        (keyboard.clone(), input.clone()),
        |(), (keyboard, input)| {
            if let Some(ch) = keyboard.resolve_chord() {
                input.dispatch(BInputAction::Insert(ch.to_string().into()));
                keyboard.dispatch(BKeyboardAction::Reset);
            }
        },
    );

    let onkeyup = use_callback(
        (keyboard.clone(), resolve_chord.clone()),
        |event: KeyboardEvent, (keyboard, resolve_chord)| {
            let key = event.key();
            keyboard.dispatch(BKeyboardAction::Release(key.into()));
            resolve_chord.emit(());
        },
    );

    let oninput = use_callback(input.clone(), |_, input| {
        input.dispatch(BInputAction::Validate);
    });

    let toggle_key = use_callback(
        (input.clone(), keyboard.clone()),
        |key: IString, (input, keyboard)| {
            let elem = input.node_ref().cast::<HtmlElement>().unwrap_throw();
            focus(&elem);
            keyboard.dispatch(BKeyboardAction::Toggle(key));
        },
    );

    let dispatch_action = use_callback(input.clone(), |action, input| {
        let elem = input.node_ref().cast::<HtmlElement>().unwrap_throw();
        focus(&elem);
        input.dispatch(action);
    });

    html! {
        <div
            class="grid lg:grid-cols-[1fr_auto_1fr] grid-rows-[18rem_2.5rem_18rem] lg:grid-rows-[30rem_2.5rem] gap-2"
        >
            <BrailleInput
                {onblur}
                {onkeydown}
                {onkeyup}
                {oninput}
                node_ref={input.node_ref()}
                value={input.value()}
                max_char_count={MAX_CHAR_COUNT}
                error={!invalid_key.is_empty()}
            />
            <BrailleKeyboard
                {toggle_key}
                {dispatch_action}
                {resolve_chord}
                keys={keyboard.pressed_keys()}
            />
            <BraillePreview tokens={&*output} input_ref={input.node_ref()} />
            <TranslatorStatusBar
                invalid_key={&*invalid_key}
                pressed_key_count={keyboard.pressed_key_count()}
            />
        </div>
    }
}
