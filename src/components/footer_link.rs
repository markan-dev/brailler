use implicit_clone::unsync::IString;
use yew::prelude::*;

#[derive(Properties, PartialEq)]
pub struct FooterLinkProps {
    #[prop_or_default]
    pub children: Html,
    #[prop_or_default]
    pub href: IString,
}

#[component]
pub fn FooterLink(props: &FooterLinkProps) -> Html {
    let FooterLinkProps { children, href } = props;
    html! { <a class="footer-link" {href}>{ children }</a> }
}
