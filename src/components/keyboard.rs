use implicit_clone::unsync::{IArray, IString};
pub use yew::prelude::*;

use crate::components::BrailleKey;

#[derive(Properties, PartialEq, Eq)]
pub struct BrailleKeyboardProps {
    pub keys: IArray<(IString, bool)>,
}

#[component]
pub fn Keyboard(props: &BrailleKeyboardProps) -> Html {
    let BrailleKeyboardProps { keys } = props;
    html! {
        <div class="keyboard">
            for (name, pressed) in keys.iter() {
                <BrailleKey key={name.to_string()} {name} {pressed} />
            }
        </div>
    }
}
