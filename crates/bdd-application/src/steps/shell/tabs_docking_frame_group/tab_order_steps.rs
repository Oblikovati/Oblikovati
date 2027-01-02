// SPDX-License-Identifier: GPL-2.0-only
//! Steps that drag document tabs to another place in the strip (#4308).

use super::tab_driver as tabs;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use tabs::OpenTab;

const DRAG_STEPS: usize = 24;

/// The open documents from left to right, as the strip draws them.
fn strip_order(world: &BddWorld) -> Vec<u64> {
    let count = world.shell.open_documents.len();
    let open = (0..count).map(|position| tabs::opened(world, position));
    let mut places: Vec<(i16, u64)> = open
        .map(|tab| (tabs::center(&tabs::tab_node(world, &tab))[0], tab.id))
        .collect();
    places.sort_unstable();
    places.into_iter().map(|(_, id)| id).collect()
}

fn place_of(world: &BddWorld, tab: &OpenTab) -> usize {
    let order = strip_order(world);
    let place = order.iter().position(|id| *id == tab.id);
    place.unwrap_or_else(|| panic!("expected {tab:?} in the strip order {order:?}"))
}

fn drag_over(world: &mut BddWorld, moved: &OpenTab, target: &OpenTab) {
    let from = tabs::center(&tabs::tab_node(world, moved));
    let to = tabs::center(&tabs::tab_node(world, target));
    world
        .drag_between(from, to, DRAG_STEPS)
        .expect("drag the tab along the strip");
}

fn await_place(world: &BddWorld, tab: &OpenTab, place: usize) {
    tabs::eventually("tab position", || match place_of(world, tab) {
        found if found == place => Ok(()),
        found => Err(format!("expected {tab:?} at {place}, got {found}")),
    });
}

#[given("an inactive part tab is visible")]
fn inactive_part_is_visible(world: &mut BddWorld) {
    let part = tabs::opened_kind(world, "part");
    let node = tabs::tab_node(world, &part);
    assert!(!node.checked, "expected {part:?} behind the drawing");
}

#[when("the user drags the drawing tab left across several neighboring tabs")]
#[when("I drag the drawing tab left across several neighboring tabs")]
fn drag_drawing_left(world: &mut BddWorld) {
    let (drawing, first) = (tabs::opened_kind(world, "drawing"), tabs::opened(world, 0));
    drag_over(world, &drawing, &first);
}

#[then("the drawing tab appears at its new position among the document tabs")]
fn drawing_is_first(world: &mut BddWorld) {
    let drawing = tabs::opened_kind(world, "drawing");
    await_place(world, &drawing, 0);
}

#[when("the user drags the drawing tab back to its earlier position")]
#[when("I drag the drawing tab back to its earlier position")]
fn drag_drawing_back(world: &mut BddWorld) {
    let (drawing, last) = (
        tabs::opened_kind(world, "drawing"),
        tabs::opened_kind(world, "part"),
    );
    drag_over(world, &drawing, &last);
}

#[then("the drawing tab returns to its earlier position")]
fn drawing_is_last_again(world: &mut BddWorld) {
    let drawing = tabs::opened_kind(world, "drawing");
    await_place(world, &drawing, world.shell.open_documents.len() - 1);
}

#[when("the user drags the inactive part tab left across several neighboring tabs")]
#[when("I drag the inactive part tab left across several neighboring tabs")]
fn drag_part_left(world: &mut BddWorld) {
    let (part, first) = (tabs::opened_kind(world, "part"), tabs::opened(world, 0));
    drag_over(world, &part, &first);
}

#[then("the part tab appears at its new position among the document tabs")]
fn part_is_first(world: &mut BddWorld) {
    let part = tabs::opened_kind(world, "part");
    await_place(world, &part, 0);
    tabs::assert_active(world, &part);
}
