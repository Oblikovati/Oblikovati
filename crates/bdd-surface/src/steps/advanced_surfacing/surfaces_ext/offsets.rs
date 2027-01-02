// SPDX-License-Identifier: GPL-2.0-only
//! Offsets of a patch (#4304, review of #4453).

use crate::{
    steps::{
        advanced_surfacing::{
            audit::{collections::add_flat_patch, reopened_surfaces::edit_last_feature},
            domain_checks::create_keypoint_line,
            edit_panel::set_open_choice,
            geometry_probe::{
                distance, edge_degree, edge_key, edge_spans, face_key, nearest_on_surface,
                surface_at,
            },
            shared::add_named_feature,
            surfaces_ext::faces::edges_of,
            tool_picks::{accept, begin, made, pick_at, pick_face_near},
            tool_windows::fill_field,
        },
        expect,
        part::panel_scroll::reveal,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

const OFFSET_BASE: &str = "OffsetBase";
/// The patch P1 of the fixture is the first surface of this feature.
const FIXTURE_PATCH: &str = "two-patch-g0-gap";
const VARIABLE_OFFSET: &str = "Variable Surface Offset";
/// The four corners of a patch in its parameters.
const CORNERS: [[f64; 2]; 4] = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
/// Largest difference in cm between a measured distance and its value in a step (0.01 mm).
const NEAR_CM: f64 = 1e-3;

/// A bent patch: a flat one has an exact offset for each method.
fn add_offsettable_patch(world: &mut BddWorld, name: &str) {
    let row = |y: f64, z: f64| [[0.0, y, 0.0], [5.0, y, z], [10.0, y, 0.0]];
    let args = json!({ "uCurves": [row(0.0, 0.0), row(5.0, 0.5), row(10.0, 0.0)] });
    add_named_feature(world, "networkSurface", args, name);
}

/// The degree and the number of spans of each edge.
fn edge_shapes(world: &BddWorld, name: &str) -> Vec<(u64, u64)> {
    let edges = 0..edges_of(world, name).len();
    let shape = |index| {
        let degree = edge_degree(world, name, index);
        (degree, edge_spans(world, name, index))
    };
    let mut shapes: Vec<(u64, u64)> = edges.map(shape).collect();
    shapes.sort_unstable();
    shapes
}

/// Open the offset panel with the patch in its selection and a distance of 2 mm.
fn preview_offset(world: &mut BddWorld) {
    add_offsettable_patch(world, OFFSET_BASE);
    begin(world, "Surface.Offset");
    pick_at(world, "Surface", [5.0, 5.0, 0.5]);
    fill_field(world, "Distance", "2 mm");
}

#[given("a surface offset preview")]
fn given_surface_offset_preview(world: &mut BddWorld) {
    preview_offset(world);
}

#[when("I set Offset Mode to Original")]
fn when_offset_mode_original(world: &mut BddWorld) {
    set_open_choice(world, "Offset Mode", "Original");
    accept(world);
}

#[then("the offset has the same degree and span count as the input")]
fn then_offset_keeps_structure(world: &mut BddWorld) {
    let offset = made(world);
    assert_eq!(
        edge_shapes(world, &offset),
        edge_shapes(world, OFFSET_BASE),
        "degree and spans"
    );
}

#[given(
    "Surface Offset is active with Offset Mode Explicit, degree 3 in U and V and 1 span in U and V"
)]
fn given_explicit_offset(world: &mut BddWorld) {
    add_offsettable_patch(world, OFFSET_BASE);
    begin(world, "Surface.Offset");
    set_open_choice(world, "Offset Mode", "Explicit");
    for (field, value) in [
        ("Degree U", "3"),
        ("Degree V", "3"),
        ("Spans U", "1"),
        ("Spans V", "1"),
    ] {
        fill_field(world, field, value);
    }
}

#[when("I offset an untrimmed patch by 5 mm")]
fn when_offset_untrimmed_patch(world: &mut BddWorld) {
    pick_at(world, "Surface", [5.0, 5.0, 0.5]);
    fill_field(world, "Distance", "5 mm");
    accept(world);
}

#[then("the offset surface has degree 3 in both directions and one span in both directions")]
fn then_offset_has_explicit_structure(world: &mut BddWorld) {
    let offset = made(world);
    assert_eq!(edge_shapes(world, &offset), [(3, 1); 4], "degree and spans");
}

#[given("Surface Offset is active with Offset Mode Automatic and Deviation Tolerance 0.01 mm")]
fn given_surface_offset_auto(world: &mut BddWorld) {
    begin(world, "Surface.Offset");
    set_open_choice(world, "Offset Mode", "Automatic");
    fill_field(world, "Deviation Tolerance", "0.01 mm");
}

#[when("I select patch P1 and enter distance 2 mm")]
fn when_offset_p1_2mm(world: &mut BddWorld) {
    pick_face_near(world, "Surface", [5.0, 5.0, 0.5]);
    fill_field(world, "Distance", "2 mm");
    accept(world);
}

/// Each measured place of the patch has the offset surface at 2 mm along its normal.
#[then(
    "an offset surface is created whose maximum deviation from a true 2 mm offset is within 0.01 mm"
)]
fn then_offset_within_tol(world: &mut BddWorld) {
    let offset = made(world);
    let steps = [0.0, 0.2, 0.4, 0.6, 0.8, 1.0];
    let places = steps
        .iter()
        .flat_map(|u| steps.iter().map(move |v| [*u, *v]));
    let worst = places.map(|uv| {
        let (at, normal) = surface_at(world, FIXTURE_PATCH, uv);
        let moved = |side: f64| std::array::from_fn(|i| at[i] + normal[i] * 0.2 * side);
        let [up, down] =
            [1.0, -1.0].map(|side| nearest_on_surface(world, &offset, &[moved(side)]).0);
        (up.min(down), uv, at, normal)
    });
    let worst = worst.max_by(|a, b| a.0.total_cmp(&b.0)).expect("a place");
    assert!(
        worst.0 <= NEAR_CM,
        "{offset:?}: distance from the true offset in cm, U and V, place, normal: {worst:?}"
    );
}

fn preview_variable_offset(world: &mut BddWorld, patch: &str) {
    add_offsettable_patch(world, patch);
    begin(world, VARIABLE_OFFSET);
    pick_at(world, "Surface", [5.0, 5.0, 0.5]);
}

fn enter_corner_distances(world: &mut BddWorld, distances: [u8; 4]) {
    for (index, distance) in distances.into_iter().enumerate() {
        fill_field(
            world,
            &format!("Corner {}", index + 1),
            &format!("{distance} mm"),
        );
    }
    accept(world);
}

#[given("Variable Surface Offset is active on untrimmed patch P1")]
fn given_var_offset_active(world: &mut BddWorld) {
    preview_variable_offset(world, "P1");
}

#[when("I set the four corner distances to 1, 2, 3 and 4 mm")]
fn when_set_four_corner_dists(world: &mut BddWorld) {
    enter_corner_distances(world, [1, 2, 3, 4]);
}

/// Distance in cm between the patch `patch` and the offset at the parameters `uv`.
fn offset_at(world: &BddWorld, patch: &str, uv: [f64; 2]) -> f64 {
    let (from, _) = surface_at(world, patch, uv);
    let (to, _) = surface_at(world, &made(world), uv);
    distance(from, to)
}

#[then("each offset corner lies at its specified distance from the matching input corner")]
fn then_var_offset_corners_match(world: &mut BddWorld) {
    for (uv, expected) in CORNERS.into_iter().zip([0.1, 0.2, 0.3, 0.4]) {
        let read = offset_at(world, "P1", uv);
        assert!(
            (read - expected).abs() <= NEAR_CM,
            "corner {uv:?}: {read} cm, not {expected}"
        );
    }
}

#[then("the offset at the surface centre is 2 mm")]
fn then_offset_at_centre(world: &mut BddWorld) {
    let read = offset_at(world, "BilinearP1", [0.5, 0.5]);
    assert!((read - 0.2).abs() <= NEAR_CM, "expected 0.2 cm, got {read}");
}

#[given("a variable surface offset of an untrimmed patch with corner distances 1, 2, 3 and 4 mm")]
fn given_made_variable_offset(world: &mut BddWorld) {
    preview_variable_offset(world, "P1");
    enter_corner_distances(world, [1, 2, 3, 4]);
}

#[then("Edit Feature shows 1, 2, 3 and 4 mm at the same four corners")]
fn then_panel_shows_corner_distances(world: &mut BddWorld) {
    then_var_offset_corners_match(world);
    edit_last_feature(world);
    for corner in 1..=4 {
        let field = format!("Corner {corner}");
        reveal(world, &field);
        expect::field_value(world, &field, &format!("{corner} mm"));
    }
}

#[then("selecting a trimmed surface is refused")]
fn then_trimmed_var_offset_refused(world: &mut BddWorld) {
    add_flat_patch(world, "TrimmedSrf1", [20.0, 30.0], [0.0, 10.0]);
    create_keypoint_line(world, "CutLine", [25.0, -1.0, 0.0], [25.0, 11.0, 0.0]);
    let args = json!({
        "targetFaceKey": face_key(world, "TrimmedSrf1"),
        "toolRef": edge_key(world, "CutLine", 0),
        "trimMode": "keepInside"
    });
    add_named_feature(world, "trim", args, "Trimmed1");
    begin(world, VARIABLE_OFFSET);
    pick_at(world, "Surface", [22.0, 5.0, 0.0]);
    expect::field_value(world, "Surface", "0/1");
}

#[given("corner offsets 1, 1, 3 and 3")]
fn given_bilinear_corners(world: &mut BddWorld) {
    preview_variable_offset(world, "BilinearP1");
    enter_corner_distances(world, [1, 1, 3, 3]);
}
