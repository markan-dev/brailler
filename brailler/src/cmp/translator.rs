use std::rc::Rc;

use implicit_clone::unsync::{IArray, IString};
use yew::prelude::*;
use yew_hooks::use_local_storage;

use crate::cmp::{BrailleTextArea, Keyboard, Preview, StatusBar, use_notation};
use crate::config::{IGNORED_KEYS, INVALID_KEYS, MAX_CHAR_COUNT};
use crate::core::node::super_pressed;
use crate::state::{use_braille_keyboard, use_textarea};

#[component]
pub fn Translator() -> Html {
    let input_storage = use_local_storage::<String>("input".to_string());
    let notation = use_notation().unwrap();
    let invalid_key = use_state(IString::default);
    let keyboard = use_braille_keyboard();

    let initial_input = (*input_storage).clone().unwrap_or_default();
    let textarea = use_textarea(&initial_input);

    use_effect_with(textarea.value(), move |value| {
        input_storage.set(value.to_string());
    });

    let output =
        use_memo((textarea.value(), *notation), |(input, notation)| {
            notation.parse(input).map(Rc::from).collect::<IArray<_>>()
        });

    let on_textarea_blur = use_callback(
        (invalid_key.clone(), keyboard.clone()),
        |_, (invalid_key, keyboard)| {
            invalid_key.set("".into());
            keyboard.reset_all();
        },
    );

    let on_textarea_keydown = use_callback(
        (keyboard.clone(), invalid_key.clone()),
        move |event: KeyboardEvent, (keyboard, invalid_key)| {
            invalid_key.set("".into());

            let key = event.key();
            if !super_pressed(&event) {
                if !IGNORED_KEYS.contains(&key.as_str()) {
                    event.prevent_default();
                }

                keyboard.press(&key);

                if INVALID_KEYS.contains(&key.as_str()) {
                    invalid_key.set(key.into());
                }
            }
        },
    );

    let commit = use_callback(
        (keyboard.clone(), textarea.clone()),
        |(), (keyboard, textarea)| {
            if let Some(ch) = keyboard.resolve_chord() {
                textarea.insert(&ch.to_string());
                keyboard.reset_all();
            }
        },
    );

    let on_textarea_keyup = use_callback(
        (keyboard.clone(), commit.clone()),
        |event: KeyboardEvent, (keyboard, commit)| {
            let key = event.key();
            keyboard.release(&key);
            commit.emit(());
        },
    );

    let on_textarea_input = use_callback(textarea.clone(), |_, textarea| {
        textarea.validate();
    });

    html! {
        <div
            class="grid lg:grid-cols-[1fr_auto_1fr] grid-rows-[18rem_2.5rem_18rem] lg:grid-rows-[30rem_2.5rem] gap-2"
        >
            <BrailleTextArea
                node_ref={textarea.node_ref()}
                onblur={on_textarea_blur}
                onkeydown={on_textarea_keydown}
                onkeyup={on_textarea_keyup}
                oninput={on_textarea_input}
                value={textarea.value()}
                max_char_count={MAX_CHAR_COUNT}
                error={!invalid_key.is_empty()}
            />
            <Keyboard
                keys={keyboard.pressed_keys()}
                state={&keyboard}
                {commit}
            />
            <Preview tokens={&*output} textarea_ref={textarea.node_ref()} />
            <StatusBar
                invalid_key={&*invalid_key}
                pressed_key_count={keyboard.pressed_key_count()}
            />
        </div>
    }
}
