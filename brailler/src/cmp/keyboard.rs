use braille_parser::braille_char::BRAILLE_DOT_COUNT;
use implicit_clone::unsync::IString;
pub use yew::prelude::*;
pub use yew_autoprops::autoprops;

use yew_cmp::Button;
use crate::state::UseBrailleKeyboardHandle;
use crate::cmp::BrailleKey;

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

    let onclick = Callback::from(move |()| commit.emit(()));

    html! {
        <div class="row-span-2 flex flex-col items-center justify-center gap-2 fixed bottom-0 inset-x-0 lg:static py-2 bg-background/60 backdrop-blur shadow-lg z-50 lg:shadow-none">
            <div class="grid grid-flow-col grid-rows-3 grid-cols-4 lg:grid-cols-2 place-items-center gap-2">
                for (name, pressed) in keys {
                    <BrailleKey key={name.as_str()} name={&name} {pressed} set_state={create_set_state(name.clone())} />
                }
                <Button {onclick} no_focus=true class="h-10 col-span-full w-full text-3xl row-start-3 col-start-3 lg:row-start-4 lg:col-start-1"> {""}
                </Button>
            </div>
        </div>
    }
}
