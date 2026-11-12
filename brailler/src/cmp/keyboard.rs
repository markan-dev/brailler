use braille_parser::braille_char::BRAILLE_DOT_COUNT;
use implicit_clone::unsync::{IString};
pub use yew::prelude::*;
pub use yew_autoprops::autoprops;

use crate::cmp::BrailleKey;
use crate::state::UseBrailleKeyboardHandle;

#[autoprops]
#[component]
pub fn Keyboard(
    keys: [(IString, bool); BRAILLE_DOT_COUNT],
    state: UseBrailleKeyboardHandle,
    commit: Callback<()>,
) -> Html {
    let create_set_state = |key: IString| {
        let state = state.clone();
        Callback::from(move |pressed: bool| {
            if pressed {
                state.release(&key);
            } else {
                state.reset(&key);
            }
        })
    };

    let onclick = Callback::from(move |_| commit.emit(()));

    html! {
        <div class="row-span-2 flex flex-col justify-center gap-2">
            <div class="grid grid-flow-col grid-rows-3 grid-cols-2 place-items-center gap-2">
                for (name, pressed) in keys {
                    <BrailleKey key={name.as_str()} name={&name} {pressed} set_state={create_set_state(name.clone())} />
                }
            </div>
            <button
                {onclick}
                tabindex="-1"
                class="border-gray-300 dark:border-gray-700 bg-gray-200 dark:bg-gray-800 rounded-lg shadow h-8 text-2xl border hover:border-blue-600 flex justify-center items-center hover:dark:border-blue-400 text-blue-600 dark:text-blue-400">
                {""}
            </button>
        </div>
    }
}
