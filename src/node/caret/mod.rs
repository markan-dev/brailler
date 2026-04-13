use web_sys::wasm_bindgen::prelude::*;
use web_sys::{Element, Node};

use crate::node::{self, children, select_range, text_content};

#[must_use]
pub fn get_caret_position(node: &Node) -> Option<usize> {
    node::get_node_selection_ranges(node)
        .next()
        .map(|range| range.start)
}

pub fn set_caret_position(node: &Node, offset: usize) {
    if let Some((element, offset)) = element_at_position(node, offset) {
        let range = node::create_range();
        range.set_end(&element, offset as u32).unwrap_throw();
        range.collapse();
        select_range(&range);
        element.scroll_into_view();
    }
}

#[must_use]
pub fn element_at_position(
    node: &Node,
    position: usize,
) -> Option<(Element, usize)> {
    children(node)
        .scan(position, |position, element| {
            let len = text_content(&element).chars().count();
            if *position <= len {
                Some(Some((element, *position)))
            } else {
                *position -= len;
                Some(None)
            }
        })
        .find_map(|options| options)
        .map(normalize_element_position)
}

#[must_use]
fn normalize_element_position(props: (Element, usize)) -> (Element, usize) {
    let (element, offset) = props;
    let at_end = text_content(&element).chars().count() == offset;
    if at_end && let Some(node) = element.next_element_sibling() {
        (node, 0)
    } else {
        (element.upcast_into(), offset)
    }
}
