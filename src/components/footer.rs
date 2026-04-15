use stylist::yew::styled_component;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct FooterProps {
    #[prop_or_default]
    pub children: Html,
}

#[styled_component]
pub fn Footer(props: &FooterProps) -> Html {
    let FooterProps { children } = props;

    let class = css!(
        r#"
        	font-size: 0.8rem;
        	padding-block: 0.5rem;
        	text-align: center;
        "#
    );

    html! {
        <footer>
            <section {class}>{ children }</section>
        </footer>
    }
}
