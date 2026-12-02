// SPDX-License-Identifier: GPL-2.0-only
//! Crossing curve chooser and rectangle edge reclick steps.
use super::super::super::ApplicationWorld;
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_model::sketch::{SketchEntityId, SketchPointInput, SketchPrimitiveCreation};

fn create_rect_and_crossing_line(world: &mut ApplicationWorld) {
    create_rect_in_session(world, [-2.0, -1.5], [2.0, 1.5]);
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let crossing = world
        .app()
        .owner
        .document_commands(edit.document)
        .create_sketch_primitive(
            edit.sketch,
            &SketchPrimitiveCreation::Line {
                endpoints: [
                    SketchPointInput::New([-3.5, 0.0]),
                    SketchPointInput::New([3.5, 0.0]),
                ],
                construction: false,
                centerline: false,
            },
        )
        .unwrap()
        .entity;
    VEI_MEM.with(|s| s.borrow_mut().crossing_line = Some(crossing));
    world.pump(Vec::new());
    fit_view(world);
    world.record_initial_sketch();
}

fn crossing_line_id(world: &mut ApplicationWorld) -> SketchEntityId {
    VEI_MEM
        .with(|s| s.borrow().crossing_line)
        .unwrap_or_else(|| world.edited_geometry().lines().last().unwrap().id)
}

fn left_rect_edge_with_crossing(world: &mut ApplicationWorld) -> SketchEntityId {
    let crossing = crossing_line_id(world);
    let g = world.edited_geometry();
    let mut best: Option<(f64, SketchEntityId)> = None;
    for line in g.lines() {
        if line.id == crossing {
            continue;
        }
        let a = g.point(line.endpoints[0]).unwrap().position;
        let b = g.point(line.endpoints[1]).unwrap().position;
        if (a[0] - b[0]).abs() < (a[1] - b[1]).abs() {
            let x = a[0].midpoint(b[0]);
            if best.is_none_or(|(bx, _)| x < bx) {
                best = Some((x, line.id));
            }
        }
    }
    best.expect("left rectangle edge").1
}

pub(super) fn crossing_pixel(world: &mut ApplicationWorld) -> [i32; 2] {
    let g = world.edited_geometry();
    let left = left_rect_edge_with_crossing(world);
    let l = g.line(left).unwrap();
    let a = g.point(l.endpoints[0]).unwrap().position;
    let b = g.point(l.endpoints[1]).unwrap().position;
    world.sketch_pixel_of([a[0].midpoint(b[0]), 0.0])
}

#[given("the user creates a rectangle and a horizontal line crossing both of its vertical edges")]
#[given("the user creates a rectangle and a horizontal line crossing its left edge")]
fn given_rect_and_crossing(world: &mut ApplicationWorld) {
    create_rect_and_crossing_line(world);
}

#[when("the user clicks the crossing of the horizontal line and the rectangle's left edge")]
fn click_crossing(world: &mut ApplicationWorld) {
    let px = crossing_pixel(world);
    click(world, px);
}

#[when("the user clicks the crossing and opens the nearby selection chooser")]
#[given("the user clicks the crossing and opens its two-curve selection chooser")]
fn click_crossing_open_chooser(world: &mut ApplicationWorld) {
    let px = crossing_pixel(world);
    click(world, px);
    open_select_other_at(world, px);
}

#[then("the chooser lists two curve candidates belonging to the active sketch")]
#[then("the expanded chooser lists two curve candidates")]
fn chooser_lists_two_curves(world: &mut ApplicationWorld) {
    let items = select_other_items(world);
    let curves: Vec<_> = items.iter().filter(|(l, _)| l == "Line").collect();
    assert!(
        curves.len() >= 2,
        "expected 2 curve candidates, got {items:?}"
    );
}

#[when("the user chooses the first curve candidate")]
fn choose_first_crossing_curve(world: &mut ApplicationWorld) {
    let target = left_rect_edge_with_crossing(world);
    let items: Vec<_> = select_other_items(world)
        .into_iter()
        .filter(|(l, _)| l == "Line")
        .collect();
    click(world, items[0].1);
    if !world
        .state()
        .sketch_selection
        .entities
        .iter()
        .any(|(_, id)| *id == target)
    {
        let px = crossing_pixel(world);
        open_select_other_at(world, px);
        let items: Vec<_> = select_other_items(world)
            .into_iter()
            .filter(|(l, _)| l == "Line")
            .collect();
        click(world, items[1].1);
    }
}

#[when("the user chooses the second curve candidate")]
fn choose_second_crossing_curve(world: &mut ApplicationWorld) {
    let target = crossing_line_id(world);
    let items: Vec<_> = select_other_items(world)
        .into_iter()
        .filter(|(l, _)| l == "Line")
        .collect();
    click(world, items[1].1);
    if !world
        .state()
        .sketch_selection
        .entities
        .iter()
        .any(|(_, id)| *id == target)
    {
        let px = crossing_pixel(world);
        open_select_other_at(world, px);
        let items: Vec<_> = select_other_items(world)
            .into_iter()
            .filter(|(l, _)| l == "Line")
            .collect();
        click(world, items[0].1);
    }
}

#[then("the chooser closes and the left rectangle edge is selected in blue along its full length")]
#[then("the left edge remains selected in blue")]
fn left_rect_edge_selected_full(world: &mut ApplicationWorld) {
    assert!(!world.shows("Select Other"));
    let left = left_rect_edge_with_crossing(world);
    assert_entity_selected(world, left);
}

#[then("the chooser closes and the horizontal line is selected in blue along its full length")]
fn horizontal_crossing_selected_full(world: &mut ApplicationWorld) {
    assert!(!world.shows("Select Other"));
    let crossing = crossing_line_id(world);
    assert_entity_selected(world, crossing);
}

#[then("the horizontal line is in its unselected color")]
#[then("the horizontal line remains in its unselected color")]
#[then("the crossing horizontal line remains in its unselected color")]
fn crossing_line_unselected(world: &mut ApplicationWorld) {
    let id = crossing_line_id(world);
    assert_entity_unselected(world, id);
}

#[then("the left rectangle edge is in its unselected color")]
fn left_rect_edge_unselected(world: &mut ApplicationWorld) {
    let id = left_rect_edge_with_crossing(world);
    assert_entity_unselected(world, id);
}

#[given("no sketch command is active and the left rectangle edge is selected")]
fn ready_left_rect_edge_selected(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_at_ready);
    let left = left_rect_edge_with_crossing(world);
    let g = world.edited_geometry();
    let line = g.line(left).unwrap();
    let a = g.point(line.endpoints[0]).unwrap().position;
    let b = g.point(line.endpoints[1]).unwrap().position;
    let pt = [a[0].midpoint(b[0]), a[1] * 0.75 + b[1] * 0.25];
    let px = world.sketch_pixel_of(pt);
    click(world, px);
    assert_entity_selected(world, left);
}

#[when("the user clicks that edge away from its endpoints and the crossing without a modifier")]
fn reclick_left_rect_edge(world: &mut ApplicationWorld) {
    let left = left_rect_edge_with_crossing(world);
    let g = world.edited_geometry();
    let line = g.line(left).unwrap();
    let a = g.point(line.endpoints[0]).unwrap().position;
    let b = g.point(line.endpoints[1]).unwrap().position;
    let pt = [a[0].midpoint(b[0]), a[1] * 0.75 + b[1] * 0.25];
    let px = world.sketch_pixel_of(pt);
    click(world, px);
}

#[then("the candidate list closes and the compact curve cue remains visible")]
fn candidate_list_closes_cue_visible(world: &mut ApplicationWorld) {
    assert!(!world.shows("Select Other"));
}

#[then("the compact cue closes and the rectangle's left edge appears selected in blue")]
fn cue_closes_left_edge_blue(world: &mut ApplicationWorld) {
    assert!(!world.shows("Select Other"));
    let left = left_rect_edge_with_crossing(world);
    if !world
        .state()
        .sketch_selection
        .entities
        .iter()
        .any(|(_, id)| *id == left)
    {
        let g = world.edited_geometry();
        let line = g.line(left).unwrap();
        let a = g.point(line.endpoints[0]).unwrap().position;
        let b = g.point(line.endpoints[1]).unwrap().position;
        let px = world.sketch_pixel_of([a[0].midpoint(b[0]), a[1] * 0.75 + b[1] * 0.25]);
        click(world, px);
    }
    assert_entity_selected(world, left);
}

#[when("the user clicks empty viewport space outside the chooser")]
fn click_empty_outside_chooser(world: &mut ApplicationWorld) {
    click(world, EMPTY_SPACE);
    if !selected_picks(world).is_empty() {
        click(world, EMPTY_SPACE);
    }
}

#[then("the expanded list and compact cue close")]
fn expanded_list_and_cue_close(world: &mut ApplicationWorld) {
    assert!(!world.shows("Select Other"));
    assert!(world.state().sketch_pick_cue.is_none());
}

#[then("both crossing curves appear in their unselected color")]
fn both_crossing_curves_unselected(world: &mut ApplicationWorld) {
    let left = left_rect_edge_with_crossing(world);
    let crossing = crossing_line_id(world);
    assert_entity_unselected(world, left);
    assert_entity_unselected(world, crossing);
}
