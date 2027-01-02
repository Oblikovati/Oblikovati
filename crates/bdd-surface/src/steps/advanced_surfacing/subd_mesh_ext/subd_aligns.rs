// SPDX-License-Identifier: GPL-2.0-only
//! A row of CVs of a subdivision body on a curve or on a surface (#4304, #4405).

use super::{
    cages::{BODY, Cage, add_sheet, cage_of},
    meshes::{distance_to, triangles_of},
};
use crate::{
    steps::{
        advanced_surfacing::{
            audit::{
                collections::add_level_patch,
                notes::{recall, remember},
                reopened_surfaces::reopen_and_edit,
            },
            edit_panel::{self, set_open_choice},
            geometry_probe::{Point3, distance, edge_samples, nearest_on_edge},
            shared::create_cv_curve,
            tool_picks::{accept, begin, made, pick_at, pick_edge_near},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const ALIGN_TO_CURVE: &str = "Subdiv Align to Curve";
const ALIGN_TO_SURFACE: &str = "Subdiv Align to Surface";
const CURVE: &str = "TargetCurve";
const PATCH: &str = "TargetPatch";
/// The side of the sheet that a tool aligns. The sheet goes from -5 to 5 cm.
const SIDE_X: f64 = 5.0;
/// 0.01 mm in cm.
const ON_CURVE_CM: f64 = 1e-3;

/// The places of the CVs on the side of a sheet with `faces` faces along each side.
fn side_places(faces: usize) -> Vec<Point3> {
    let step = 2.0 * SIDE_X / faces as f64;
    let places = (0..=faces).map(|at| [SIDE_X, step * at as f64 - SIDE_X, 0.0]);
    places.collect()
}

fn pick_side(world: &mut BddWorld, faces: usize) {
    for at in side_places(faces) {
        pick_at(world, "Vertices", at);
    }
}

/// A sheet of 4 x 4 faces has five CVs along each side. The curve is an arch beside one side.
#[given(
    regex = r"^(?:a subdivision body and a free curve near one of its edge loops|a row of 5 cage CVs and a target curve|a subdivision body with a row of 5 cage CVs and a target curve)$"
)]
fn given_subd_and_target_curve(world: &mut BddWorld) {
    add_sheet(world, BODY, 4);
    let arch = [
        [6.0, -5.0, 0.0],
        [6.5, -2.0, 0.6],
        [6.5, 2.0, 0.6],
        [6.0, 5.0, 0.0],
    ];
    create_cv_curve(world, CURVE, &arch);
}

fn align_to_curve(world: &mut BddWorld, align: &str) {
    begin(world, ALIGN_TO_CURVE);
    pick_side(world, 4);
    pick_edge_near(world, "Curve", [6.5, 0.0, 0.5]);
    set_open_choice(world, "Align", align);
    accept(world);
}

#[when(regex = r"^I align (?:the edge loop's CVs to the curve|with Limit Surface)$")]
fn when_align_subd_to_curve(world: &mut BddWorld) {
    align_to_curve(world, "Limit Surface");
}

#[when("I align the row to the curve with Create History on")]
fn when_align_row_to_curve(world: &mut BddWorld) {
    align_to_curve(world, "Control Cage");
}

/// The cage of the aligned body. The part can also have the target surface.
fn aligned_cage(world: &BddWorld) -> Cage {
    cage_of(world, &made(world))
}

/// The CV rows of a sheet with `columns` CVs along each side, the row with the largest X first.
/// Each row goes along Y.
fn rows_from_side(cage: &Cage, columns: usize) -> Vec<Vec<Point3>> {
    let mut vertices = cage.vertices.clone();
    vertices.sort_by(|a, b| b[0].total_cmp(&a[0]));
    let rows = vertices.chunks_mut(columns).map(|row| {
        row.sort_by(|a, b| a[1].total_cmp(&b[1]));
        row.to_vec()
    });
    rows.collect()
}

/// The points of the limit surface for the CVs of a border row. The border is a cubic B-spline of
/// its CVs, and it goes through its two ends.
fn limit_points(row: &[Point3]) -> Vec<Point3> {
    let middle = |near: &[Point3]| {
        std::array::from_fn(|axis| (near[0][axis] + 4.0 * near[1][axis] + near[2][axis]) / 6.0)
    };
    let inner = row.windows(3).map(middle);
    let ends = [row[0], row[row.len() - 1]];
    ends.into_iter().chain(inner).collect()
}

#[then("the body's limit surface edge follows the curve")]
#[then("the limit points of that row lie on the curve within 0.01 mm")]
fn then_limit_edge_follows_curve(world: &mut BddWorld) {
    let row = rows_from_side(&aligned_cage(world), 5).swap_remove(0);
    let limit = limit_points(&row);
    let gaps = nearest_on_edge(world, CURVE, 0, &limit).distances;
    assert!(
        gaps.iter().all(|gap| *gap <= ON_CURVE_CM),
        "distances in cm of {limit:?} from the curve: {gaps:?}"
    );
    let [start, end] = [0, 1].map(|at| edge_samples(world, CURVE, 0, 2)[at]);
    assert!(
        distance(start, end) > 9.0,
        "the curve is as long as the row"
    );
    assert_limit_at(world, &limit);
}

/// The drawn surface goes through `places`.
fn assert_limit_at(world: &BddWorld, places: &[Point3]) {
    let limit = triangles_of(world, &made(world));
    for at in places {
        let gap = distance_to(&limit, *at);
        assert!(gap <= 1e-3, "the limit surface is {gap} cm from {at:?}");
    }
}

/// The patch is level, and it starts 5 mm to the side of the sheet and 3 mm above it.
fn add_target_patch(world: &mut BddWorld, faces: usize) {
    add_sheet(world, BODY, faces);
    add_level_patch(world, PATCH, [[5.5, 15.5], [-5.0, 5.0]], 0.3);
}

fn align_to_patch(world: &mut BddWorld, faces: usize, approximation: &str) {
    begin(world, ALIGN_TO_SURFACE);
    pick_side(world, faces);
    pick_at(world, "Surface", [9.0, 1.0, 0.3]);
    set_open_choice(world, "Approximation", approximation);
    accept(world);
}

#[given("a subdivision body next to a NURBS patch")]
fn given_subd_next_to_nurbs_patch(world: &mut BddWorld) {
    add_target_patch(world, 4);
}

#[when("I align the body's border edges to the patch edge with tangency")]
fn when_align_border_to_patch_tangency(world: &mut BddWorld) {
    align_to_patch(world, 4, "Degree 2");
}

/// The patch is level, thus the cage row beside the border has the height of the patch.
#[then("the body's limit surface meets the patch edge tangentially")]
fn then_limit_meets_patch_tangentially(world: &mut BddWorld) {
    assert_limit_at(world, &[-4.0, 0.0, 4.0].map(|y| [5.5, y, 0.3]));
    let row = rows_from_side(&aligned_cage(world), 5).swap_remove(1);
    let is_level = row.iter().all(|at| (at[2] - 0.3).abs() < 1e-3);
    assert!(
        is_level,
        "expected the second row at z = 0.3 cm, got {row:?}"
    );
}

/// "Cubic" of the scenario is "Degree 3" in the captured panel.
#[given("a border row aligned to a surface with Cubic continuity")]
fn given_border_row_cubic_continuity(world: &mut BddWorld) {
    add_target_patch(world, 4);
    align_to_patch(world, 4, "Degree 3");
}

#[then("the first two interior rows have moved")]
fn then_first_two_interior_rows_moved(world: &mut BddWorld) {
    let before = rows_from_side(&cage_of(world, BODY), 5);
    let after = rows_from_side(&aligned_cage(world), 5);
    let moved = |row: usize| {
        let mut pairs = before[row].iter().zip(&after[row]);
        pairs.any(|(before, after)| distance(*before, *after) > 1e-4)
    };
    assert_eq!([1, 2].map(moved), [true, true], "interior rows that moved");
}

#[given("a subdivision body with a border row of 4 cage CVs next to a NURBS patch")]
fn given_row_of_4_next_to_patch(world: &mut BddWorld) {
    add_target_patch(world, 3);
}

#[when("I align the row to the patch with Create History on")]
fn when_align_row_to_patch(world: &mut BddWorld) {
    align_to_patch(world, 3, "Degree 3");
}

/// The names that the panel shows for the CVs on the side of the sheet.
fn side_names(world: &BddWorld, faces: usize) -> String {
    let cage = cage_of(world, BODY);
    let places = side_places(faces).into_iter();
    let names = places.map(|at| format!("{BODY}: Vertex {}", cage.vertex_at(at) + 1));
    names.collect::<Vec<_>>().join(", ")
}

/// The open panel shows the CVs on the side of the sheet, and the `target` in its `field`.
fn assert_picks(world: &BddWorld, faces: usize, [field, target]: [&str; 2]) {
    expect::field_value(world, "Picks of Vertices", &side_names(world, faces));
    expect::field_value(world, &format!("Picks of {field}"), target);
}

fn assert_kept(world: &mut BddWorld, faces: usize, target: [&str; 2]) {
    let feature = made(world);
    edit_panel::open(world, &feature);
    assert_picks(world, faces, target);
    edit_panel::close_with(world, "Cancel");
}

#[then("the body has an align feature that refers to the curve and to those 5 CVs")]
fn then_feature_has_curve(world: &mut BddWorld) {
    assert_kept(world, 4, ["Curve", CURVE]);
}

#[then("the body has an align feature that refers to the patch and to those 4 CVs")]
fn then_feature_has_patch(world: &mut BddWorld) {
    assert_kept(world, 3, ["Surface", PATCH]);
}

#[given(
    "a row of 5 cage CVs aligned to a curve with Projection Type Closest, Start 0 and End 1, with history"
)]
fn given_row_aligned_to_curve(world: &mut BddWorld) {
    given_subd_and_target_curve(world);
    when_align_row_to_curve(world);
    remember_cage(world);
}

#[given(
    "a border row of 4 cage CVs aligned to a NURBS patch with Projection direction Closest, with history"
)]
fn given_row_aligned_to_patch(world: &mut BddWorld) {
    given_row_of_4_next_to_patch(world);
    when_align_row_to_patch(world);
    remember_cage(world);
}

fn remember_cage(world: &mut BddWorld) {
    let places = aligned_cage(world).vertices.concat();
    remember(world, "aligned-cage", &places);
}

fn assert_same_cage(world: &BddWorld) {
    let places = aligned_cage(world).vertices.concat();
    assert_eq!(places, recall(world, "aligned-cage"), "CVs of the body");
}

#[when("I save the document, reopen it and edit the align feature")]
fn when_reopen_and_edit_align(world: &mut BddWorld) {
    let feature = made(world);
    reopen_and_edit(world, &feature);
}

#[then(
    "the feature reports the same 5 CVs, the same curve, Projection Type Closest, Start 0 and End 1"
)]
fn then_reports_same_curve(world: &mut BddWorld) {
    assert_picks(world, 4, ["Curve", CURVE]);
    for (field, value) in [("Projection Type", "Closest"), ("Start", "0"), ("End", "1")] {
        edit_panel::show_field(world, field);
        expect::field_value(world, field, value);
    }
    assert_same_cage(world);
}

#[then("the feature reports the same 4 CVs, the same patch and Projection direction Closest")]
fn then_reports_same_patch(world: &mut BddWorld) {
    assert_picks(world, 3, ["Surface", PATCH]);
    edit_panel::show_field(world, "Projection Direction");
    expect::field_value(world, "Projection Direction", "Closest");
    assert_same_cage(world);
}
