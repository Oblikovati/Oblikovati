// SPDX-License-Identifier: GPL-2.0-only
//! Project Cut Edges in the live window: the row below the arrow of Project Geometry (#4430).

use super::{new_sketch_tool, ops, source_sketch};
use crate::{
    a11y::A11yNode,
    steps::{
        expect,
        shell::browser_tree::tree,
        sketch::{model_checks, patterns_viewport_group::ops::set_field, trace},
    },
    wait::wait_for,
    world::BddWorld,
};
use std::time::Duration;

const PRIMARY: &str = "Project Geometry";
const COMMAND: &str = "Project Cut Edges";
const EXTRUSION: &str = "Extrusion1";
/// The arrow touches its button; the scale of the window can add this distance, in pixels.
const ARROW_GAP: i16 = 6;
const REST_TIME: Duration = Duration::from_secs(3);

/// Open the choices below the arrow of the button Project Geometry.
///
/// # Example
/// `cut_edges_tool::open_flyout(world)`
pub(super) fn open_flyout(world: &mut BddWorld) {
    trace::note_start(world);
    ops::click_ui(world, "Sketch");
    expect::text_shown(world, &[PRIMARY]);
    let nodes = world.query_widgets().expect("query widgets");
    let arrow =
        arrow_of(&nodes).unwrap_or_else(|| panic!("{PRIMARY}: expected an arrow beside it"));
    world.click_at(arrow).expect("click the arrow");
    expect::text_shown(world, &[COMMAND]);
}

fn arrow_of(nodes: &[A11yNode]) -> Option<[i16; 2]> {
    let button = nodes.iter().find(|node| node.name == PRIMARY)?.bounds?;
    let [right, top] = [button[0] + button[2], button[1]];
    let is_beside =
        |[x, y, ..]: [i16; 4]| (x - right).abs() <= ARROW_GAP && (y - top).abs() <= ARROW_GAP;
    let arrow = nodes
        .iter()
        .find(|node| node.name.starts_with('▼') && node.bounds.is_some_and(is_beside));
    arrow?.center()
}

/// Start the command. It works at once and has no panel.
///
/// # Example
/// `cut_edges_tool::invoke(world)`
pub(super) fn invoke(world: &mut BddWorld) {
    open_flyout(world);
    ops::click_ui(world, COMMAND);
}

/// Expand a row of the notice. The notice changes its size in the first frames, thus the click waits
/// until the row stays at its place.
///
/// # Example
/// `cut_edges_tool::expand(world, "Problems while building Sketch4")`
pub(super) fn expand(world: &mut BddWorld, row: &str) {
    let place = |world: &BddWorld| world.find_widget(row).ok().and_then(|node| node.bounds);
    let mut last = None;
    let rests = wait_for(REST_TIME, || {
        let now = place(world);
        let is_same = now.is_some() && now == last;
        last = now;
        is_same.then_some(())
    });
    assert!(
        rests.is_some(),
        "{row}: expected it at one place, got {last:?}"
    );
    ops::click_ui(world, row);
}

/// Hide the solid with the menu of its browser row.
///
/// # Example
/// `cut_edges_tool::hide_solid(world)`
pub(super) fn hide_solid(world: &mut BddWorld) {
    tree::set_open(world, ["Solid Bodies", "Solid1"], true);
    tree::choose_in_menu(world, "Solid1", "Visibility");
    model_checks::bodies_are_shown(world, false);
}

/// Open the panel of the extrusion that made the solid.
///
/// # Example
/// `cut_edges_tool::open_extrusion(world)`
pub(super) fn open_extrusion(world: &mut BddWorld) {
    tree::choose_in_menu(world, EXTRUSION, "Edit Feature");
    expect::text_shown(world, &["Distance"]);
}

/// Type the depth in the open panel of the extrusion, and accept it.
///
/// # Example
/// `cut_edges_tool::set_depth(world, "20 mm")`
pub(super) fn set_depth(world: &mut BddWorld, depth: &str) {
    set_field(world, "Distance", depth);
    ops::click_ui(world, "OK");
    expect::text_absent(world, &["Distance"]);
}

/// Make the document of the reopening: a contour of the changed solid, which is hidden.
///
/// # Example
/// `cut_edges_tool::save_changed_contour(world)`
pub(super) fn save_changed_contour(world: &mut BddWorld) {
    new_sketch_tool::finish(world);
    open_extrusion(world);
    set_depth(world, "20 mm");
    source_sketch::open(world, "Sketch3");
    invoke(world);
    expect::sketch_has(world, "line", 4);
    hide_solid(world);
    ops::finish_and_save(world);
}
