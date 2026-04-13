use implicit_clone::unsync::IString;
use yew::prelude::*;

#[derive(Properties, PartialEq, Eq)]
pub struct BrailleKeyProps {
    pub name: IString,
    pub pressed: bool,
}

#[component]
pub fn BrailleKey(props: &BrailleKeyProps) -> Html {
    let BrailleKeyProps { name, pressed } = props;
    let class = classes!("key", pressed.then_some("pressed"));
    html! {
        <div {class}>
            { name.to_uppercase() }
        </div>
    }
}
