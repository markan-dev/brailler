use implicit_clone::unsync::{IArray, IString};
use stylist::yew::styled_component;
pub use yew::prelude::*;

use crate::components::BrailleKey;

#[derive(Properties, PartialEq, Eq)]
pub struct KeyboardProps {
    pub keys: IArray<(IString, bool)>,
}

#[styled_component]
pub fn Keyboard(props: &KeyboardProps) -> Html {
    let KeyboardProps { keys } = props;

    let class = css!(
        r#"
        	display: grid;
        	grid-auto-flow: column;
        	grid-template-rows: repeat(3, ${key_size});
        	grid-auto-columns: ${key_size};
        	gap: 0.8rem;
        "#,
        key_size = "1.8rem",
    );

    html! {
        <div {class}>
            for (name, pressed) in keys.iter() {
                <BrailleKey key={name.to_string()} {name} {pressed} />
            }
        </div>
    }
}
