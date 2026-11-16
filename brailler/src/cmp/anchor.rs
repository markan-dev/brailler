use implicit_clone::unsync::IString;
use tw_merge::tw_merge;
use yew::prelude::*;
use yew_autoprops::autoprops;

#[autoprops]
#[component]
pub fn Anchor(
    #[prop_or_default] children: Html,
    #[prop_or_default] class: Classes,
    #[prop_or_default] new_tab: bool,
    #[prop_or_default] no_focus: bool,
    #[prop_or_default] title: IString,
    href: IString,
) -> Html {
    let target = new_tab.then_some("_blank");
    let tabindex = no_focus.then_some("-1");
    let class = tw_merge!("hover:underline", &class.to_string());

    html! { <a {class} {target} {href} {title} {tabindex}>{ children }</a> }
}
