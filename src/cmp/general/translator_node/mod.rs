use std::collections::{HashMap, HashSet};

use implicit_clone::unsync::IString;
use web_sys::js_sys::futures::spawn_local;
use yew::prelude::*;

use crate::cmp::general::{
    KeyboardPreview, Preview, StatusBar, TextArea, create_io_tokens,
    use_notation,
};
use crate::config::{
    BRAILLE_KEY_NAMES, DELETE_KEY_MAP, INSERT_KEY_MAP, INVALID_KEYS,
    MAX_CHAR_COUNT,
};
use crate::core::braille_char;
use crate::core::node::{
    modifier_pressed, read_clipboard, set_caret_position, super_pressed,
    write_clipboard,
};
use crate::state::{
    KeyboardAction, KeyboardState, TextAreaAction, TextAreaState,
};

#[component]
pub fn TranslatorNode() -> Html {
    let notation = use_notation().unwrap();
    let invalid_key = use_state(IString::default);
    let textarea = use_reducer(TextAreaState::new);
    let keyboard = use_reducer(|| KeyboardState::new(BRAILLE_KEY_NAMES));

    let key_maps = use_memo((), |()| {
        (
            INSERT_KEY_MAP.into_iter().collect::<HashMap<_, _>>(),
            DELETE_KEY_MAP.into_iter().collect::<HashMap<_, _>>(),
            INVALID_KEYS.into_iter().collect::<HashSet<_>>(),
        )
    });

    let io_tokens = use_memo((textarea.text.clone(), *notation), |props| {
        let (input, notation) = props;
        let (parser, translator) = notation.cfg();
        let input_tokens = parser.parse(input);
        let translated_tokens = translator.translate(&input_tokens);
        create_io_tokens(&input_tokens, &translated_tokens)
    });

    {
        let textarea = textarea.clone();
        use_effect_with(textarea.update_caret, move |_| {
            if let Some(node) = textarea.node_ref.get() {
                set_caret_position(&node, textarea.caret_pos);
            }
        });
    }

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

    let copy_to_clipboard = {
        let textarea = textarea.clone();
        Callback::from(move |()| {
            let textarea = textarea.clone();
            spawn_local(async move {
                write_clipboard(&textarea.text).await;
            });
        })
    };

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
        let textarea = textarea.clone();
        let invalid_key = invalid_key.clone();
        use_callback((), move |event: KeyboardEvent, ()| {
            let (insert_keys, delete_keys, invalid_keys) = &*key_maps;
            invalid_key.set(IString::default());

            let event_key = event.key();
            let key = event_key.as_str();

            if super_pressed(&event) {
                match key {
                    "v" => paste_clipboard.emit(()),
                    "y" => textarea.dispatch(TextAreaAction::Redo),
                    "z" => textarea.dispatch(TextAreaAction::Undo),
                    "x" => {
                        copy_to_clipboard.emit(());
                        textarea.dispatch(TextAreaAction::Insert(
                            IString::default(),
                        ));
                    }
                    _ => (),
                }
            } else if let Some(&text) = insert_keys.get(key) {
                textarea.dispatch(TextAreaAction::Insert(text.into()));
            } else if let Some(&offset) = delete_keys.get(key) {
                textarea.dispatch(TextAreaAction::Delete(offset));
            } else {
                keyboard.dispatch(KeyboardAction::KeyDown(key.into()));
                if !modifier_pressed(&event) && invalid_keys.contains(key) {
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

    html! {
        <div class="grid grid-cols-[1fr_auto_1fr] grid-rows-[50vh_2rem] gap-2">
            <TextArea
                node_ref={&textarea.node_ref}
                onblur={on_textarea_blur}
                onkeydown={on_textarea_keydown}
                onkeyup={on_textarea_keyup}
                tokens={&io_tokens.0}
                char_count={textarea.text.chars().count()}
                max_char_count={MAX_CHAR_COUNT}
                error={!invalid_key.is_empty()}
            />
            <KeyboardPreview keys={keyboard.pressed_keys()} />
            <Preview tokens={&io_tokens.1} />
            <StatusBar
                invalid_key={&*invalid_key}
                pressed_key_count={keyboard.pressed_key_count()}
            />
        </div>
    }
}
