use implicit_clone::unsync::IString;
use yew::prelude::*;
use yew_autoprops::autoprops;

use crate::cmp::Button;

#[autoprops]
#[component]
pub fn BrailleDot(
    id: usize,
    name: IString,
    pressed: bool,
    onclick: Callback<()>,
) -> Html {
    let class = classes!(
        if pressed {
            "hover:bg-primary"
        } else {
            "bg-secondary text-foreground border-muted hover:bg-secondary"
        },
        "size-10",
        "lg:pointer-events-none",
    );

    let value = if pressed {
        &id.to_string()
    } else {
        &name.to_uppercase()
    };

    html! {
        <Button no_focus=true {class} {onclick}>
            <span class="lg:hidden">{ id }</span>
            <span class="hidden lg:inline">{ value }</span>
        </Button>
    }
}
