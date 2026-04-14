mod caret;
mod file;
mod selection;

pub use caret::*;
pub use file::*;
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

pub fn scroll_into_view(node: &Node) {
    node.dyn_ref::<Element>().unwrap_throw().scroll_into_view();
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

#[must_use]
pub fn elem_by_id(id: &str) -> Option<Element> {
    gloo::utils::document().get_element_by_id(id)
}

pub fn focus(node: &Node) {
    node.dyn_ref::<HtmlElement>()
        .unwrap_throw()
        .focus()
        .unwrap_throw();
}
