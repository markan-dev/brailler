use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct MainProps {
    #[prop_or_default]
    pub children: Html,
}

#[component]
pub fn Main(props: &MainProps) -> Html {
    let MainProps { children } = props;
    html! { <main class="container mx-auto px-6 py-16 min-h-screen">{ children }</main> }
}
