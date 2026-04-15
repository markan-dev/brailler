use stylist::yew::styled_component;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct MainProps {
    #[prop_or_default]
    pub children: Html,
}

#[styled_component]
pub fn Main(props: &MainProps) -> Html {
    let MainProps { children } = props;

    let main_style = css!(
        r#"
        	flex: 1 0 auto;
        	display: flex;
        	align-items: center;
        	justify-content: center;
        "#
    );
    let section_style = css!(
        r#"
        	display: flex;
        	flex-flow: column;
        	gap: 1rem;
        	width: 90%;
        "#
    );

    html! {
        <main class={main_style}>
            <section class={section_style}>{ children }</section>
        </main>
    }
}
