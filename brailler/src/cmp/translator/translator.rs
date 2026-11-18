use std::rc::Rc;

use implicit_clone::unsync::{IArray, IString};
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
use crate::core::node::super_pressed;
use crate::state::{
    BInputAction,
    BKeyboardAction,
    BrailleInputState,
    BrailleKeyboardState,
};

#[component]
pub fn Translator() -> Html {
    let input_storage = use_local_storage::<String>("input".to_string());
    let input = {
        let initial = (*input_storage).clone().unwrap_or_default().into();
        use_reducer_eq(|| BrailleInputState::new(initial))
    };

    use_effect_with(input.value(), move |value| {
        input_storage.set(value.to_string());
    });

    let notation = use_notation().unwrap();
    let keyboard = use_reducer_eq(BrailleKeyboardState::default);

    let output = use_memo((input.value(), *notation), |(input, notation)| {
        notation.parse(input).map(Rc::from).collect::<IArray<_>>()
    });

    let onfocus = use_callback(keyboard.clone(), |_, keyboard| {
        keyboard.dispatch(BKeyboardAction::SetVisible(true));
    });

    let onblur = use_callback(
        (input.clone(), keyboard.clone()),
        |_, (input, keyboard)| {
            keyboard.dispatch(BKeyboardAction::SetInvalidKey("".into()));
            keyboard.dispatch(BKeyboardAction::SetVisible(false));
            keyboard.dispatch(BKeyboardAction::ResetAllKeys);
            input.dispatch(BInputAction::UpdateSelection);
        },
    );

    let onkeydown = use_callback(
        keyboard.clone(),
        move |event: KeyboardEvent, keyboard| {
            keyboard.dispatch(BKeyboardAction::SetInvalidKey("".into()));

            let key = event.key();
            if !super_pressed(&event) {
                if !IGNORED_KEYS.contains(&key.as_str()) {
                    event.prevent_default();
                }
                keyboard.dispatch(BKeyboardAction::Press(key.clone().into()));
                if INVALID_KEYS.contains(&key.as_str()) {
                    keyboard
                        .dispatch(BKeyboardAction::SetInvalidKey(key.into()));
                }
            }
        },
    );

    let resolve_chord = use_callback(
        (keyboard.clone(), input.clone()),
        |(), (keyboard, input)| {
            if let Some(ch) = keyboard.resolve_chord() {
                input.dispatch(BInputAction::Insert(ch.to_string().into()));
                keyboard.dispatch(BKeyboardAction::ResetAllKeys);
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
            input.dispatch(BInputAction::Focus);
            keyboard.dispatch(BKeyboardAction::Toggle(key));
        },
    );

    let dispatch_action = use_callback(input.clone(), |action, input| {
        input.dispatch(BInputAction::Focus);
        input.dispatch(action);
    });

    let onselectionchange = use_callback(input.clone(), |_, input| {
        input.dispatch(BInputAction::UpdateSelection);
    });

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
                {onfocus}
                node_ref={input.node_ref()}
                value={input.value()}
                max_char_count={MAX_CHAR_COUNT}
                error={keyboard.is_error()}
            />
            <BrailleKeyboard
                {toggle_key}
                {dispatch_action}
                {resolve_chord}
                visible={keyboard.visible()}
                keys={keyboard.pressed_keys()}
            />
            <BraillePreview tokens={&*output} selection={input.selection()} />
            <TranslatorStatusBar
                invalid_key={keyboard.invalid_key()}
                pressed_key_count={keyboard.pressed_key_count()}
            />
        </div>
    }
}
