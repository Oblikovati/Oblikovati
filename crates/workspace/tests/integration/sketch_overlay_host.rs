// SPDX-License-Identifier: GPL-2.0-only
//! Sketch strokes of the display snapshot, checked in model space (#4308).

use super::{host_caller::call, seq_guids::SeqGuids};
use oblikovati_api::{client::Caller, wire::*};
use oblikovati_command_core::{
    SketchLineStyle, SketchOverlayPalette, SketchRenderBatch, SketchRenderPrimitive,
};
use oblikovati_storage::MemoryDocumentFiles;
use oblikovati_workspace::{Workspace, WorkspaceHost};
use serde_json::json;

const DEFLECTION: f64 = 0.001;

/// Build a part with `author` and sample its sketches.
fn strokes(author: impl FnOnce(&dyn Caller)) -> SketchRenderBatch {
    let mut ws = Workspace::new(MemoryDocumentFiles::default());
    let mut guids = SeqGuids::default();
    let host = WorkspaceHost::new(&mut ws, &mut guids, "0.1.0");
    call(
        &host,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "P"}),
    );
    author(&host);
    let snapshot = ws.active_display_snapshot().unwrap().unwrap();
    let sampler = snapshot.sketches.expect("a part has a sketch sampler");
    let palette = SketchOverlayPalette::dark_default();
    sampler.sample(DEFLECTION, &palette).unwrap()
}

fn sketch_on(host: &dyn Caller, plane: &str) -> i64 {
    let created = call(host, METHOD_SKETCH_CREATE, json!({"plane": plane}));
    created["sketchIndex"].as_i64().unwrap()
}

fn add_line(host: &dyn Caller, sketch: i64, points: [[f64; 2]; 2], construction: bool) {
    let args = json!({
        "sketchIndex": sketch, "kind": "line", "points": points, "construction": construction
    });
    call(host, METHOD_SKETCH_ADD_ENTITY, args);
}

/// The model points of each curve, without the point markers.
fn curves(batch: &SketchRenderBatch) -> Vec<Vec<[f64; 3]>> {
    let primitives = batch.items.iter().map(|item| &item.primitive);
    let curves = primitives.filter(|item| {
        matches!(
            item,
            SketchRenderPrimitive::Paths2D { .. } | SketchRenderPrimitive::Paths3D { .. }
        )
    });
    curves.map(SketchRenderPrimitive::model_points).collect()
}

#[test]
fn a_planar_sketch_is_drawn_on_its_plane_in_centimetres() {
    let batch = strokes(|host| {
        let sketch = sketch_on(host, "xz");
        add_line(host, sketch, [[0.0, 0.0], [3.0, 2.0]], false);
    });
    assert!(batch.declines.is_empty(), "{:?}", batch.declines);
    let curves = curves(&batch);
    assert_eq!(curves.len(), 1);
    let end = curves[0].last().unwrap();
    assert!(
        (end[0].abs() - 3.0).abs() < 1e-9 && end[1].abs() < 1e-9,
        "{end:?}"
    );
    assert!((end[2].abs() - 2.0).abs() < 1e-9, "{end:?}");
}

#[test]
fn a_construction_line_has_its_own_colour_and_dashes() {
    let batch = strokes(|host| {
        let sketch = sketch_on(host, "xy");
        add_line(host, sketch, [[0.0, 0.0], [3.0, 0.0]], true);
    });
    let expected = SketchOverlayPalette::dark_default().construction;
    let styles = batch.items.iter().filter_map(|item| match &item.primitive {
        SketchRenderPrimitive::Paths2D {
            color, line_style, ..
        } => Some((color, *line_style)),
        _ => None,
    });
    let styles: Vec<_> = styles.collect();
    assert_eq!(styles, [(&expected, SketchLineStyle::Dash)]);
}

#[test]
fn a_hidden_sketch_has_no_strokes() {
    let batch = strokes(|host| {
        let sketch = sketch_on(host, "xy");
        add_line(host, sketch, [[0.0, 0.0], [3.0, 0.0]], false);
        let hide = json!({"sketchIndex": sketch, "property": "visible", "value": "false"});
        call(host, METHOD_SKETCH_SET_PROPERTY, hide);
    });
    assert_eq!(batch, SketchRenderBatch::default());
}

#[test]
fn a_sketch_around_a_cylinder_is_drawn_on_the_cylinder() {
    let batch = strokes(|host| {
        let (face, ..) = super::wrapped_cylinder_host::create_cylinder_part(host);
        let sketch = sketch_on(host, &format!("wrapped:{face}@0.0"));
        add_line(host, sketch, [[0.0, 5.0], [10.0, 5.0]], false);
    });
    assert!(batch.declines.is_empty(), "{:?}", batch.declines);
    let curves = curves(&batch);
    let wrapped = curves.last().unwrap();
    assert!(wrapped.len() > 2, "a wrapped line is an arc: {wrapped:?}");
    for [x, y, z] in wrapped {
        assert!(
            (x.hypot(*y) - 10.0).abs() < 0.02 && (z - 5.0).abs() < 1e-6,
            "{x} {y} {z}"
        );
    }
}

#[test]
fn a_3d_circle_stays_within_the_chord_distance() {
    let batch = strokes(|host| {
        call(host, METHOD_SKETCH3_D_CREATE, json!({"name": "Route"}));
        let line = json!({"sketchIndex": 0, "kind": "line", "points": [[0, 0, 0], [1, 2, 3]]});
        call(host, METHOD_SKETCH3_D_ADD_ENTITY, line);
        let circle = json!({
            "sketchIndex": 0, "kind": "circle", "points": [[0, 0, 0]], "radius": "20 mm", "plane": "xy"
        });
        call(host, METHOD_SKETCH3_D_ADD_ENTITY, circle);
    });
    let curves = curves(&batch);
    assert_eq!(curves[0], [[0.0; 3], [1.0, 2.0, 3.0]]);
    for pair in curves[1].windows(2) {
        let middle = [0, 1].map(|axis| (pair[0][axis] + pair[1][axis]) / 2.0);
        assert!(2.0 - middle[0].hypot(middle[1]) <= DEFLECTION, "{pair:?}");
    }
}

#[test]
fn an_arc_follows_the_direction_of_the_request() {
    for ccw in [true, false] {
        let batch = strokes(|host| {
            let sketch = sketch_on(host, "xy");
            let arc = json!({
                "sketchIndex": sketch, "kind": "arc", "ccw": ccw,
                "points": [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0]]
            });
            call(host, METHOD_SKETCH_ADD_ENTITY, arc);
        });
        // From +X to +Y, only the clockwise arc goes through the third quadrant.
        let arc = &curves(&batch)[0];
        let far_side = arc.iter().any(|[x, y, _]| *x < -0.1 && *y < -0.1);
        assert_eq!(far_side, !ccw, "{arc:?}");
    }
}
