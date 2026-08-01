use implicit_clone::unsync::{IArray, IString};
pub use yew::prelude::*;

use crate::cmp::general::BrailleKey;

#[derive(Properties, PartialEq, Eq)]
pub struct KeyboardPreviewProps {
    pub keys: IArray<(IString, bool)>,
}

#[component]
pub fn KeyboardPreview(props: &KeyboardPreviewProps) -> Html {
    let KeyboardPreviewProps { keys } = props;


    html! {
        <div class="row-span-2 flex flex-col justify-center">
            <div class="grid grid-flow-col grid-rows-3 grid-cols-2 place-items-center gap-2">
                for (name, pressed) in keys.iter() {
                    <BrailleKey key={name.to_string()} {name} {pressed} />
                }
            </div>
        </div>
    }
}
