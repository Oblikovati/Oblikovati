// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/drawing/detail-view/detail-view.feature` (#4434).

mod edit_steps;
mod label_steps;
mod steps;

use crate::{
    a11y::A11yNode,
    steps::{
        drawing::{
            helpers::{
                ensure_drawing_document, list_views, refresh_drawing_state, set_model_reference,
                sheet_mm_to_screen,
            },
            panel_fields::choose_option,
            view_ui::{parent_view, start_view_command, view_on_screen},
            view_wire::add_base_view,
        },
        expect,
    },
    wait::wait_for,
    world::BddWorld,
};
use oblikovati_api::wire::{AddBaseViewArgs, DrawingViewInfo};
use std::time::Duration;

const PANEL: &str = "Detail View";
const PARENT: &str = "Select a view";
const CENTER: &str = "fence center";
const LOCATION: &str = "view location";
/// Half the size of a fence, and the first places of the details from the middle of the parent.
const FENCE_MM: f64 = 12.0;
const RIGHT_MM: [f64; 2] = [110.0, 0.0];
const BELOW_RIGHT_MM: [f64; 2] = [110.0, -70.0];
/// A detail has this multiple of the scale of its parent until the user changes it.
const ENLARGEMENT: f64 = 2.0;
/// A place of the sheet without views.
const EMPTY_MM: [f64; 2] = [40.0, 80.0];
const SHOW_TIME: Duration = Duration::from_secs(4);

/// The first view of the sheet, in the middle of the paper.
fn place_top_base(world: &mut BddWorld, model: &str) {
    ensure_drawing_document(world);
    set_model_reference(world, model);
    let args = AddBaseViewArgs {
        name: "VIEW:1".into(),
        orientation: "top".into(),
        scale: 1.0,
        center_xmm: 210.0,
        center_ymm: 148.5,
        ..Default::default()
    };
    add_base_view(world, &args);
}

/// A place on the screen, in millimetres from the middle of the parent.
fn beside_parent(world: &BddWorld, [right, up]: [f64; 2]) -> [i16; 2] {
    let base = parent_view(world);
    sheet_mm_to_screen(world, [base.center_xmm + right, base.center_ymm + up])
}

fn click_at_mm(world: &mut BddWorld, from_parent: [f64; 2]) {
    let at = beside_parent(world, from_parent);
    let clicked = world.click_at(at);
    clicked.unwrap_or_else(|cause| panic!("click the sheet at {at:?}: {cause}"));
}

/// Start Detail and click its parent, thus the form waits for the fence.
fn open_form(world: &mut BddWorld) {
    // A selected view is the parent of a new view, thus select no view first.
    click_at_mm(world, EMPTY_MM);
    start_view_command(world, "Detail");
    expect::status(world, &[PARENT]);
    // Click off-center so an immediate fence-center click at [0, 0] is never a double-click.
    click_at_mm(world, [4.0, 0.0]);
    expect::panel_open(world, &[PANEL], true);
    expect::status(world, &[CENTER]);
}

fn click_fence(world: &mut BddWorld, up_mm: f64) {
    click_at_mm(world, [0.0, 0.0]);
    expect::status(world, &["end point of the fence"]);
    click_at_mm(world, [FENCE_MM, up_mm]);
    expect::status(world, &[LOCATION]);
}

/// Make a detail with the mouse, as a user does it.
fn place_detail(world: &mut BddWorld, shape: &str, from_parent: [f64; 2]) {
    let before = details(world).len();
    open_form(world);
    let mut rim_up = 0.0;
    if shape != "Circular" {
        choose_option(world, "Fence Shape", shape);
        rim_up = FENCE_MM;
    }
    click_fence(world, rim_up);
    click_at_mm(world, from_parent);
    expect::panel_open(world, &[PANEL], false);
    refresh_drawing_state(world);
    assert_eq!(details(world).len(), before + 1, "the details of the sheet");
}

fn details(world: &BddWorld) -> Vec<DrawingViewInfo> {
    let views = list_views(world).into_iter();
    views.filter(|view| view.type_ == "detail").collect()
}

fn last_detail(world: &BddWorld) -> DrawingViewInfo {
    let last = details(world).pop();
    last.expect("a detail view on the sheet")
}

/// The letters at the fences of the sheet. A browser row can have the same name.
fn fence_letters(world: &BddWorld, letter: &str) -> Vec<A11yNode> {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let is_letter = |node: &A11yNode| node.name == letter && node.role != "tree item";
    nodes.into_iter().filter(is_letter).collect()
}

/// The parent shows this number of fences with a letter, each above and right of its fence.
fn assert_fence_letters(world: &BddWorld, letter: &str, count: usize) {
    let mut found = Vec::new();
    let shown = wait_for(SHOW_TIME, || {
        found = fence_letters(world, letter);
        (found.len() == count).then_some(())
    });
    assert!(
        shown.is_some(),
        "fence letter {letter:?}: expected {count} on the sheet, got {found:?}"
    );
    let middle = beside_parent(world, [0.0, 0.0]);
    for at in found.iter().filter_map(A11yNode::center) {
        assert!(
            at[0] > middle[0] && at[1] < middle[1],
            "letter {letter:?}: expected above and right of {middle:?}, got {at:?}"
        );
    }
}

/// The detail has a place on the screen, and its curves are larger than nothing.
fn assert_drawn(world: &BddWorld, view: &DrawingViewInfo) {
    let [_, _, width, height] = view_on_screen(world, &view.name);
    assert!(
        width > 0 && height > 0,
        "detail {:?}: expected curves on the sheet, got {width}x{height} px",
        view.name
    );
}
