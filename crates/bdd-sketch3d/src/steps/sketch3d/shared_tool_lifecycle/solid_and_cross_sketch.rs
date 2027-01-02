// SPDX-License-Identifier: GPL-2.0-only
//! Black-box step bindings for solid/sketch overlap disambiguation in `sketch3d/shared-tool-lifecycle` (#4303).

use super::{
    list_row, shown_line,
    solid_aim::{self, CORNER, FRONT, OBLIQUE, Side},
    state::{edit_3d_sketch, open_fixture},
};
use crate::steps::{
    camera_view::Space,
    expect, sketch,
    sketch3d::{
        equation_curve::body,
        shared_live::{assert_accessible_contains, list_sketches3d},
    },
};
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// Where the line of 3D Sketch3 goes over the upper edge of the front, in centimeters.
const CROSSING: Space = [2.0, 0.0, 2.0];
const CROSSING_LINE: [Space; 2] = [[2.0, 1.0, 2.0], [2.0, -1.0, 2.0]];
const UPPER_EDGE: [Space; 2] = [[0.0, 0.0, 2.0], [4.0, 0.0, 2.0]];
/// The line of 3D Sketch3 on the top of the box.
const FACE_LINE: [Space; 2] = [[2.0, 1.5, 2.0], [3.0, 1.5, 2.0]];

#[given(
    "`features/sketch3d/shared-tool-lifecycle/curve-solid-edge-overlap.opd` is open with its 3D Sketch3 curve crossing the solid edge"
)]
#[given(
    "`features/sketch3d/shared-tool-lifecycle/curve-solid-edge-overlap.opd` is open with its curve crossing a solid face edge"
)]
fn given_open_curve_solid_edge_overlap(world: &mut BddWorld) {
    open_fixture(
        world,
        "features/sketch3d/shared-tool-lifecycle/curve-solid-edge-overlap.opd",
    );
}

#[given(
    "`features/sketch3d/shared-tool-lifecycle/curve-solid-edge-overlap.opd` is open with 3D Sketch3 active and its curve crossing the solid edge"
)]
fn given_open_curve_solid_edge_overlap_editing(world: &mut BddWorld) {
    given_open_curve_solid_edge_overlap(world);
    edit_3d_sketch(world, "3D Sketch3");
}

#[when("the user clicks the curve and solid edge intersection at (20, 0, 20) mm")]
fn click_curve_over_edge(world: &mut BddWorld) {
    shown_line::note(world, CROSSING_LINE);
    solid_aim::click(world, CROSSING, OBLIQUE);
}

/// In this view, the edge is the border of only one visible side.
#[when("the user clicks where the curve crosses the solid side face edge at (20, 0, 20) mm")]
fn click_curve_over_side(world: &mut BddWorld) {
    shown_line::note(world, CROSSING_LINE);
    solid_aim::click(world, CROSSING, FRONT);
}

#[when("the user clicks the visible point")]
fn click_point_on_face(world: &mut BddWorld) {
    solid_aim::click(world, FACE_LINE[0], OBLIQUE);
}

#[when("the user clicks the point again")]
fn click_point_again(world: &mut BddWorld) {
    solid_aim::click_shown(world, FACE_LINE[0]);
}

#[when("the user clicks the midpoint of the 3D Sketch3 line from (20, 15, 20) to (30, 15, 20) mm")]
fn click_line_on_face(world: &mut BddWorld) {
    shown_line::note(world, FACE_LINE);
    solid_aim::click(world, [2.5, 1.5, 2.0], OBLIQUE);
}

#[when("the user clicks the shared corner at (40, 0, 20) mm")]
fn click_crowded_corner(world: &mut BddWorld) {
    solid_aim::click(world, CORNER, OBLIQUE);
}

#[then("a pick list appears with the entry \"1. Curve (3D Sketch3)\"")]
#[then("the pick list identifies the curve as belonging to 3D Sketch3")]
fn then_pick_cue_curve_sketch3(world: &mut BddWorld) {
    assert_accessible_contains(world, "1. Curve (3D Sketch3)");
}

#[then("the overlapping edge is highlighted blue")]
fn overlapping_edge_is_blue(world: &mut BddWorld) {
    body::line_has_selection_color(world, UPPER_EDGE, true);
}

#[then("the side face is highlighted green")]
fn side_face_is_green(world: &mut BddWorld) {
    solid_aim::side_is_green(world, Side::Front);
}

#[then("the face beneath the pick cue is highlighted green")]
fn face_below_cue_is_green(world: &mut BddWorld) {
    solid_aim::side_is_green(world, Side::Top);
}

#[then("the adjacent solid face is highlighted green")]
fn adjacent_face_is_green(world: &mut BddWorld) {
    solid_aim::a_side_is_green(world);
}

#[then("the selected side face appears blue")]
fn side_face_is_blue(world: &mut BddWorld) {
    solid_aim::side_has_selection_color(world, Side::Front, true);
}

#[then("the selected solid edge is highlighted blue")]
fn corner_edge_is_blue(world: &mut BddWorld) {
    solid_aim::corner_edge_is_selected(world);
}

#[then("the edge selection clears")]
fn edge_selection_clears(world: &mut BddWorld) {
    expect::selected(world, 0);
    expect::text_absent(world, &["2. Edge"]);
}

#[then("a face candidate remains selected")]
fn second_face_is_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
    expect::label_shown(world, "2. Face");
}

#[then("the point is selected with a cyan highlight")]
fn point_is_blue(world: &mut BddWorld) {
    expect::selected(world, 1);
    solid_aim::place_is_blue(world, FACE_LINE[0]);
    solid_aim::side_has_selection_color(world, Side::Top, false);
}

#[then("the curve is highlighted cyan-blue beneath the pointer")]
#[then("the curve appears blue")]
#[then("the curve appears blue as the selected candidate")]
fn shown_curve_is_blue(world: &mut BddWorld) {
    shown_line::is_blue(world);
}

#[then("the curve returns to purple and is no longer picked")]
fn shown_curve_is_plain(world: &mut BddWorld) {
    shown_line::is_plain(world);
}

#[when("the user opens the pick cue dropdown")]
#[when("opens the pick cue dropdown")]
fn when_open_pick_cue_dropdown(world: &mut BddWorld) {
    // Select Other opened the list already.
    if solid_aim::list_is_open(world) {
        return;
    }
    sketch::chooser_open(world);
}

#[then(regex = r#"^the candidate list contains "([^"]+)"$"#)]
fn then_cand_list_contains_one(world: &mut BddWorld, expected: String) {
    solid_aim::list_has(world, &[expected]);
}

#[then(regex = r#"^the candidate list contains "([^"]+)", "([^"]+)", and "([^"]+)"$"#)]
fn then_cand_list_contains_three(world: &mut BddWorld, a: String, b: String, c: String) {
    solid_aim::list_has(world, &[a, b, c]);
}

#[then(regex = r#"^the candidate list contains "([^"]+)", "([^"]+)", "([^"]+)", and "([^"]+)"$"#)]
fn then_cand_list_contains_four(world: &mut BddWorld, a: String, b: String, c: String, d: String) {
    solid_aim::list_has(world, &[a, b, c, d]);
}

#[then(
    regex = r#"^the candidate list contains, in order, "([^"]+)", "([^"]+)", "([^"]+)", "([^"]+)", and "([^"]+)"$"#
)]
fn then_cand_list_contains_five_in_order(
    world: &mut BddWorld,
    a: String,
    b: String,
    c: String,
    d: String,
    e: String,
) {
    solid_aim::list_has(world, &[a, b, c, d, e]);
}

#[when(regex = r#"^the user chooses "(\d+)\. ([^"]+)"$"#)]
fn when_choose_numbered_overlap(world: &mut BddWorld, num: usize, label: String) {
    list_row::choose_row(world, &format!("{num}. {label}"));
}

#[then("the candidate list closes")]
fn then_cand_list_closes(world: &mut BddWorld) {
    sketch::chooser_closed(world);
}

#[then("Extrusion1 is selected in the model browser")]
fn then_extrusion1_selected_in_browser(world: &mut BddWorld) {
    expect::browser_rows(world, &["Extrusion1"], true);
    expect::selected(world, 1);
}

#[given(
    "`features/sketch3d/shared-tool-lifecycle/point-curve-on-solid-face.opd` is open with 3D Sketch3 visible and one endpoint on the solid face"
)]
#[given(
    "`features/sketch3d/shared-tool-lifecycle/point-curve-on-solid-face.opd` is open with a 3D Sketch3 endpoint on the solid face"
)]
#[given(
    "`features/sketch3d/shared-tool-lifecycle/point-curve-on-solid-face.opd` is open with its 3D Sketch3 curve visible on the solid top face"
)]
fn given_open_point_curve_on_face(world: &mut BddWorld) {
    open_fixture(
        world,
        "features/sketch3d/shared-tool-lifecycle/point-curve-on-solid-face.opd",
    );
}

#[given(
    "`features/sketch3d/shared-tool-lifecycle/point-curve-on-solid-face.opd` is open with 3D Sketch1 active"
)]
fn given_open_point_curve_on_face_edit1(world: &mut BddWorld) {
    given_open_point_curve_on_face(world);
    edit_3d_sketch(world, "3D Sketch1");
}

#[given("a visible curve from 3D Sketch3 crosses the solid face")]
fn given_sketch3_curve_crosses_face(world: &mut BddWorld) {
    let sketches = list_sketches3d(world);
    let shown = sketches
        .iter()
        .any(|it| it.name == "3D Sketch3" && it.visible);
    assert!(shown, "expected a visible 3D Sketch3 in {sketches:?}");
}

#[then("the pick cue displays a dropdown arrow")]
fn then_cue_has_dropdown_arrow(world: &mut BddWorld) {
    expect::label_shown(world, "Show candidates");
}

#[given(
    "`features/sketch3d/shared-tool-lifecycle/crowded-corner-pick.opd` is open with the solid corner overlapped by a point from 3D Sketch3 and curves from 3D Sketch1 and 3D Sketch2"
)]
fn given_open_crowded_corner(world: &mut BddWorld) {
    open_fixture(
        world,
        "features/sketch3d/shared-tool-lifecycle/crowded-corner-pick.opd",
    );
}
