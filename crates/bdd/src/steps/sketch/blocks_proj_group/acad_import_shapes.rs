// SPDX-License-Identifier: GPL-2.0-only
//! Live checks for the `acad-import` feature: import `a.dxf` through `importDXF`, find the
//! 20 x 10 mm rectangle and 3 mm circle the fixture holds, and report missing import UI as a
//! named gap instead of a passing stand-in (PR #4374 review).

use super::ops;
use crate::world::BddWorld;
use oblikovati_api::wire::{ImportDXFArgs, SketchArgs, SketchCoordinateFrameArgs};

pub(super) const ACAD_DXF: &str = "fixtures/cad/acad-import/drw/a.dxf";

// tol:spatial wire lengths are cm; 1e-6 cm absorbs DXF text round-trip and solver round-off.
const LEN_TOL_CM: f64 = 1e-6;
// tol:angular |cos| bound for "at 90 degrees" between rectangle edges.
const RIGHT_ANGLE_COS_TOL: f64 = 1e-9;

/// The fixture's rectangle (edge lengths, cm) and circle (center, radius, cm) when present.
#[derive(Debug, Default)]
pub(super) struct ImportedShapes {
    pub rectangle: Option<[f64; 2]>,
    pub circle: Option<([f64; 2], f64)>,
}

/// Fail a step that needs the native drawing-import dialog or command, which does not exist.
pub(super) fn import_ui_gap(step: &str) -> ! {
    panic!(
        "{step:?}: no native AutoCAD drawing-import command or options dialog exists; \
         importDXF takes only a path and plane (PR #4374 acad-import issue)"
    )
}

/// Assert the pinned DXF holds line records and one circle of radius 3 (drawing units).
pub(super) fn verify_dxf_fixture(world: &mut BddWorld) {
    let path = world
        .copy_pinned_fixture(ACAD_DXF)
        .expect("copy pinned DXF");
    let text = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {path:?}: {e}"));
    let pairs: Vec<&str> = text.lines().map(str::trim).collect();
    let has_lines = pairs.iter().any(|l| matches!(*l, "LINE" | "LWPOLYLINE"));
    let radii: Vec<&str> = pairs
        .windows(2)
        .filter(|w| w[0] == "40")
        .map(|w| w[1])
        .collect();
    assert!(has_lines, "{path:?}: expected LINE or LWPOLYLINE records");
    assert!(
        radii
            .iter()
            .any(|r| r.parse::<f64>().is_ok_and(|v| (v - 3.0).abs() < LEN_TOL_CM)),
        "{path:?}: expected a radius-3 CIRCLE, found radius groups {radii:?}"
    );
}

/// Import the pinned DXF through `importDXF` onto the active sketch's plane.
pub(super) fn import_fixture_dxf(world: &mut BddWorld) {
    let idx = ops::ensure_active_sketch(world);
    let path = world
        .copy_pinned_fixture(ACAD_DXF)
        .expect("copy pinned DXF");
    let plane = active_sketch_plane(world, idx);
    let reply = world
        .client()
        .expect("wire client")
        .import_dxf(&ImportDXFArgs {
            path: path.to_string_lossy().into_owned(),
            plane,
        })
        .unwrap_or_else(|e| panic!("importDXF({path:?}) failed: {e}"));
    assert!(
        reply.entity_count > 0,
        "importDXF({path:?}) added no entities"
    );
    ops::sync_sketch_metrics(world, idx);
}

fn active_sketch_plane(world: &BddWorld, sketch_index: i64) -> String {
    world
        .client()
        .expect("wire client")
        .sketch()
        .get(&SketchArgs { sketch_index })
        .expect("sketch.get")
        .plane
}

/// Locate the imported rectangle and circle in the active sketch.
pub(super) fn find_imported_shapes(world: &BddWorld) -> ImportedShapes {
    let entities = ops::active_sketch_entities(world);
    let circle = entities
        .iter()
        .filter(|e| e.kind == "circle" && (e.radius - 0.3).abs() < LEN_TOL_CM)
        .find_map(|e| ops::entity_points_cm(e).first().map(|c| (*c, e.radius)));
    let lines: Vec<[[f64; 2]; 2]> = entities
        .iter()
        .filter(|e| e.kind == "line")
        .filter_map(|e| match ops::entity_points_cm(e).as_slice() {
            [a, b] => Some([*a, *b]),
            _ => None,
        })
        .collect();
    ImportedShapes {
        rectangle: find_rectangle_corner(&lines),
        circle,
    }
}

/// A 2.0 cm and a 1.0 cm line that share an endpoint at a right angle.
fn find_rectangle_corner(lines: &[[[f64; 2]; 2]]) -> Option<[f64; 2]> {
    let long = lines
        .iter()
        .filter(|l| (length(l) - 2.0).abs() < LEN_TOL_CM);
    long.flat_map(|a| lines.iter().map(move |b| (a, b)))
        .find(|(a, b)| (length(b) - 1.0).abs() < LEN_TOL_CM && right_angle_corner(a, b))
        .map(|(a, b)| [length(a), length(b)])
}

fn length(l: &[[f64; 2]; 2]) -> f64 {
    ops::distance(l[0], l[1])
}

fn right_angle_corner(a: &[[f64; 2]; 2], b: &[[f64; 2]; 2]) -> bool {
    let shares = a
        .iter()
        .any(|p| b.iter().any(|q| ops::distance(*p, *q) < LEN_TOL_CM));
    let (da, db) = (sub(a[1], a[0]), sub(b[1], b[0]));
    let cos = (da[0] * db[0] + da[1] * db[1]) / (length(a) * length(b));
    shares && cos.abs() < RIGHT_ANGLE_COS_TOL
}

fn sub(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [a[0] - b[0], a[1] - b[1]]
}

pub(super) fn assert_shapes_present(world: &BddWorld) {
    let shapes = find_imported_shapes(world);
    assert!(
        shapes.rectangle.is_some() && shapes.circle.is_some(),
        "expected the imported 20 x 10 mm rectangle and 3 mm circle, found {shapes:?}"
    );
}

pub(super) fn assert_shapes_absent(world: &BddWorld) {
    let shapes = find_imported_shapes(world);
    assert!(
        shapes.rectangle.is_none() && shapes.circle.is_none(),
        "expected no imported rectangle or circle, found {shapes:?}"
    );
}

/// Assert the imported circle center maps to `global_mm` through the sketch frame.
pub(super) fn assert_circle_center_global_mm(world: &BddWorld, global_mm: [f64; 3]) {
    let (center, _) = find_imported_shapes(world)
        .circle
        .unwrap_or_else(|| panic!("expected the imported 3 mm circle"));
    let (o, x, y) = sketch_frame_basis(world, ops::active_sketch_index(world));
    let world_mm = [0, 1, 2].map(|i| (o[i] + center[0] * x[i] + center[1] * y[i]) * 10.0);
    let gap = (0..3)
        .map(|i| (world_mm[i] - global_mm[i]).abs())
        .fold(0.0, f64::max);
    assert!(
        gap.is_finite() && gap < LEN_TOL_CM * 10.0,
        "circle center {world_mm:?} mm: expected {global_mm:?} mm"
    );
}

fn sketch_frame_basis(world: &BddWorld, sketch_index: i64) -> ([f64; 3], [f64; 3], [f64; 3]) {
    let frame = world
        .client()
        .expect("wire client")
        .sketch()
        .coordinate_frame(&SketchCoordinateFrameArgs { sketch_index })
        .expect("sketch.coordinateFrame");
    (
        require_vec3("frame.origin", frame.origin),
        require_vec3("frame.x_axis", frame.x_axis),
        require_vec3("frame.y_axis", frame.y_axis),
    )
}

fn require_vec3(label: &str, raw: Option<Vec<f64>>) -> [f64; 3] {
    let values =
        raw.unwrap_or_else(|| panic!("{label}: expected 3 finite frame components, got None"));
    assert!(
        values.len() == 3 && values.iter().all(|v| v.is_finite()),
        "{label} {values:?}: expected 3 finite frame components"
    );
    [values[0], values[1], values[2]]
}
