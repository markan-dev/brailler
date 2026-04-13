use std::iter;
use std::ops::Range;

use web_sys::wasm_bindgen::prelude::*;
use web_sys::{Node, Selection};

#[must_use]
pub fn selection() -> Option<Selection> {
    gloo::utils::window().get_selection().unwrap_throw()
}

#[must_use]
pub fn selection_ranges() -> Option<impl Iterator<Item = web_sys::Range>> {
    let selection = selection()?;
    (0..selection.range_count())
        .map(move |index| selection.get_range_at(index).unwrap_throw())
        .into()
}

#[must_use]
pub fn create_range() -> web_sys::Range {
    gloo::utils::document().create_range().unwrap_throw()
}

pub fn select_node(node: &Node) {
    let range = create_range();
    range.select_node_contents(node).unwrap_throw();
    select_range(&range);
}

pub fn select_range(range: &web_sys::Range) {
    if let Some(selection) = selection() {
        selection.remove_all_ranges().unwrap_throw();
        selection.add_range(range).unwrap_throw();
    }
}

#[must_use]
pub fn get_node_selection_ranges(
    node: &Node,
) -> Box<dyn Iterator<Item = Range<usize>>> {
    if let Some(ranges) = selection_ranges() {
        let selection_ranges = ranges
            .filter({
                let node = node.clone();
                move |range| is_node_selection(&node, range)
            })
            .map({
                let node = node.clone();
                move |range| create_node_selection_range(&node, &range)
            });
        Box::new(selection_ranges)
    } else {
        Box::new(iter::empty())
    }
}

fn is_node_selection(node: &Node, range: &web_sys::Range) -> bool {
    let node = node.clone();
    let common_node = range.common_ancestor_container().unwrap_throw();
    iter::successors(Some(common_node), Node::parent_node)
        .take(3)
        .any(|parent_node| parent_node == node)
}

#[must_use]
fn create_node_selection_range(
    node: &Node,
    range: &web_sys::Range,
) -> Range<usize> {
    let start_range = create_range();
    start_range.select_node_contents(node).unwrap_throw();

    let start_node = range.start_container().unwrap_throw();
    let offset = range.start_offset().unwrap_throw();
    start_range.set_end(&start_node, offset).unwrap_throw();

    let start = start_range.to_string().length() as usize;
    let length = range.to_string().length() as usize;
    start..start + length
}
