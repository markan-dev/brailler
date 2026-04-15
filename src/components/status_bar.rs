use implicit_clone::unsync::IString;
use stylist::yew::styled_component;
use yew::prelude::*;

use crate::components::use_theme;
use crate::core::{BrailleNotation, BrailleNotationConfig, Theme};

#[derive(Properties, PartialEq, Eq)]
pub struct StatusBarProps {
    pub error_message: IString,
    pub char_count: usize,
    pub max_char_count: usize,
}

#[styled_component]
pub fn StatusBar(props: &StatusBarProps) -> Html {
    let StatusBarProps {
        error_message,
        char_count,
        max_char_count,
    } = props;

    let notation = use_context::<BrailleNotation>().unwrap();
    let BrailleNotationConfig {
        name: notation_name,
        color: notation_color,
        ..
    } = notation.cfg();

    let theme = use_theme();
    let Theme {
        status_bg_color,
        bg_color,
        error_color,
        ..
    } = theme.cfg();

    let container_class = css!(
        r#"
        	font-size: 1.1rem;
        	user-select: none;
        	background-color: ${status_bg_color};
        	display: grid;
        	grid-template-columns: auto 1fr auto;
        	align-items: center;
        	gap: 0.6rem;
        "#,
        status_bg_color = status_bg_color,
    );
    let notation_name_class = css!(
        r#"
        	background-color: ${notation_color};
        	color: ${bg_color};
        	padding: 1px 0.6rem;
        "#,
        notation_color = notation_color,
        bg_color = bg_color,
    );
    let error_message_class = css!(
        r#"
        	color: ${error_color};
        "#,
        error_color = error_color,
    );
    let char_count_class = css!(
        r#"
        	padding: 1px 0.6rem;
        "#
    );

    html! {
        <div class={container_class}>
            <div class={notation_name_class}>{ notation_name }</div>
            <div class={error_message_class}>{ error_message }</div>
            <div class={char_count_class}>
                { format!("{}/{}", char_count, max_char_count) }
            </div>
        </div>
    }
}
