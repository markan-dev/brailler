use braille_parser::braille_char::BRAILLE_DOT_COUNT;
use implicit_clone::unsync::IString;
pub use yew::prelude::*;
pub use yew_autoprops::autoprops;

use crate::cmp::Button;
use crate::cmp::translator::BrailleDot;
use crate::state::BInputAction;

#[autoprops]
#[component]
pub fn BrailleKeyboard(
    keys: [(IString, bool); BRAILLE_DOT_COUNT],
    toggle_key: Callback<IString>,
    dispatch_action: Callback<BInputAction>,
    resolve_chord: Callback<()>,
    visible: bool,
) -> Html {
    let keyboard = [
        ("󰭜", BInputAction::Delete(-1)),
        ("󰹿", BInputAction::Delete(1)),
        ("", BInputAction::MoveCaret(-1)),
        ("", BInputAction::MoveCaret(1)),
        ("󱁐", BInputAction::Insert(IString::from(" "))),
        ("", BInputAction::Insert(IString::from("\n"))),
    ];

    let mk_toggle = |name: &IString| {
        let toggle_key = toggle_key.clone();
        let name = (*name).clone();
        Callback::from(move |()| toggle_key.emit(name.clone()))
    };

    let mk_dispatcher = |action: BInputAction| {
        let dispatch_action = dispatch_action.clone();
        Callback::from(move |()| dispatch_action.emit(action.clone()))
    };

    let onmousedown = Callback::from(|e: MouseEvent| e.prevent_default());

    let class = classes!(
        if visible { "flex" } else { "hidden lg:flex" },
        "row-span-2",
        "items-center",
        "justify-center",
        "gap-4",
        "bottom-0",
        "inset-x-0",
        "fixed",
        "lg:static",
        "py-2",
        "bg-background/60",
        "backdrop-blur",
    );

    html! {
        <div {class} {onmousedown}>
            <div
                class="grid grid-flow-col grid-rows-3 grid-cols-2 place-items-center gap-2"
            >
                for (i, (name, pressed)) in keys.iter().enumerate() {
                    <BrailleDot id={i + 1} key={name.as_str()} {name} {pressed} onclick={mk_toggle(name)} />
                }
            </div>
            <Button no_focus=true onclick={resolve_chord} class="lg:hidden size-10 text-2xl">
                { "" }
            </Button>
            <div class="lg:hidden grid grid-cols-2 grid-rows-3 auto-cols-10 auto-rows-10 gap-2">
                for (value, action) in keyboard {
                    <Button no_focus=true class="text-2xl size-10" onclick={mk_dispatcher(action)}>
                        { value }
                    </Button>
                }
            </div>
        </div>
    }
}
