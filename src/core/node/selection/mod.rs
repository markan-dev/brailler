use std::iter;
use std::ops::Range;

use gloo::utils::{document, window};
use web_sys::Node;
use web_sys::wasm_bindgen::prelude::*;

pub fn select_node(node: &Node) {
    let range = document().create_range().unwrap_throw();
    range.select_node_contents(node).unwrap_throw();
    select_range(&range);
}

pub fn select_range(range: &web_sys::Range) {
    if let Some(selection) = window().get_selection().unwrap_throw() {
        selection.remove_all_ranges().unwrap_throw();
        selection.add_range(range).unwrap_throw();
    }
}

#[must_use]
pub fn node_selections(node: &Node) -> Box<dyn Iterator<Item = Range<usize>>> {
    let Some(selection) = window().get_selection().unwrap_throw() else {
        return Box::new(iter::empty());
    };

    let node = node.clone();
    let selections = (0..selection.range_count())
        .map(move |index| selection.get_range_at(index).unwrap_throw())
        .filter_map(move |range| {
            is_node_selection(&node, &range)
                .then(|| range_from_selection(&node, &range))
        });
    Box::new(selections)
}

fn is_node_selection(node: &Node, range: &web_sys::Range) -> bool {
    let node = node.clone();
    let common_node = range.common_ancestor_container().unwrap_throw();
    iter::successors(Some(common_node), Node::parent_node)
        .take(3)
        .any(|parent_node| parent_node == node)
}

#[must_use]
fn range_from_selection(node: &Node, range: &web_sys::Range) -> Range<usize> {
    let start_range = document().create_range().unwrap_throw();
    start_range.select_node_contents(node).unwrap_throw();

    let start_node = range.start_container().unwrap_throw();
    let offset = range.start_offset().unwrap_throw();
    start_range.set_end(&start_node, offset).unwrap_throw();

    let start = start_range.to_string().length() as usize;
    let length = range.to_string().length() as usize;
    start..start + length
}
