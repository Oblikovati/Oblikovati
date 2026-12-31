// SPDX-License-Identifier: GPL-2.0-only
//! Surfaces that are built from curves, edges or other surfaces, whose shape must agree with
//! these inputs (#4405).

use super::super::{
    assertions::live_bodies,
    domain_checks::{create_aligned_patch_pair, create_keypoint_line},
    edit_panel,
    eval_ext1::misc::convert_cloud,
    geometry_probe::{
        Point3, SAME_POINT_CM, edge_key, edge_samples, edit_arguments, face_key, feature_body,
        feature_id, gaps, largest, nearest_on_surface,
    },
    shared::{add_named_feature, click_ui_widget, create_cv_curve, list_model_features},
    tool_picks::{accept, begin, made, pick_face_near},
    tool_windows::fill_tool,
    visible_region::drawn_triangles,
};
use super::{
    checks::assert_only_edge_row_moved,
    collections::{add_flat_patch, body_box},
};
use crate::{steps::expect, world::BddWorld};
use cucumber::{given, then, when};
use serde_json::json;

const SQUARE: &str = "SquareSurface";
/// Rows of the Square panel, one for each boundary.
const BOUNDARY_ROWS: [&str; 4] = ["First Curve", "Opposite Curve", "First Side", "Second Side"];
const PATCH: &str = "SweepPatch";
const SWEEP: &str = "EdgeSweep";
const PATH: &str = "ExtrusionPath";
const EXTRUSION: &str = "PathExtrusion";
const CURVED_PATCH: &str = "CurvedPatch";
const TRIMMED: &str = "NaturalTrim";
const OFFSET: &str = "TrimmedOffset";
/// Largest distance in cm between a path and the surface that follows it.
const FOLLOW_CM: f64 = 1e-3;

#[given("a committed square surface")]
fn given_square_surface(world: &mut BddWorld) {
    let corners: [Point3; 4] = [
        [0.0; 3],
        [10.0, 0.0, 0.0],
        [10.0, 10.0, 0.0],
        [0.0, 10.0, 0.0],
    ];
    let sides = [("c0", 0, 1), ("c1", 3, 2), ("d0", 0, 3), ("d1", 1, 2)];
    let mut args = json!({});
    for (side, start, end) in sides {
        create_keypoint_line(world, side, corners[start], corners[end]);
        args[side] = json!({ "featureId": feature_id(world, side) });
    }
    add_named_feature(world, "square", args, SQUARE);
}

#[when("I choose Edit Feature on the square surface")]
fn when_edit_square(world: &mut BddWorld) {
    edit_panel::open(world, SQUARE);
}

#[then("four boundary rows are listed")]
fn then_four_boundary_rows(world: &mut BddWorld) {
    for row in BOUNDARY_ROWS {
        expect::field_value(world, row, "1");
    }
}

#[given("an accepted Align 2008 feature that moved the first surface to Continuity Curvature")]
fn given_curvature_alignment(world: &mut BddWorld) {
    create_aligned_patch_pair(world, "g2");
}

#[when("I choose Edit Feature, change Continuity to Position and accept")]
fn when_align_by_position(world: &mut BddWorld) {
    edit_panel::set_choice(world, "AlignP2ToP1", "Continuity", "G0");
}

#[then("the first surface differs from its shape before the alignment only in the edge CV row")]
fn then_only_edge_row_differs(world: &mut BddWorld) {
    assert_only_edge_row_moved(world);
}

#[given(
    "a disposable scene contains a surface patch and a profile curve that touches a free edge of the patch"
)]
fn given_patch_and_profile(world: &mut BddWorld) {
    add_flat_patch(world, PATCH, [0.0, 10.0], [0.0, 10.0]);
    let cvs = [
        [10.0, 0.0, 0.0],
        [10.0, 0.0, 1.0],
        [11.0, 0.0, 2.0],
        [12.0, 0.0, 3.0],
    ];
    create_cv_curve(world, "SweepProfile", &cvs);
}

/// Index of the edge of the patch at X = 10 cm, which the profile touches.
fn touched_edge(world: &BddWorld) -> usize {
    let is_touched = |index: &usize| {
        let places = edge_samples(world, PATCH, *index, 3);
        places
            .iter()
            .all(|at| (at[0] - 10.0).abs() <= SAME_POINT_CM)
    };
    (0..4).find(is_touched).expect("an edge at X = 10 cm")
}

#[when("I profile-sweep the profile curve with that surface edge as the path")]
fn when_sweep_along_edge(world: &mut BddWorld) {
    let edge = edge_key(world, PATCH, touched_edge(world));
    let args = json!({
        "profile": { "featureId": feature_id(world, "SweepProfile") },
        "rail1": { "referenceKey": edge }
    });
    add_named_feature(world, "rail", args, SWEEP);
}

#[then("one surface follows the surface edge")]
fn then_surface_follows_edge(world: &mut BddWorld) {
    assert_eq!(feature_body(world, SWEEP).faces, 1, "faces of the sweep");
    let edge = edge_samples(world, PATCH, touched_edge(world), 9);
    assert_on_surface(world, SWEEP, &edge);
    let [low, high] = body_box(world, SWEEP);
    let is_swept = low[1].abs() <= FOLLOW_CM && (high[1] - 10.0).abs() <= FOLLOW_CM;
    assert!(
        is_swept,
        "expected 0 to 10 cm along Y, got {low:?} to {high:?}"
    );
}

fn assert_on_surface(world: &BddWorld, name: &str, places: &[Point3]) {
    let (gap, _) = nearest_on_surface(world, name, places);
    assert!(
        gap <= FOLLOW_CM,
        "{name:?}: {gap} cm from the path {places:?}"
    );
}

#[given("a committed extrusion of a circle profile along a path curve")]
fn given_circle_along_path(world: &mut BddWorld) {
    let circle = json!({ "shape": "circle", "points": [[0.0, 0.0, 0.0]], "radius": "1 cm" });
    add_named_feature(world, "keypointCurve", circle, "ExtrusionProfile");
    let start = edge_samples(world, "ExtrusionProfile", 0, 2)[0];
    create_keypoint_line(world, PATH, start, [start[0], start[1], 10.0]);
    let args = json!({
        "profile": { "featureId": feature_id(world, "ExtrusionProfile") },
        "rail1": { "featureId": feature_id(world, PATH) }
    });
    add_named_feature(world, "rail", args, EXTRUSION);
    assert_on_surface(world, EXTRUSION, &edge_samples(world, PATH, 0, 9));
}

#[when("I move a control point of the path curve")]
fn when_move_path_point(world: &mut BddWorld) {
    let [start, end] = path_ends(world);
    let points = json!({ "points": [start, [end[0] + 3.0, end[1], end[2]]] });
    edit_arguments(world, PATH, &points);
    let moved = path_ends(world)[1][0] - end[0];
    assert!(
        (moved - 3.0).abs() <= SAME_POINT_CM,
        "path moved by {moved} cm"
    );
}

fn path_ends(world: &BddWorld) -> [Point3; 2] {
    let ends = edge_samples(world, PATH, 0, 2);
    [ends[0], ends[1]]
}

#[then("the extrusion rebuilds along the changed path")]
fn then_extrusion_follows_path(world: &mut BddWorld) {
    assert_on_surface(world, EXTRUSION, &edge_samples(world, PATH, 0, 9));
    let [_, high] = body_box(world, EXTRUSION);
    assert!(
        (high[0] - 4.0).abs() <= 0.01,
        "expected X to 4 cm, got {high:?}"
    );
}

#[given("a curved patch")]
fn given_curved_patch(world: &mut BddWorld) {
    let row = |y: f64| [[0.0, y, 0.0], [3.0, y, 2.0], [6.0, y, 2.0], [9.0, y, 0.0]];
    let args = json!({ "uCurves": [row(0.0), row(3.0), row(6.0), row(9.0)] });
    add_named_feature(world, "networkSurface", args, CURVED_PATCH);
}

/// Convert the newest object in the window. A point cloud is not a feature, and has its own tool.
/// The panel uses the picked face only to find the body.
#[when("I convert it to a mesh")]
fn when_convert_to_mesh(world: &mut BddWorld) {
    if list_model_features(world).is_empty() {
        convert_cloud(world);
        return;
    }
    begin(world, "Surface.NurbsToMesh");
    pick_face_near(world, "Surface", [5.0, 5.0, 10.0]);
    accept(world);
}

/// A flat face with more than three corners is drawn with more than one triangle.
#[then("every face of the mesh is a triangle")]
fn then_each_face_is_a_triangle(world: &mut BddWorld) {
    let mesh = made(world);
    let faces = drawn_triangles(world, &mesh);
    let count = usize::try_from(feature_body(world, &mesh).faces).expect("a count of faces");
    assert!(
        count > 1 && faces.len() == count,
        "{} of {count} faces",
        faces.len()
    );
    let wrong = faces.iter().filter(|face| face.len() != 1).count();
    assert_eq!(wrong, 0, "faces of the mesh that are not one triangle");
}

/// A circle around the patch keeps the full patch, thus the trim has no effect on the shape.
#[given("a trimmed patch whose trim boundary is its natural boundary")]
fn given_natural_trim(world: &mut BddWorld) {
    add_flat_patch(world, "OffsetSource", [0.0, 10.0], [0.0, 10.0]);
    let circle = json!({ "shape": "circle", "points": [[5.0, 5.0, 0.0]], "radius": "9 cm" });
    add_named_feature(world, "keypointCurve", circle, "AroundPatch");
    let args = json!({
        "targetFaceKey": face_key(world, "OffsetSource"),
        "toolRef": edge_key(world, "AroundPatch", 0),
        "trimMode": "keepInside"
    });
    add_named_feature(world, "trim", args, TRIMMED);
    // The trim is a feature with a loop of its own. The loop has the four natural sides, because
    // no part of the circle is on the patch.
    assert_eq!(feature_body(world, TRIMMED).edges, 4, "sides of the trim");
    let read = body_box(world, TRIMMED);
    let gap = largest(&gaps(&read, &[[0.0; 3], [10.0, 10.0, 0.0]]));
    assert!(gap <= FOLLOW_CM, "expected the full patch, got {read:?}");
}

#[when("I offset it by 5 mm with the default options")]
fn when_offset_trimmed(world: &mut BddWorld) {
    let args = json!({ "surfaceKeys": [face_key(world, TRIMMED)], "distance": "5 mm" });
    add_named_feature(world, "surfaceOffset", args, OFFSET);
}

#[then("the offset surface is an untrimmed surface")]
fn then_offset_is_untrimmed(world: &mut BddWorld) {
    assert_eq!(feature_body(world, OFFSET).edges, 4, "natural edges");
    let read = body_box(world, OFFSET);
    let gap = largest(&gaps(&read, &[[0.0, 0.0, 0.5], [10.0, 10.0, 0.5]]));
    assert!(
        gap <= FOLLOW_CM,
        "expected the full patch at 5 mm, got {read:?}"
    );
}

#[given("a surface duplicated with Number 3")]
fn given_three_duplicates(world: &mut BddWorld) {
    add_flat_patch(world, PATCH, [0.0, 10.0], [0.0, 10.0]);
    click_ui_widget(world, PATCH);
    let values = [("Number", "3"), ("Translation X", "10")];
    fill_tool(world, "Duplicate Object", &values);
}

#[then("the source and the three duplicates have four different object identifiers")]
fn then_four_identifiers(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    let mut keys: Vec<String> = live_bodies(world)
        .into_iter()
        .map(|body| body.key)
        .collect();
    assert_eq!(keys.len(), 4, "the source and three duplicates");
    keys.sort();
    keys.dedup();
    assert_eq!(keys.len(), 4, "different identifiers: {keys:?}");
}
