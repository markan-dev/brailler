use std::collections::HashSet;

use implicit_clone::unsync::IString;
use yew::prelude::*;

use crate::cmp::general::{
    KeyboardPreview, Preview, StatusBar, TextArea, use_notation,
};
use crate::config::{IGNORED_KEYS, INVALID_KEYS, MAX_CHAR_COUNT};
use crate::core::braille_char;
use crate::core::node::super_pressed;
use crate::state::{
    KeyboardAction, KeyboardState, TextAreaAction, TextAreaState,
};

#[component]
pub fn TranslatorNode() -> Html {
    let notation = use_notation().unwrap();
    let invalid_key = use_state(IString::default);
    let textarea = use_reducer(TextAreaState::new);
    let keyboard = use_reducer(KeyboardState::new);

    let keys = use_memo((), |()| {
        (
            IGNORED_KEYS.into_iter().collect::<HashSet<_>>(),
            INVALID_KEYS.into_iter().collect::<HashSet<_>>(),
        )
    });

    let output = use_memo((textarea.text.clone(), *notation), |props| {
        let (input, notation) = props;
        let (parser, translator) = notation.cfg();
        let input_tokens = parser.parse(input);
        let translated_tokens = translator.translate(&input_tokens);
        let str_tokens: String = translated_tokens
            .into_iter()
            .map(|token| token.value)
            .collect();
        IString::from(str_tokens)
    });

    let on_textarea_blur = {
        let invalid_key = invalid_key.clone();
        let keyboard = keyboard.clone();
        Callback::from(move |_| {
            invalid_key.set(IString::default());
            keyboard.dispatch(KeyboardAction::Reset);
        })
    };

    let on_textarea_keydown = {
        let keyboard = keyboard.clone();
        let invalid_key = invalid_key.clone();
        use_callback((), move |event: KeyboardEvent, ()| {
            let (ignored_keys, invalid_keys) = &*keys;
            invalid_key.set(IString::default());

            let event_key = event.key();
            let key = event_key.as_str();

            if !super_pressed(&event) {
                if !ignored_keys.contains(key) {
                    event.prevent_default();
                }
                keyboard.dispatch(KeyboardAction::KeyDown(key.into()));
                if invalid_keys.contains(key) {
                    invalid_key.set(key.into());
                }
            }
        })
    };

    let on_textarea_keyup = {
        let keyboard = keyboard.clone();
        let textarea = textarea.clone();
        use_callback((), move |event: KeyboardEvent, ()| {
            keyboard.dispatch(KeyboardAction::KeyUp(event.key().into()));

            if let Some(dots) = keyboard.chord() {
                let text = braille_char(dots).to_string();
                textarea.dispatch(TextAreaAction::Insert(text.into()));
                keyboard.dispatch(KeyboardAction::Reset);
            }
        })
    };

    let on_textarea_input = {
        let textarea = textarea.clone();
        use_callback((), move |_, ()| {
            textarea.dispatch(TextAreaAction::Validate);
        })
    };

    html! {
        <div class="grid grid-cols-[1fr_auto_1fr] grid-rows-[50vh_2rem] gap-2">
            <TextArea
                node_ref={&textarea.node_ref}
                onblur={on_textarea_blur}
                onkeydown={on_textarea_keydown}
                onkeyup={on_textarea_keyup}
                oninput={on_textarea_input}
                value={&textarea.text}
                max_char_count={MAX_CHAR_COUNT}
                error={!invalid_key.is_empty()}
            />
            <KeyboardPreview keys={keyboard.pressed_keys()} />
            <Preview value={&*output} />
            <StatusBar
                invalid_key={&*invalid_key}
                pressed_key_count={keyboard.pressed_key_count()}
            />
        </div>
    }
}
