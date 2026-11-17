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
use crate::core::node::{
    focus,
    selection_end,
    selection_start,
    super_pressed,
    textarea_from,
};
use crate::state::{
    BInputAction,
    BKeyboardAction,
    BrailleInputState,
    BrailleKeyboardState,
};

#[component]
pub fn Translator() -> Html {
    let input_storage = use_local_storage::<String>("input".to_string());
    let input_ref = use_node_ref();
    let input = {
        let initial = (*input_storage).clone().unwrap_or_default().into();
        let node_ref = input_ref.clone();
        use_reducer_eq(|| BrailleInputState::new(initial, node_ref))
    };
    let input_selection = use_state_eq(|| 0..0);

    let notation = use_notation().unwrap();
    let invalid_key = use_state(IString::default);
    let keyboard = use_reducer_eq(BrailleKeyboardState::default);

    use_effect_with(input.value(), move |value| {
        input_storage.set(value.to_string());
    });

    let output = use_memo((input.value(), *notation), |(input, notation)| {
        notation.parse(input).map(Rc::from).collect::<IArray<_>>()
    });

    let onblur = use_callback(
        (
            input_selection.clone(),
            invalid_key.clone(),
            keyboard.clone(),
        ),
        |_, (input_selection, invalid_key, keyboard)| {
            invalid_key.set("".into());
            input_selection.set(0..0);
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
        (input_ref.clone(), keyboard.clone()),
        |key: IString, (input_ref, keyboard)| {
            let elem = input_ref.cast::<HtmlElement>().unwrap_throw();
            focus(&elem);
            keyboard.dispatch(BKeyboardAction::Toggle(key));
        },
    );

    let dispatch_action = use_callback(
        (input_ref.clone(), input.clone()),
        |action, (input_ref, input)| {
            let elem = input_ref.cast::<HtmlElement>().unwrap_throw();
            focus(&elem);
            input.dispatch(action);
        },
    );

    let onselectionchange = use_callback(
        (input_ref.clone(), input_selection.clone()),
        |(), (input_ref, input_selection)| {
            let textarea = textarea_from(input_ref);
            let start = selection_start(&textarea);
            let end = selection_end(&textarea);
            input_selection.set(start as usize..end as usize);
        },
    );

    html! {
        <div
            class="grid lg:grid-cols-[1fr_auto_1fr] grid-rows-[18rem_2.5rem_18rem] lg:grid-rows-[30rem_2.5rem] gap-2"
        >
            <BrailleInput
                {onblur}
                {onkeydown}
                {onselectionchange}
                {onkeyup}
                {oninput}
                node_ref={&input_ref}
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
            <BraillePreview
                tokens={&*output}
                selection={(*input_selection).clone()}
            />
            <TranslatorStatusBar
                invalid_key={&*invalid_key}
                pressed_key_count={keyboard.pressed_key_count()}
            />
        </div>
    }
}
