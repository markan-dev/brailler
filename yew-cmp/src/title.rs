use implicit_clone::unsync::IString;
use tw_merge::tw_merge;
use yew::prelude::*;
use yew_autoprops::autoprops;

use crate::Separator;

#[autoprops]
#[component]
pub fn Title(
    #[prop_or_default] children: Html,
    #[prop_or_default] class: Classes,
    #[prop_or_default] id: IString,
) -> Html {
    let class = tw_merge!(
        "py-8",
        "text-4xl",
        "font-bold",
        "scroll-mt-16",
        "text-primary",
        &class.to_string(),
    );

    html! {
        <div {class} {id}>
            <h1 class="px-3 py-1">{ children }</h1>
            <Separator />
        </div>
    }
}
