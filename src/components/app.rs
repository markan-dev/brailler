use std::iter;

use implicit_clone::unsync::{IArray, IString};
use web_sys::js_sys::futures::spawn_local;
use yew::prelude::*;

use crate::components::{
    Footer, FooterLink, InputContainer, Keyboard, Main, Nav, NavButton,
    Preview, StatusBar, TextArea, Title, create_io_tokens,
};
use crate::config::{
    BRAILLE_KEY_NAMES, DELETE_KEY_MAP, FILE_NAME, INSERT_KEY_MAP, INVALID_KEYS,
    KEY_MODIFIERS, MAX_CHAR_COUNT, MIME,
};
use crate::core::{BrailleNotation, BrailleNotationConfig, braille_char};
use crate::node::{self, download_file, is_paste_event, read_clipboard};
use crate::state::{
    BrailleKeyboardState, BrailleTextAreaState, KeyState, KeyboardAction,
    Store, TextAreaAction,
};

#[component]
pub fn App() -> Html {
    let error_message = use_state(|| IString::Static(""));
    let notation = use_state(|| Store::NOTATION.get());

    let textarea = {
        let value = IString::from(Store::TEXTAREA_VALUE.get());
        use_reducer(|| BrailleTextAreaState::new(&value, MAX_CHAR_COUNT))
    };

    let keyboard = {
        let keys = BRAILLE_KEY_NAMES
            .iter()
            .copied()
            .map(IString::from)
            .zip(iter::repeat_with(KeyState::default))
            .collect();
        use_reducer(|| BrailleKeyboardState { keys })
    };

    let io_tokens = use_memo((textarea.value.clone(), *notation), |props| {
        let (input, notation) = props;
        let BrailleNotationConfig {
            parser, translator, ..
        } = notation.cfg();

        let input_tokens = parser.parse(input);
        let translated_tokens = translator.translate(&input_tokens);
        create_io_tokens(&input_tokens, &translated_tokens)
    });

    use_effect_with(*notation, |notation| {
        let favicon = node::elem_by_id("favicon").unwrap();
        let href = notation.cfg().favicon_path;
        favicon.set_attribute("href", href).unwrap();
    });

    {
        let error_message = error_message.clone();
        use_effect_with(textarea.value.clone(), move |_| {
            error_message.set("".into());
        });
    }
    {
        let textarea = textarea.clone();
        use_effect_with(textarea.update_caret, move |_| {
            let node = textarea.node_ref.get().unwrap();
            node::set_caret_position(&node, textarea.caret_pos);
        });
    }

    let on_notation_button_click = {
        let node_ref = textarea.node_ref.clone();
        let notation = notation.clone();
        Callback::from(move |_| {
            notation.set(notation.cycle());
            node::focus(&node_ref.get().unwrap());
            Store::NOTATION.set(*notation);
        })
    };

    let on_download_button_click = {
        let textarea = textarea.clone();
        Callback::from(move |_| {
            download_file(FILE_NAME, MIME, &textarea.value);
        })
    };

    let on_textarea_blur = {
        let error_message = error_message.clone();
        Callback::from(move |_| error_message.set("".into()))
    };

    let delete_key_map = use_memo((), |()| {
        DELETE_KEY_MAP
            .iter()
            .map(|(name, offset)| (IString::from(*name), *offset))
            .collect::<im::HashMap<_, _>>()
    });

    let insert_key_map = use_memo((), |()| {
        INSERT_KEY_MAP
            .iter()
            .map(|(name, char)| (IString::from(*name), IString::from(*char)))
            .collect::<im::HashMap<_, _>>()
    });
    let invalid_keys = use_memo((), |()| {
        INVALID_KEYS
            .iter()
            .map(|key| IString::from(*key))
            .collect::<im::HashSet<IString>>()
    });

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
        let error_message = error_message.clone();
        use_callback((), move |event: KeyboardEvent, ()| {
            if is_paste_event(&event) {
                paste_clipboard.emit(());
                return;
            }

            let key = IString::from(event.key());
            if let Some(text) = insert_key_map.get(&key) {
                textarea.dispatch(TextAreaAction::Insert(text.into()));
                return;
            }

            if let Some(offset) = delete_key_map.get(&key) {
                textarea.dispatch(TextAreaAction::Delete(*offset));
                return;
            }

            keyboard.dispatch(KeyboardAction::KeyDown(key.clone()));

            let modifier_pressed = KEY_MODIFIERS
                .iter()
                .any(|modifier| event.get_modifier_state(modifier));

            if !modifier_pressed && invalid_keys.contains(&key) {
                let message = format!("{} to zły klawisz!", key.to_uppercase());
                error_message.set(message.into());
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

    html! {
        <>
            <ContextProvider<BrailleNotation> context={*notation}>
                <Main>
                    <Title
                        default="Brailler"
                        hover="⠨⠃⠗⠁⠊⠇⠇⠑⠗"
                    />
                    <InputContainer>
                        <TextArea
                            node_ref={&textarea.node_ref}
                            onblur={on_textarea_blur}
                            onkeydown={on_textarea_keydown}
                            onkeyup={on_textarea_keyup}
                            tokens={io_tokens.0.clone()}
                            is_error={!error_message.is_empty()}
                        />
                        <Nav>
                            <NavButton
                                onclick={on_notation_button_click}
                                title="Zmień notację"
                            >
                                { notation.cfg().icon }
                            </NavButton>
                            <Keyboard keys={&*pressed_keys} />
                            <NavButton
                                onclick={on_download_button_click}
                                title="Pobierz"
                            >
                                { "󰇚" }
                            </NavButton>
                        </Nav>
                        <Preview tokens={io_tokens.1.clone()} />
                    </InputContainer>
                    <StatusBar
                        error_message={&*error_message}
                        char_count={textarea.value.chars().count()}
                        max_char_count={MAX_CHAR_COUNT}
                    />
                </Main>
            </ContextProvider<BrailleNotation>>
            <Footer>
                { "Autor: " }
                <FooterLink href="https://codeberg.org/markan">
                    { "Marek Kandulski" }
                </FooterLink>
            </Footer>
        </>
    }
}
