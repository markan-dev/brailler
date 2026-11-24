use implicit_clone::unsync::IString;
#[allow(clippy::wildcard_imports)]
use tw_merge::*;
use yew::prelude::*;
use yew_autoprops::autoprops;

#[derive(TwClass)]
#[tw(
    class = "cursor-pointer select-none rounded-lg border focus-visible:border-primary"
)]
struct BtnStyle {
    size: BtnSize,
    color: BtnColor,
}

#[derive(TwVariant, PartialEq)]
pub enum BtnSize {
    #[tw(default, class = "h-10 px-3")]
    Default,
    #[tw(class = "size-10")]
    Square,
    #[tw(class = "h-12 w-full")]
    Wide,
}

#[derive(TwVariant, PartialEq)]
pub enum BtnColor {
    #[tw(
        default,
        class = "bg-primary text-background border-primary hover:bg-primary/90 shadow"
    )]
    Primary,
    #[tw(
        class = "bg-secondary border-muted hover:border-primary hover:bg-muted/60 shadow"
    )]
    Inversed,
    #[tw(class = "bg-primary text-background border-primary")]
    Active,
    #[tw(class = "border-transparent hover:bg-muted/60")]
    Transparent,
}

#[autoprops]
#[component]
pub fn Button(
    #[prop_or_default] value: IString,
    #[prop_or(BtnSize::Default)] size: &BtnSize,
    #[prop_or(BtnColor::Primary)] color: &BtnColor,
    #[prop_or_default] class: Classes,
    #[prop_or_default] no_focus: bool,
    #[prop_or_default] title: IString,
    #[prop_or_default] onclick: Callback<()>,
) -> Html {
    let tabindex = no_focus.then_some("-1");
    let onclick = Callback::from(move |_| onclick.emit(()));
    let onmousedown =
        no_focus.then(|| Callback::from(|e: MouseEvent| e.prevent_default()));

    let class = BtnStyle::builder()
        .size(*size)
        .color(*color)
        .with_class(class.to_string());

    html! {
        <input
            type="button"
            {class}
            {value}
            {title}
            {tabindex}
            {onmousedown}
            {onclick}
        />
    }
}
