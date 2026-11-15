use implicit_clone::unsync::IString;
use tw_merge::tw_merge;
use yew::prelude::*;
use yew_autoprops::autoprops;

use crate::Badge;

#[autoprops]
#[component]
pub fn FieldSet(
    #[prop_or_default] children: Html,
    #[prop_or_default] class: Classes,
    legend: IString,
) -> Html {
    let class = tw_merge!(
        "px-2",
        "py-1",
        "bg-secondary",
        "rounded-lg",
        "border",
        "border-muted",
        "shadow",
        &class.to_string(),
    );

    html! {
        <fieldset {class}>
            <legend>
                <Badge class="bg-primary text-background">{ legend }</Badge>
            </legend>
            { children }
        </fieldset>
    }
}
