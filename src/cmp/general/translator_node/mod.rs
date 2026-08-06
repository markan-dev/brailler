use std::collections::{HashMap, HashSet};
use std::convert::Into;

use gloo::storage::{LocalStorage, Storage};
use implicit_clone::unsync::{IArray, IString};
use web_sys::js_sys::futures::spawn_local;
use web_sys::wasm_bindgen::UnwrapThrowExt;
use yew::prelude::*;

use crate::cmp::general::{
    KeyboardPreview, Preview, StatusBar, TextArea, create_io_tokens,
    use_notation,
};
use crate::config::{
    BRAILLE_KEY_NAMES, DELETE_KEY_MAP, INSERT_KEY_MAP, INVALID_KEYS,
    KEY_MODIFIERS, MAX_CHAR_COUNT,
};
use crate::core::braille_char;
use crate::core::node::{is_paste_event, read_clipboard, set_caret_position};
use crate::state::{
    KeyState, KeyboardAction, KeyboardState, TextAreaAction, TextAreaState,
};

#[component]
pub fn TranslatorNode() -> Html {
    let invalid_key = use_state(IString::default);
    let notation = use_notation().unwrap();

    let textarea = {
        let value =
            LocalStorage::get::<String>("textarea_value").unwrap_or_default();
        let save_value = Callback::from(|text: IString| {
            LocalStorage::set("textarea_value", text.to_string())
                .unwrap_throw();
        });
        use_reducer(|| TextAreaState::new(&value, save_value, MAX_CHAR_COUNT))
    };

    let keyboard = {
        let keys = BRAILLE_KEY_NAMES.into_iter().map(IString::from);
        use_reducer(|| KeyboardState::new(keys))
    };

    let io_tokens = use_memo((textarea.value.clone(), *notation), |props| {
        let (input, notation) = props;
        let (parser, translator) = notation.cfg();
        let input_tokens = parser.parse(input);
        let translated_tokens = translator.translate(&input_tokens);
        create_io_tokens(&input_tokens, &translated_tokens)
    });

    {
        let textarea = textarea.clone();
        use_effect_with(textarea.update_caret, move |_| {
            let node = textarea.node_ref.get().unwrap();
            set_caret_position(&node, textarea.caret_pos);
        });
    }

    let on_textarea_blur = {
        let invalid_key = invalid_key.clone();
        let keyboard = keyboard.clone();
        Callback::from(move |_| {
            invalid_key.set("".into());
            keyboard.dispatch(KeyboardAction::Reset);
        })
    };

    let delete_key_map = use_memo((), |()| {
        DELETE_KEY_MAP.into_iter().collect::<HashMap<_, _>>()
    });

    let insert_key_map = use_memo((), |()| {
        INSERT_KEY_MAP.into_iter().collect::<HashMap<_, _>>()
    });
    let invalid_keys =
        use_memo((), |()| INVALID_KEYS.into_iter().collect::<HashSet<_>>());

    let paste_clipboard = {
        let textarea = textarea.clone();
        Callback::from(move |()| {
            let textarea = textarea.clone();
            spawn_local(async move {
                if let Some(text) = read_clipboard().await {
                    textarea.dispatch(TextAreaAction::Insert(text));
                }
            });
        })
    };

    let on_textarea_keydown = {
        let keyboard = keyboard.clone();
        let textarea = textarea.clone();
        let invalid_key = invalid_key.clone();
        use_callback((), move |event: KeyboardEvent, ()| {
            invalid_key.set("".into());

            let event_key = event.key();
            let key = event_key.as_str();

            if let Some(&text) = insert_key_map.get(key) {
                textarea.dispatch(TextAreaAction::Insert(text.into()));
                return;
            }

            if let Some(&offset) = delete_key_map.get(key) {
                textarea.dispatch(TextAreaAction::Delete(offset));
                return;
            }

            if is_paste_event(&event) {
                paste_clipboard.emit(());
                return;
            }

            keyboard.dispatch(KeyboardAction::KeyDown(key.into()));

            let modifier_pressed = KEY_MODIFIERS
                .iter()
                .any(|modifier| event.get_modifier_state(modifier));

            if !modifier_pressed && invalid_keys.contains(key) {
                invalid_key.set(key.into());
            }
        })
    };

    let on_textarea_keyup = {
        let keyboard = keyboard.clone();
        let textarea = textarea.clone();
        use_callback((), {
            move |event: KeyboardEvent, ()| {
                let key = IString::from(event.key());
                keyboard.dispatch(KeyboardAction::KeyUp(key));

                let key_states: IArray<_> =
                    keyboard.keys.values().copied().collect();

                if !key_states.contains(&KeyState::Pressed)
                    && key_states.contains(&KeyState::Released)
                {
                    let dots = key_states
                        .iter()
                        .map(|state| *state == KeyState::Released);

                    let text = braille_char(dots).to_string();
                    textarea.dispatch(TextAreaAction::Insert(text.into()));
                    keyboard.dispatch(KeyboardAction::Reset);
                }
            }
        })
    };

    let pressed_keys = use_memo(keyboard, |keyboard| {
        keyboard
            .keys
            .iter()
            .map(|(name, state)| (name.clone(), *state != KeyState::Reset))
            .collect::<IArray<_>>()
    });

    let pressed_key_count =
        pressed_keys.iter().filter(|(_, pressed)| *pressed).count();

    html! {
        <div class="grid grid-cols-[1fr_auto_1fr] grid-rows-[50vh_2rem] gap-2">
            <TextArea
                node_ref={&textarea.node_ref}
                onblur={on_textarea_blur}
                onkeydown={on_textarea_keydown}
                onkeyup={on_textarea_keyup}
                tokens={&io_tokens.0}
                char_count={textarea.value.chars().count()}
                max_char_count={MAX_CHAR_COUNT}
                error={!invalid_key.is_empty()}
            />
            <KeyboardPreview keys={&*pressed_keys} />
            <Preview tokens={&io_tokens.1} />
            <StatusBar invalid_key={&*invalid_key} {pressed_key_count} />
        </div>
    }
}
