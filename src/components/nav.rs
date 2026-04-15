use stylist::yew::styled_component;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct NavProps {
    #[prop_or_default]
    pub children: Html,
}

#[styled_component]
pub fn Nav(props: &NavProps) -> Html {
    let NavProps { children } = props;

    let class = css!(
        r#"
        	display: flex;
        	flex-flow: column;
        	justify-content: space-evenly;
        	align-items: center;
        "#,
    );

    html! { <nav {class}>{ children }</nav> }
}
