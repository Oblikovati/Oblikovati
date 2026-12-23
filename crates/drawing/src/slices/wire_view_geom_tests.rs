// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `wire_view_geom`, real angular/arc-length dimensions, and markup annotations.

use crate::{
    codec::SavedDrawingLine,
    model::{
        DrawingAnnotationDefinition, DrawingDocument, DrawingViewSketchEntity,
        DrawingViewSketchSpec,
    },
    projection::SheetCurve,
    slices::{
        DrawingCommandSlice,
        wire_view_geom::{
            ViewArc, ViewGeometry, ViewSegment, append_curve, resolve_key_index, unique_arcs,
            view_centroid_mm,
        },
    },
};
use oblikovati_api::wire::{
    METHOD_DRAWING_ANNOTATIONS_ADD_CHAMFER_NOTE, METHOD_DRAWING_ANNOTATIONS_ADD_CO_G,
    METHOD_DRAWING_DIMENSIONS_ADD_ANGULAR, METHOD_DRAWING_VIEWS_ADD_DRAFT,
};
use oblikovati_foundation::PlanarCurve;
use serde_json::{Value, json};
use std::f64::consts::{FRAC_PI_2, PI, TAU};

fn dispatch(doc: &mut DrawingDocument, method: &str, payload: Value) -> Value {
    let reply = DrawingCommandSlice::dispatch_wire(doc, None, method, &payload.to_string())
        .unwrap_or_else(|e| panic!("{method} failed: {e}"));
    serde_json::from_str(&reply).expect("decode reply")
}

#[test]
fn arc_centroid_and_weighted_view_centroid_match_exact_geometry() {
    let seg_a = ViewSegment {
        start: [0.0, 0.0],
        end: [10.0, 0.0],
        hidden: false,
    };
    let seg_b = ViewSegment {
        start: [10.0, 0.0],
        end: [10.0, 30.0],
        hidden: false,
    };
    let geom = ViewGeometry {
        segments: vec![seg_a, seg_b],
        arcs: Vec::new(),
        polylines: Vec::new(),
        ..ViewGeometry::default()
    };
    let c = view_centroid_mm(&geom, [0.0, 0.0]);
    assert!((c[0] - 8.75).abs() < 1e-9);
    assert!((c[1] - 11.25).abs() < 1e-9);

    let arc = ViewArc {
        center_mm: [0.0, 0.0],
        radius_mm: 10.0,
        start_angle_rad: 0.0,
        sweep_rad: FRAC_PI_2,
        is_full_circle: false,
        ccw: true,
        hidden: false,
    };
    let ac = arc.centroid_mm();
    let expected = 20.0 / PI;
    assert!((ac[0] - expected).abs() < 1e-6);
    assert!((ac[1] - expected).abs() < 1e-6);
}

#[test]
fn unique_arcs_deduplicates_coincident_projections_and_keeps_distinct_holes() {
    let a1 = ViewArc {
        center_mm: [10.0, 20.0],
        radius_mm: 5.0,
        start_angle_rad: 0.0,
        sweep_rad: TAU,
        is_full_circle: true,
        ccw: true,
        hidden: false,
    };
    let a1_dup = ViewArc {
        center_mm: [10.002, 19.999],
        radius_mm: 5.001,
        ..a1
    };
    let a2 = ViewArc {
        center_mm: [30.0, 20.0],
        radius_mm: 5.0,
        ..a1
    };
    let geom = ViewGeometry {
        segments: Vec::new(),
        arcs: vec![a1, a1_dup, a2],
        polylines: vec![SavedDrawingLine {
            points: vec![[0.0, 0.0], [1.0, 1.0]],
            hidden: false,
        }],
        ..ViewGeometry::default()
    };
    assert_eq!(unique_arcs(&geom).len(), 2);
}

#[test]
fn resolve_key_index_handles_one_based_and_zero_based_keys() {
    assert_eq!(resolve_key_index("e1", 4), Some(0));
    assert_eq!(resolve_key_index("e2", 4), Some(1));
    assert_eq!(resolve_key_index("0", 4), Some(0));
    assert_eq!(resolve_key_index("e5", 4), None);
    assert_eq!(resolve_key_index("4", 4), None);
    assert_eq!(resolve_key_index("unknown", 4), None);
    assert_eq!(resolve_key_index("edge", 0), None);
}

#[test]
fn angular_dimension_chamfer_note_and_cog_use_real_view_sketch_geometry() {
    let mut doc = DrawingDocument::new();
    dispatch(
        &mut doc,
        METHOD_DRAWING_VIEWS_ADD_DRAFT,
        json!({ "name": "V1", "centerXmm": 100.0, "centerYmm": 100.0, "widthMm": 50.0, "heightMm": 50.0 }),
    );
    doc.add_view_sketch(
        0,
        "V1",
        DrawingViewSketchSpec {
            name: "Bevel".into(),
            entities: vec![
                DrawingViewSketchEntity::Line {
                    start_mm: [0.0, 0.0],
                    end_mm: [10.0, 10.0],
                },
                DrawingViewSketchEntity::Line {
                    start_mm: [0.0, 0.0],
                    end_mm: [10.0, 0.0],
                },
                DrawingViewSketchEntity::Circle {
                    center_mm: [15.0, 10.0],
                    radius_mm: 6.0,
                },
            ],
        },
    )
    .expect("add bevel sketch");

    // Real 45° angular dimension between the diagonal and horizontal sketch edges.
    let ang = dispatch(
        &mut doc,
        METHOD_DRAWING_DIMENSIONS_ADD_ANGULAR,
        json!({ "name": "A45", "viewName": "V1", "x1": 105.0, "y1": 105.0, "x2": 105.0, "y2": 100.0 }),
    );
    assert!((ang["dimension"]["valueDeg"].as_f64().unwrap() - 45.0).abs() < 1e-6);

    // Real chamfer note between edge 5 (diagonal len 10*sqrt(2)) and edge 6 (horizontal len 10).
    let ch = dispatch(
        &mut doc,
        METHOD_DRAWING_ANNOTATIONS_ADD_CHAMFER_NOTE,
        json!({ "viewName": "V1", "edgeA": "e5", "edgeB": "e6" }),
    );
    assert_eq!(ch["annotation"]["tag"], "10.00 x 45.0°");

    // Real CoG shifts away from view center (100, 100) toward the offset circle and lines.
    dispatch(
        &mut doc,
        METHOD_DRAWING_ANNOTATIONS_ADD_CO_G,
        json!({ "name": "CG1", "viewName": "V1" }),
    );
    let cog_pos = doc.sheets()[0]
        .annotations
        .iter()
        .find_map(|a| match a {
            DrawingAnnotationDefinition::Markup(m) if m.name == "CG1" => Some(m.position_mm),
            _ => None,
        })
        .expect("CG1 stored");
    assert!(cog_pos[0] > 101.0 && cog_pos[1] > 100.5, "got {cog_pos:?}");
}

/// An ellipse that is 0.5 percent flat is in the old fit tolerance of an arc (#4397).
#[test]
fn a_nearly_round_ellipse_is_not_an_arc_and_a_circle_is_exact() {
    let mut geom = ViewGeometry::default();
    for (v, sweep) in [(9.95, TAU), (10.0, TAU), (10.0, -FRAC_PI_2)] {
        let curve = PlanarCurve::from_conic([5.0, 6.0], [10.0, 0.0], [0.0, v], [0.0, sweep], 1e-6);
        append_curve(
            SheetCurve {
                curve,
                hidden: false,
            },
            &mut geom,
        );
    }
    assert_eq!((geom.arcs.len(), geom.polylines.len()), (2, 1));
    let [full, quarter] = geom.arcs[..] else {
        unreachable!()
    };
    assert!(full.is_full_circle && full.radius_mm == 10.0 && full.center_mm == [5.0, 6.0]);
    assert!(!quarter.is_full_circle && (quarter.sweep_rad - FRAC_PI_2).abs() < 1e-12);
}
