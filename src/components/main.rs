use yew::prelude::*;

use crate::core::BrailleNotation;

#[derive(Properties, PartialEq)]
pub struct MainProps {
    #[prop_or_default]
    pub children: Html,
}

#[component]
pub fn Main(props: &MainProps) -> Html {
    let MainProps { children } = props;
    let notation = use_context::<BrailleNotation>().unwrap();
    let style = format!("--notation-color: {}", notation.cfg().color);

    html! {
        <main>
            <section class="main" {style}>
                { children }
            </section>
        </main>
    }
}
