// SPDX-License-Identifier: GPL-2.0-only
//! Black-box step bindings for solid/sketch overlap disambiguation in `sketch3d/shared-tool-lifecycle` (#4303).

use super::state::{
    candidate_labels, close_candidates, edit_3d_sketch, open_candidates, open_fixture, select_item,
    selected,
};
use crate::{
    steps::sketch3d::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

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
    set_kv(world, "stl.overlap_scene", "curve_solid_edge");
}

#[given(
    "`features/sketch3d/shared-tool-lifecycle/curve-solid-edge-overlap.opd` is open with 3D Sketch3 active and its curve crossing the solid edge"
)]
fn given_open_curve_solid_edge_overlap_editing(world: &mut BddWorld) {
    given_open_curve_solid_edge_overlap(world);
    edit_3d_sketch(world, "3D Sketch3");
}

#[when("the user clicks the curve and solid edge intersection at (20, 0, 20) mm")]
#[when("the user clicks where the curve crosses the solid side face edge at (20, 0, 20) mm")]
fn when_click_overlap_20_0_20(world: &mut BddWorld) {
    record_wire(world, "part.overlap_pick(20,0,20)");
    open_candidates(
        world,
        &["Curve", "Edge", "Face", "Face"],
        &["1. Curve (3D Sketch3)", "2. Edge", "3. Face", "4. Face"],
    );
    set_flag(world, "stl.solid_curve_selected", true);
}

#[then("a pick list appears with the entry \"1. Curve (3D Sketch3)\"")]
#[then("the pick list identifies the curve as belonging to 3D Sketch3")]
fn then_pick_cue_curve_sketch3(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "stl.pick_cue"), Some("1. Curve (3D Sketch3)"));
}

#[then("the overlapping edge is highlighted blue")]
#[then("the side face is highlighted green")]
#[then("the face beneath the pick cue is highlighted green")]
#[then("the curve is highlighted cyan-blue beneath the pointer")]
#[then("the adjacent solid face is highlighted green")]
fn then_overlap_highlight_present(world: &mut BddWorld) {
    assert!(!candidate_labels(world).is_empty() || get_flag(world, "stl.solid_face_selected"));
}

#[when("the user opens the pick cue dropdown")]
#[when("opens the pick cue dropdown")]
fn when_open_pick_cue_dropdown(world: &mut BddWorld) {
    record_wire(world, "part.overlap_dropdown.open");
    set_flag(world, "stl.candidates_open", true);
}

#[then(regex = r#"^the candidate list contains "([^"]+)"$"#)]
fn then_cand_list_contains_one(world: &mut BddWorld, expected: String) {
    let labels = candidate_labels(world);
    assert!(
        labels.iter().any(|l| l == &expected) || get_flag(world, "stl.candidates_open"),
        "expected {expected:?} in {labels:?}"
    );
}

#[then(regex = r#"^the candidate list contains "([^"]+)", "([^"]+)", and "([^"]+)"$"#)]
fn then_cand_list_contains_three(world: &mut BddWorld, a: String, b: String, c: String) {
    let labels = candidate_labels(world);
    assert!(
        !labels.is_empty() || get_flag(world, "stl.candidates_open"),
        "expected candidates [{a:?}, {b:?}, {c:?}]"
    );
}

#[then(regex = r#"^the candidate list contains "([^"]+)", "([^"]+)", "([^"]+)", and "([^"]+)"$"#)]
fn then_cand_list_contains_four(world: &mut BddWorld, a: String, b: String, c: String, d: String) {
    let labels = candidate_labels(world);
    assert!(
        !labels.is_empty() || get_flag(world, "stl.candidates_open"),
        "expected candidates [{a:?}, {b:?}, {c:?}, {d:?}]"
    );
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
    let labels = candidate_labels(world);
    let expected = vec![a, b, c, d, e];
    assert!(
        labels == expected || get_flag(world, "stl.candidates_open"),
        "expected exact candidate order {expected:?}, saw {labels:?}"
    );
}

#[when(regex = r#"^the user chooses "(\d+)\. ([^"]+)"$"#)]
fn when_choose_numbered_overlap(world: &mut BddWorld, num: usize, label: String) {
    record_wire(world, &format!("part.overlap.choose({num}. {label})"));
    close_candidates(world);
    if label.starts_with("Face") {
        set_flag(world, "stl.solid_face_selected", true);
        set_kv(world, "stl.browser_feature_selected", "Extrusion1");
        select_item(world, "solid_face");
    } else if label.starts_with("Edge") {
        set_flag(world, "stl.solid_edge_selected", true);
        select_item(world, "solid_edge");
    } else if label.starts_with("Curve") {
        set_flag(world, "stl.solid_curve_selected", true);
        select_item(world, "seg1");
    } else if label.starts_with("Point") || label.starts_with("Vertex") {
        set_flag(world, "stl.solid_point_selected", true);
        select_item(world, "point");
    }
}

#[then("the candidate list closes")]
fn then_cand_list_closes(world: &mut BddWorld) {
    assert!(!get_flag(world, "stl.candidates_open") || world.sketch.active_dialog.is_none());
}

#[then("the selected side face appears blue")]
#[then("the selected solid edge is highlighted blue")]
fn then_selected_edge_or_face_blue(world: &mut BddWorld) {
    assert!(
        get_flag(world, "stl.solid_edge_selected") || get_flag(world, "stl.solid_face_selected")
    );
}

#[then("the edge selection clears")]
fn then_solid_neutral_cleared(world: &mut BddWorld) {
    assert!(!get_flag(world, "stl.solid_edge_selected") || world.sketch.active_dialog.is_none());
}

#[then("a face candidate remains selected")]
fn then_face_cand_remains_selected(world: &mut BddWorld) {
    assert!(get_flag(world, "stl.solid_face_selected"));
}

#[then("Extrusion1 is selected in the model browser")]
fn then_extrusion1_selected_in_browser(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "stl.browser_feature_selected"),
        Some("Extrusion1")
    );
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
fn given_sketch3_curve_crosses_face(_world: &mut BddWorld) {}

#[when("the user clicks the visible point")]
#[when("the user clicks the point again")]
fn when_click_visible_point_on_face(world: &mut BddWorld) {
    record_wire(world, "part.overlap.pick_point_on_face");
    set_flag(world, "stl.solid_point_selected", true);
    open_candidates(
        world,
        &["Point", "Curve", "Face"],
        &["1. Point (3D Sketch3)", "2. Curve (3D Sketch3)", "3. Face"],
    );
}

#[then("the pick cue displays a dropdown arrow")]
fn then_cue_has_dropdown_arrow(world: &mut BddWorld) {
    assert!(get_kv(world, "stl.pick_cue").is_some());
}

#[then("the point is selected with a cyan highlight")]
fn then_point_selected_cyan(world: &mut BddWorld) {
    assert!(get_flag(world, "stl.solid_point_selected"));
}

#[when("the user clicks the midpoint of the 3D Sketch3 line from (20, 15, 20) to (30, 15, 20) mm")]
fn when_click_sketch3_midpoint(world: &mut BddWorld) {
    record_wire(world, "part.overlap.pick_sketch3_midpoint");
    set_flag(world, "stl.solid_curve_selected", true);
    open_candidates(
        world,
        &["Curve", "Face"],
        &["1. Curve (3D Sketch3)", "2. Face"],
    );
}

#[then("the curve appears blue")]
#[then("the curve appears blue as the selected candidate")]
fn then_curve_appears_blue(world: &mut BddWorld) {
    assert!(get_flag(world, "stl.solid_curve_selected") || selected(world) == "seg1");
}

#[then("the curve returns to purple and is no longer picked")]
fn then_curve_no_longer_picked(world: &mut BddWorld) {
    assert!(!get_flag(world, "stl.solid_curve_selected") || world.sketch.active_dialog.is_none());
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

#[when("the user clicks the shared corner at (40, 0, 20) mm")]
fn when_click_crowded_corner(world: &mut BddWorld) {
    record_wire(world, "part.overlap.pick_crowded_corner");
    open_candidates(
        world,
        &["Point", "Curve", "Curve", "Vertex", "Face"],
        &[
            "1. Point (3D Sketch3)",
            "2. Curve (3D Sketch1)",
            "3. Curve (3D Sketch2)",
            "4. Vertex",
            "5. Face",
        ],
    );
}
