// SPDX-License-Identifier: GPL-2.0-only
//! Accelerated Surface, Align 2008, and Refit Surfaces. The application has the alignment only, with
//! the name Align Surface (#4304, review of #4453).

use crate::{
    steps::{
        advanced_surfacing::{
            audit::collections::add_flat_patch,
            edit_panel::set_open_choice,
            eval::align::PICKS,
            geometry_probe::{
                Point3, edge_degree, edge_spans, face_key, feature_id, nearest_on_surface,
                surface_at,
            },
            joints::{assert_curvature_with_others, assert_tangent_to_others},
            shared::{add_named_feature, click_ui_widget, create_cv_curve},
            surfaces_ext::faces::{assert_edge_shape, assert_on_model, edges_of},
            tool_picks::{accept, begin, made, pick_at, pick_edge_near},
            tool_windows::fill_field,
        },
        expect,
        part::panel_scroll::reveal,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

const ACCELERATED: &str = "Accelerated Surface";
pub(super) const ALIGN: &str = "Surface.Align";
const REFIT: &str = "Refit Surfaces";
const SOURCE: &str = "AccelBase1";
/// The curve on the flat source surface goes along X at this Y in cm.
const CURVE_Y: f64 = 5.0;

/// A flat surface from 0 to 10 cm with a curve across its middle.
#[given("a disposable surface with a curve-on-surface across it is open")]
fn given_surface_with_cos(world: &mut BddWorld) {
    add_flat_patch(world, SOURCE, [0.0, 10.0], [0.0, 10.0]);
    let above = [0.0, 3.0, 7.0, 10.0].map(|x| [x, CURVE_Y, 2.0]);
    create_cv_curve(world, "AccelLine", &above);
    let args = json!({
        "curve": { "featureId": feature_id(world, "AccelLine") },
        "operation": "project",
        "surface": face_key(world, SOURCE)
    });
    add_named_feature(world, "editCurve", args, "AccelCos");
}

fn preview_accelerated(world: &mut BddWorld) {
    begin(world, ACCELERATED);
    pick_edge_near(world, "Curves", [5.0, CURVE_Y, 0.0]);
}

#[when(
    regex = r"^I build an accelerated surface from the curve-on-surface with length (\d+) mm and normal distance (\d+) mm at G1 Tangent$"
)]
fn when_build_accelerated(world: &mut BddWorld, length: String, height: String) {
    preview_accelerated(world);
    fill_field(world, "Length", &format!("{length} mm"));
    fill_field(world, "Normal Distance", &format!("{height} mm"));
    set_open_choice(world, "Continuity", "G1");
    accept(world);
}

#[then("a new surface starts on the curve-on-surface and is tangent to the source surface")]
fn then_accelerated_tangent(world: &mut BddWorld) {
    let surface = made(world);
    let on_curve = |at: &Point3| (at[1] - CURVE_Y).abs() < 1e-3 && at[2].abs() < 1e-3;
    let starts = edges_of(world, &surface)
        .iter()
        .any(|edge| edge.iter().all(on_curve));
    assert!(starts, "{surface:?}: expected an edge on the curve");
    assert_tangent_to_others(world, &surface, 1);
}

#[then(regex = r"^its free edge lies about (\d+) mm from the source line and (\d+) mm above it$")]
fn then_accelerated_free_edge(world: &mut BddWorld, length_mm: f64, height_mm: f64) {
    let wanted = [length_mm / 10.0, height_mm / 10.0];
    let is_far = |edge: &Vec<Point3>| {
        edge.iter().all(|at| {
            let miss = [(at[1] - CURVE_Y).abs() - wanted[0], at[2] - wanted[1]];
            miss.iter().all(|part| part.abs() < 0.05)
        })
    };
    let edges = edges_of(world, &made(world));
    assert!(
        edges.iter().any(is_far),
        "expected an edge at {wanted:?} cm, got {edges:?}"
    );
}

#[given("an accelerated surface preview at G1 Tangent")]
fn given_accel_preview_g1(world: &mut BddWorld) {
    given_surface_with_cos(world);
    preview_accelerated(world);
    set_open_choice(world, "Continuity", "G1");
}

#[when("I set Continuity to G2 Curvature")]
fn when_set_continuity_g2(world: &mut BddWorld) {
    set_open_choice(world, "Continuity", "G2");
    accept(world);
}

#[then("the continuity check reports curvature continuity along the source line")]
fn then_continuity_reports_g2(world: &mut BddWorld) {
    assert_curvature_with_others(world, &made(world), 1);
}

#[given("a flat 100 x 100 mm surface with normal +Z and an edge picked as the source")]
fn given_flat_100x100(world: &mut BddWorld) {
    add_flat_patch(world, SOURCE, [0.0, 10.0], [0.0, 10.0]);
    let normal = surface_at(world, SOURCE, [0.5, 0.5]).1;
    assert!(normal[2] > 0.999, "expected the normal +Z, got {normal:?}");
    begin(world, ACCELERATED);
    pick_edge_near(world, "Curves", [10.0, 5.0, 0.0]);
}

#[when(regex = r"^I set Normal Distance to (-?\d+)$")]
fn when_set_normal_distance(world: &mut BddWorld, distance: String) {
    fill_field(world, "Normal Distance", &format!("{distance} mm"));
    accept(world);
}

#[then(regex = r"^the far edge of the new surface lies (\d+) mm below the source plane$")]
fn then_far_edge_below(world: &mut BddWorld, depth_mm: f64) {
    let is_low = |at: &Point3| (at[2] * 10.0 + depth_mm).abs() < 0.01;
    let edges = edges_of(world, &made(world));
    let is_there = edges.iter().any(|edge| edge.iter().all(is_low));
    assert!(
        is_there,
        "expected an edge {depth_mm} mm below z = 0, got {edges:?}"
    );
}

#[given("Explicit Control is on with degree 5")]
fn given_explicit_control_deg5(world: &mut BddWorld) {
    given_surface_with_cos(world);
    preview_accelerated(world);
    click_ui_widget(world, "Explicit Control");
    fill_field(world, "Degree", "5");
}

#[when("I set Continuity to G3")]
fn when_set_continuity_g3(world: &mut BddWorld) {
    set_open_choice(world, "Continuity", "G3");
    click_ui_widget(world, "OK");
}

/// The first patch is flat, and the second one starts at its side and goes up.
#[given("two patches sharing an edge with only position continuity")]
pub(super) fn given_two_patches_g0_only(world: &mut BddWorld) {
    add_flat_patch(world, "PatchG0A", [0.0, 10.0], [0.0, 10.0]);
    // Four CVs across the edge let the first two rows move while the far side stays.
    let row = |y: f64| [10.0, 13.0, 16.0, 20.0].map(|x| [x, y, (x - 10.0) * 0.5]);
    let args = json!({ "uCurves": [row(0.0), row(3.0), row(7.0), row(10.0)] });
    add_named_feature(world, "networkSurface", args, "PatchG0B");
}

/// Pick the inclined patch, which moves, and then the flat one, which stays.
pub(super) fn pick_two_patches(world: &mut BddWorld) {
    pick_at(world, PICKS, [15.0, 5.0, 2.5]);
    pick_at(world, PICKS, [5.0, 5.0, 0.0]);
}

#[when("I align the second patch to the first at tangent continuity with the legacy tool")]
fn when_align_legacy_g1(world: &mut BddWorld) {
    begin(world, ALIGN);
    pick_two_patches(world);
    set_open_choice(world, "Continuity", "G1");
    accept(world);
}

#[then("the shared edge reports tangent continuity")]
fn then_shared_edge_g1(world: &mut BddWorld) {
    let aligned = made(world);
    assert_on_model(world, &[[10.0, 5.0, 0.0]]);
    assert_tangent_to_others(world, &aligned, 1);
}

#[given("a degree-3 single-span surface with Lock Position and Lock Tangent rows on")]
fn given_deg3_locked_rows(world: &mut BddWorld) {
    given_two_patches_g0_only(world);
    assert_edge_shape(world, "PatchG0B", 3, 1);
    begin(world, ALIGN);
    for row in ["Lock Position", "Lock Tangent"] {
        reveal(world, row);
        click_ui_widget(world, row);
        expect::widget_checked(world, &[row], true);
    }
}

#[when("I align with Continuity Curvature")]
fn when_align_curvature_locked(world: &mut BddWorld) {
    // The two locks are at the end of the panel, and the picks are at its start.
    reveal(world, PICKS);
    pick_two_patches(world);
    set_open_choice(world, "Continuity", "G2");
    click_ui_widget(world, "OK");
}

const REFITTED: [&str; 3] = ["RefitP1", "RefitP2", "RefitP3"];
const SCAN: &str = "ScanMesh";
/// Height in cm of the mesh over the flat patches.
const SCAN_CM: f64 = 0.3;

/// The mesh of a level surface that is above all three patches.
fn add_scan(world: &mut BddWorld) {
    let row = |y: f64| [-1.0, 17.0, 35.0].map(|x| [x, y, SCAN_CM]);
    let args = json!({ "uCurves": [row(-1.0), row(5.0), row(11.0)] });
    add_named_feature(world, "networkSurface", args, "ScanSource");
    let args = json!({ "surface": face_key(world, "ScanSource"), "operation": "convert" });
    add_named_feature(world, "editMesh", args, SCAN);
}

#[given("three patches near a scanned mesh")]
fn given_three_patches_near_mesh(world: &mut BddWorld) {
    for (index, name) in REFITTED.into_iter().enumerate() {
        let start = 12.0 * index as f64;
        add_flat_patch(world, name, [start, start + 10.0], [0.0, 10.0]);
    }
    add_scan(world);
}

#[when("I refit them to the mesh")]
fn when_refit_three_patches(world: &mut BddWorld) {
    begin(world, REFIT);
    for index in 0..3 {
        // The mesh covers the middle of the patches, thus the pick is at their sides.
        pick_edge_near(world, "Surfaces", [12.0 * index as f64 + 5.0, 0.0, 0.0]);
    }
    pick_at(world, "Mesh", [5.0, 10.5, SCAN_CM]);
    accept(world);
}

/// The mesh is level, thus a patch that is on it has the height of the mesh.
#[then("each patch keeps its degree and spans and moves closer to the mesh")]
fn then_refit_keeps_structure_closer(world: &mut BddWorld) {
    for name in REFITTED {
        let shape = (edge_degree(world, name, 0), edge_spans(world, name, 0));
        assert_eq!(shape, (2, 1), "degree and spans of {name:?}");
        let height = surface_at(world, name, [0.5, 0.5]).0[2];
        assert!(
            (height - SCAN_CM).abs() < SCAN_CM,
            "{name:?} is at {height} cm"
        );
    }
}

#[given("a degree-2 surface and Minimum Degree 3")]
fn given_deg2_surface_min_deg3(world: &mut BddWorld) {
    add_flat_patch(world, "Deg2Patch", [0.0, 10.0], [0.0, 10.0]);
    add_scan(world);
    assert_edge_shape(world, "Deg2Patch", 2, 1);
    begin(world, REFIT);
    fill_field(world, "Minimum Degree", "3");
}

#[when("I refit it to a mesh")]
fn when_refit_single_to_mesh(world: &mut BddWorld) {
    pick_edge_near(world, "Surfaces", [5.0, 0.0, 0.0]);
    pick_at(world, "Mesh", [5.0, 10.5, SCAN_CM]);
    accept(world);
}

#[then("the surface becomes degree 3 with its original span count")]
fn then_surface_deg3_same_spans(world: &mut BddWorld) {
    assert_edge_shape(world, "Deg2Patch", 3, 1);
    let (gap, _) = nearest_on_surface(world, "Deg2Patch", &[[5.0, 5.0, SCAN_CM]]);
    assert!(
        gap < SCAN_CM,
        "expected the surface nearer to the mesh, got {gap} cm"
    );
}
