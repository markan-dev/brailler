mod caret;
mod selection;

pub use caret::*;
pub use selection::*;

use implicit_clone::unsync::IString;
use web_sys::wasm_bindgen::prelude::*;
use web_sys::{Element, HtmlElement, Node};
use yew::KeyboardEvent;

pub fn children(node: &Node) -> impl Iterator<Item = Element> {
    let element = node.dyn_ref::<Element>().unwrap_throw();
    let children = element.children();
    (0..children.length()).map(move |index| children.item(index).unwrap_throw())
}

pub fn scroll_into_view(node: &Node, offset: i32) {
    let element = node.dyn_ref::<HtmlElement>().unwrap_throw();
    let parent = element
        .parent_node()
        .unwrap_throw()
        .dyn_into::<HtmlElement>()
        .unwrap_throw();
    parent.set_scroll_top(element.offset_top() - offset);
}

#[must_use]
pub fn text_content(node: &Node) -> IString {
    node.text_content().unwrap_or_default().into()
}

#[must_use]
pub fn is_paste_event(event: &KeyboardEvent) -> bool {
    (event.ctrl_key() || event.meta_key()) && event.key().to_lowercase() == "v"
}

pub fn toggle_class(node: &Node, class: &str, enabled: bool) {
    node.dyn_ref::<Element>()
        .unwrap_throw()
        .class_list()
        .toggle_with_force(class, enabled)
        .unwrap_throw();
}

#[allow(clippy::future_not_send)]
pub async fn read_clipboard() -> Option<IString> {
    gloo::utils::window()
        .navigator()
        .clipboard()
        .read_text()
        .await
        .ok()
        .map(|text| IString::from(text.as_string().unwrap_throw()))
}

pub fn focus(node: &Node) {
    node.dyn_ref::<HtmlElement>()
        .unwrap_throw()
        .focus()
        .unwrap_throw();
}
