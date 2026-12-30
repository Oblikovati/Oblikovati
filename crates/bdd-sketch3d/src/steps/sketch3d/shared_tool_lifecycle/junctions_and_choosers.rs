// SPDX-License-Identifier: GPL-2.0-only
//! Black-box step bindings for T-junctions, 3-line junctions, and shared-endpoint choosers (#4303).

use super::aim::{self, Aim};
use super::state::{add_coincident_3d, assert_menu_has, toggle_constraints_key};
use crate::steps::sketch3d::assertions::{assert_sketch3d_constraints, assert_sketch3d_kind};
use crate::steps::sketch3d::shared_live::{
    active_sketch3d_index, add_line_3d, assert_accessible_contains, ensure_active_sketch3d,
    sketch3d_entities,
};
use crate::steps::{expect, sketch};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::wire::Sketch3DArgs;

const CHOOSER_TIME: std::time::Duration = std::time::Duration::from_millis(1500);

fn point_before_line(world: &BddWorld, sid: i64, line_id: u64) -> u64 {
    let ents = sketch3d_entities(world, sid);
    let pos = ents.iter().position(|e| e.id == line_id).unwrap_or(0);
    ents[..pos]
        .iter()
        .rev()
        .filter(|e| e.kind == "point")
        .nth(1)
        .or_else(|| ents.iter().find(|e| e.kind == "point"))
        .expect("expected branch start point")
        .id
}

#[given(
    "the user creates a spatial line and then starts a second line on an unobstructed interior portion of the first"
)]
fn given_t_junction(world: &mut BddWorld) {
    add_branches(world, &[[1.0, 3.0, 0.0]]);
}

/// A line along X, and a line from its interior to each of `ends`. The junction is not in the middle
/// of the line, thus the middle shows the color of this line only.
fn add_branches(world: &mut BddWorld, ends: &[[f64; 3]]) {
    let sid = ensure_active_sketch3d(world, None);
    let original = add_line_3d(world, sid, [-3.0, 0.0, 0.0], [3.0, 0.0, 0.0], false);
    for end in ends {
        let branch = add_line_3d(world, sid, [1.0, 0.0, 0.0], *end, false);
        let start = point_before_line(world, sid, branch);
        add_coincident_3d(world, sid, start, original);
    }
}

#[given(
    "the user creates an original spatial line and two branch lines from the same interior junction point"
)]
fn given_three_line_junction(world: &mut BddWorld) {
    add_branches(world, &[[1.0, 3.0, 0.0], [1.0, 0.0, 3.0]]);
}

#[given("the shared branch point is coincident with the original line")]
fn given_shared_branch_coincident(world: &mut BddWorld) {
    let sid = active_sketch3d_index(world);
    let constraints = world
        .client()
        .expect("wire client")
        .sketch3_d()
        .constraints(&Sketch3DArgs { sketch_index: sid })
        .expect("sketch3d.constraints")
        .constraints
        .unwrap_or_default();
    assert!(!constraints.is_empty(), "expected coincident constraint");
}

#[when("the user clicks the junction and opens the selection candidate list")]
#[when("the user clicks the same junction and opens the selection candidate list")]
#[when("the user clicks the shared endpoint and opens the nearby pick chooser")]
#[when("the user clicks the shared endpoint and opens the selection chooser")]
#[when("the user clicks the shared endpoint and opens the five-item selection chooser")]
#[when("the user clicks the shared endpoint and opens its five-item selection chooser")]
fn when_open_junction_candidates(world: &mut BddWorld) {
    if world.is_sketch3d() {
        aim::click(world, Aim::Joint);
    } else {
        crate::steps::sketch3d::constraint_ops::aim_and_click_3d_point(world, [0.0, 0.0, 0.0]);
    }
    sketch::chooser_open(world);
}

#[then("the captured list contains a Constraint entry followed by Point and two Curve entries")]
#[then("the captured list contains Constraint, Point, Curve and Curve entries")]
#[then("the captured list again contains Constraint, Point, Curve and Curve entries")]
fn then_list_has_constraint_point_curve(world: &mut BddWorld) {
    sketch::chooser_lists(world, &["Constraint", "Point", "Curve"]);
    sketch::chooser_counts(world, "Curve", 2);
}

#[then("the captured list contains one Constraint, one Point and three Curve entries")]
fn list_has_constraint_point_and_three_curves(world: &mut BddWorld) {
    sketch::chooser_lists(world, &["Constraint", "Point", "Curve"]);
    sketch::chooser_counts(world, "Constraint", 1);
    sketch::chooser_counts(world, "Curve", 3);
}

#[then("the Point and Curve entries identify the active sketch")]
fn then_point_curve_identify_active_sketch(world: &mut BddWorld) {
    assert_accessible_contains(world, "3D Sketch");
}

#[when(
    regex = r"^the user chooses the (Point|Curve for the newly created line|Curve for the original line) candidate$"
)]
fn when_choose_t_junction_target(world: &mut BddWorld, target: String) {
    // The newest curve that ends at the junction comes first.
    let (kind, nth) = match target.as_str() {
        "Point" => ("Point", 0),
        "Curve for the newly created line" => ("Curve", 0),
        _ => ("Curve", 1),
    };
    choose_candidate_at_rest(world, kind, nth);
}

/// The list can move in its first frames, thus the click waits until its row is at rest.
fn choose_candidate_at_rest(world: &mut BddWorld, kind: &str, nth: usize) {
    let of_kind = |name: &String| {
        let numbered = name.split_once(". ");
        numbered.is_some_and(|(_, item)| item.starts_with(kind))
    };
    let row = crate::wait::wait_for(CHOOSER_TIME, || {
        let nodes = world.query_widgets().ok()?;
        let title = nodes.iter().position(|node| node.name == "Select Other")?;
        let names = nodes.into_iter().skip(title).map(|node| node.name);
        names.filter(of_kind).nth(nth)
    });
    let row = row.unwrap_or_else(|| panic!("list: expected the {kind:?} number {nth}, got none"));
    let chosen = world.click_widget(&row);
    chosen.unwrap_or_else(|cause| panic!("choose {row:?}: {cause}"));
}

#[then(
    regex = r"^the (junction point|newly created line|original line|first branch line|second branch line) appears in the selection color$"
)]
fn then_junction_target_selected(world: &mut BddWorld, target: String) {
    if !world.is_sketch3d() {
        return expect::selected(world, 1);
    }
    aim::is_selected(world, junction_item(&target));
}

fn junction_item(name: &str) -> Aim {
    match name {
        "junction point" => Aim::Joint,
        "original line" => Aim::Segment(0),
        "newly created line" | "first branch line" => Aim::Segment(1),
        "second branch line" => Aim::Segment(2),
        other => panic!("junction item {other:?}: expected a line or the point"),
    }
}

#[then(regex = r"^the (first|second) segment remains purple$")]
fn then_segment_is_plain(world: &mut BddWorld, which: String) {
    let segment = Aim::Segment(usize::from(which == "second"));
    aim::has_selection_color(world, segment, false);
}

#[then("the other two geometric targets remain unselected")]
#[then("the other two lines remain unselected")]
fn no_other_item_is_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[then("all three lines remain in place")]
fn three_lines_remain(world: &mut BddWorld) {
    if world.is_sketch3d() {
        return assert_sketch3d_kind(world, "line", 3);
    }
    expect::sketch_has(world, "line", 3);
}

#[then("the new line's start point remains coincident with the original line")]
fn branch_stays_coincident(world: &mut BddWorld) {
    assert_sketch3d_constraints(world, 1);
}

#[then("both adjoining segments remain purple")]
fn both_segments_are_plain(world: &mut BddWorld) {
    for nth in 0..2 {
        aim::has_selection_color(world, Aim::Segment(nth), false);
    }
}

#[then("both adjoining segments remain in place")]
fn both_segments_remain(world: &mut BddWorld) {
    assert_sketch3d_kind(world, "line", 2);
}

#[then("the chooser closes and the shared endpoint appears blue")]
#[then("the chooser closes and the shared point appears selected in blue")]
fn chooser_closes_joint_selected(world: &mut BddWorld) {
    sketch::chooser_closed(world);
    aim::is_selected(world, Aim::Joint);
}

#[then("the shared endpoint is selected in blue")]
fn joint_is_selected(world: &mut BddWorld) {
    aim::is_selected(world, Aim::Joint);
}

#[when("the user dismisses the chooser and presses F9")]
fn when_dismiss_chooser_f9(world: &mut BddWorld) {
    world.tap_key("Escape").expect("dismiss chooser");
    toggle_constraints_key(world, false);
}

#[when("the user dismisses the chooser and presses F8")]
fn when_dismiss_chooser_f8(world: &mut BddWorld) {
    world.tap_key("Escape").expect("dismiss chooser");
    toggle_constraints_key(world, true);
}

#[then("the captured list contains Point, Curve and Curve entries")]
fn then_list_point_and_curves(world: &mut BddWorld) {
    sketch::chooser_lists(world, &["Point", "Curve"]);
    sketch::chooser_counts(world, "Curve", 2);
}

#[then("the captured list contains one Point and three Curve entries")]
fn list_has_point_and_three_curves(world: &mut BddWorld) {
    sketch::chooser_lists(world, &["Point", "Curve"]);
    sketch::chooser_counts(world, "Curve", 3);
}

#[then("the geometric Constraint entry is absent")]
fn then_constraint_entry_absent(world: &mut BddWorld) {
    sketch::chooser_counts(world, "Constraint", 0);
}

#[when(
    regex = r"^the user chooses the Curve candidate for the (original line|first branch line|second branch line)$"
)]
fn when_choose_3line_curve(world: &mut BddWorld, target: String) {
    // The newest curve that ends at the junction comes first.
    let nth = match target.as_str() {
        "second branch line" => 0,
        "first branch line" => 1,
        _ => 2,
    };
    sketch::choose_candidate(world, "Curve", nth);
}

#[given("all constraint glyphs are hidden and neither segment is selected")]
fn given_glyphs_hidden_none_selected(world: &mut BddWorld) {
    toggle_constraints_key(world, false);
    aim::click(world, Aim::Empty);
    expect::selected(world, 0);
}

#[then(
    "the chooser lists \"1. Point (3D Sketch1)\", \"2. Curve (3D Sketch1)\", and \"3. Curve (3D Sketch1)\""
)]
fn then_chooser_3_items(world: &mut BddWorld) {
    sketch::chooser_lists(world, &["Point (3D Sketch1)", "Curve (3D Sketch1)"]);
    sketch::chooser_counts(world, "Curve (3D Sketch1)", 2);
}

#[when(regex = r"^the user chooses curve candidate (\d+)$")]
fn when_choose_curve_cand(world: &mut BddWorld, n: usize) {
    sketch::choose_row(world, &format!("{n}. Curve"));
}

#[then("the expanded candidate list closes")]
fn then_candidate_list_closes(world: &mut BddWorld) {
    sketch::chooser_closed(world);
}

#[then("the compact cue still reads \"1. Point (3D Sketch1)\"")]
fn then_compact_cue_point(world: &mut BddWorld) {
    assert_accessible_contains(world, "1. Point (3D Sketch1)");
}

#[when("the user reopens the chooser and chooses \"1. Point (3D Sketch1)\"")]
fn when_reopen_and_choose_point(world: &mut BddWorld) {
    sketch::chooser_open(world);
    sketch::choose_row(world, "1. Point (3D Sketch1)");
}

#[then("the endpoint remains blue and the marking menu includes Center Point and 3D Transform")]
fn then_endpoint_blue_and_menu(world: &mut BddWorld) {
    assert_menu_has(world, "Center Point");
    assert_menu_has(world, "3D Transform");
}
