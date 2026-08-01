use gloo::utils::document;
use web_sys::wasm_bindgen::prelude::*;
use web_sys::{Element, Node};

use crate::config::SCROLL_OFFSET;
use crate::core::node::{
    children, node_selections, scroll_into_view, select_range, text_content,
};

#[must_use]
pub fn caret_position(node: &Node) -> Option<usize> {
    node_selections(node).next().map(|range| range.start)
}

pub fn set_caret_position(node: &Node, offset: usize) {
    if let Some((element, offset)) = element_at_position(node, offset) {
        let range = document().create_range().unwrap_throw();
        range.set_end(&element, offset as u32).unwrap_throw();
        range.collapse();
        select_range(&range);
        scroll_into_view(&element, SCROLL_OFFSET);
    }
}

#[must_use]
pub fn element_at_position(
    node: &Node,
    mut position: usize,
) -> Option<(Element, usize)> {
    for element in children(node) {
        let len = text_content(&element).chars().count();
        if position <= len {
            let normalized = normalize_element(element, position);
            return Some(normalized);
        }
        position -= len;
    }
    None
}

#[must_use]
fn normalize_element(element: Element, position: usize) -> (Element, usize) {
    let at_end = text_content(&element).chars().count() == position;
    if at_end && let Some(node) = element.next_element_sibling() {
        (node, 0)
    } else {
        (element.upcast_into(), position)
    }
}
