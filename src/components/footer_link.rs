use implicit_clone::unsync::IString;
use stylist::yew::styled_component;
use yew::prelude::*;

use crate::components::use_theme;
use crate::core::Theme;

#[derive(Properties, PartialEq)]
pub struct FooterLinkProps {
    #[prop_or_default]
    pub children: Html,
    #[prop_or_default]
    pub href: IString,
}

#[styled_component]
pub fn FooterLink(props: &FooterLinkProps) -> Html {
    let FooterLinkProps { children, href } = props;

    let theme = use_theme();
    let Theme {
        error_color,
        highlight_color,
        ..
    } = theme.cfg();

    let class = css!(
        r#"
        	display: inline;
        	color: inherit;
        	outline: none;
        	cursor: pointer;

            :focus-visible {
            	color: ${focus_color};
            }

            :hover {
            	color: ${hover_color};
            }
        "#,
        focus_color = error_color,
        hover_color = highlight_color,
    );

    html! { <a {class} {href}>{ children }</a> }
}
