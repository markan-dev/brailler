use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct FooterProps {
    #[prop_or_default]
    pub children: Html,
}

#[component]
pub fn Footer(props: &FooterProps) -> Html {
    let FooterProps { children } = props;
    html! {
        <footer>
            <section class="footer">{ children }</section>
        </footer>
    }
}
