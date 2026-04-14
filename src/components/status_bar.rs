use implicit_clone::unsync::IString;
use yew::prelude::*;

use crate::core::BrailleNotation;

#[derive(Properties, PartialEq, Eq)]
pub struct StatusBarProps {
    pub error_message: IString,
    pub char_count: usize,
    pub max_char_count: usize,
}

#[component]
pub fn StatusBar(props: &StatusBarProps) -> Html {
    let StatusBarProps {
        error_message,
        char_count,
        max_char_count,
    } = props;
    let notation = use_context::<BrailleNotation>().unwrap();
    let notation_name = notation.cfg().name.to_uppercase();

    html! {
        <div class="status-bar">
            <div class="notation-name">{ notation_name }</div>
            <div class="error-message">{ error_message }</div>
            <div class="char-count-display">
                { format!("{}/{}", char_count, max_char_count) }
            </div>
        </div>
    }
}
