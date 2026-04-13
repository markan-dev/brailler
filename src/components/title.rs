use implicit_clone::unsync::IString;
use yew::prelude::*;

#[derive(Properties, PartialEq, Eq)]
pub struct TitleProps {
    pub default: IString,
    pub hover: IString,
}

#[component]
pub fn Title(props: &TitleProps) -> Html {
    let TitleProps { default, hover } = props;
    html! {
        <div class="title">
            <div class="title-text">
                <span class="default">{ default }</span>
                <span class="hover">{ hover }</span>
            </div>
        </div>
    }
}
