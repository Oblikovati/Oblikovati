// SPDX-License-Identifier: GPL-2.0-only
//! Reusable 2D sketch and plane builders for `vertical_slice_completeness`.

use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane, SketchPlaneOptions};
use serde_json::json;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_ENTITY_ID: AtomicU64 = AtomicU64::new(100);

fn alloc_id() -> u64 {
    NEXT_ENTITY_ID.fetch_add(1, Ordering::Relaxed)
}

pub(crate) fn xy_plane(z: f64) -> SketchPlane {
    SketchPlane::new(
        [0.0, 0.0, z],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        SketchPlaneOptions::default(),
    )
    .unwrap()
}

pub(crate) fn xz_plane() -> SketchPlane {
    SketchPlane::new(
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 0.0, 1.0],
        SketchPlaneOptions::default(),
    )
    .unwrap()
}

pub(crate) fn rect_sketch_2d(x0: f64, y0: f64, w: f64, h: f64) -> Sketch2D {
    let (p1, p2, p3, p4) = (alloc_id(), alloc_id(), alloc_id(), alloc_id());
    let (l1, l2, l3, l4) = (alloc_id(), alloc_id(), alloc_id(), alloc_id());
    let raw = json!({
        "version": 5,
        "points": [
            {"id": p1, "position": [x0, y0]},
            {"id": p2, "position": [x0 + w, y0]},
            {"id": p3, "position": [x0 + w, y0 + h]},
            {"id": p4, "position": [x0, y0 + h]}
        ],
        "lines": [
            {"id": l1, "endpoints": [p1, p2]},
            {"id": l2, "endpoints": [p2, p3]},
            {"id": l3, "endpoints": [p3, p4]},
            {"id": l4, "endpoints": [p4, p1]}
        ],
        "circles": [], "arcs": [], "constraints": [],
        "entity_order": [p1, p2, p3, p4, l1, l2, l3, l4],
        "construction_curves": [], "centerlines": [], "dimension_placements": []
    });
    Sketch2D::from_recipe(&serde_json::from_value(raw).unwrap()).unwrap()
}

pub(crate) fn line_sketch_2d(start: [f64; 2], end: [f64; 2]) -> Sketch2D {
    let (p1, p2, line) = (alloc_id(), alloc_id(), alloc_id());
    let mut sketch = Sketch2D::default();
    sketch.add_point(SketchEntityId(p1), start).unwrap();
    sketch.add_point(SketchEntityId(p2), end).unwrap();
    let ends = [SketchEntityId(p1), SketchEntityId(p2)];
    sketch.add_line(SketchEntityId(line), ends).unwrap();
    sketch
}

pub(crate) fn revolve_sketch_2d() -> (Sketch2D, u64) {
    let (p1, p2, p3, p4, p5, p6) = (
        alloc_id(),
        alloc_id(),
        alloc_id(),
        alloc_id(),
        alloc_id(),
        alloc_id(),
    );
    let (l1, l2, l3, l4, l5) = (alloc_id(), alloc_id(), alloc_id(), alloc_id(), alloc_id());
    let raw = json!({
        "version": 5,
        "points": [
            {"id": p1, "position": [2.0, 0.0]}, {"id": p2, "position": [4.0, 0.0]},
            {"id": p3, "position": [4.0, 2.0]}, {"id": p4, "position": [2.0, 2.0]},
            {"id": p5, "position": [0.0, 0.0]}, {"id": p6, "position": [0.0, 4.0]}
        ],
        "lines": [
            {"id": l1, "endpoints": [p1, p2]}, {"id": l2, "endpoints": [p2, p3]},
            {"id": l3, "endpoints": [p3, p4]}, {"id": l4, "endpoints": [p4, p1]},
            {"id": l5, "endpoints": [p5, p6]}
        ],
        "circles": [], "arcs": [], "constraints": [],
        "entity_order": [p1, p2, p3, p4, p5, p6, l1, l2, l3, l4, l5],
        "construction_curves": [l5], "centerlines": [l5], "dimension_placements": []
    });
    (
        Sketch2D::from_recipe(&serde_json::from_value(raw).unwrap()).unwrap(),
        l5,
    )
}

pub(crate) fn sweep_path_sketch_2d() -> Sketch2D {
    let (p1, p2, l1) = (alloc_id(), alloc_id(), alloc_id());
    let raw = json!({
        "version": 5,
        "points": [{"id": p1, "position": [0.0, 0.0]}, {"id": p2, "position": [0.0, 5.0]}],
        "lines": [{"id": l1, "endpoints": [p1, p2]}],
        "circles": [], "arcs": [], "constraints": [],
        "entity_order": [p1, p2, l1],
        "construction_curves": [], "centerlines": [], "dimension_placements": []
    });
    Sketch2D::from_recipe(&serde_json::from_value(raw).unwrap()).unwrap()
}

pub(crate) fn circle_sketch_2d(radius: f64) -> (Sketch2D, u64) {
    let (p1, c1) = (alloc_id(), alloc_id());
    let raw = json!({
        "version": 5,
        "points": [{"id": p1, "position": [0.0, 0.0]}],
        "lines": [],
        "circles": [{"id": c1, "center": p1, "radius": radius}],
        "arcs": [], "constraints": [],
        "entity_order": [p1, c1],
        "construction_curves": [], "centerlines": [], "dimension_placements": []
    });
    (
        Sketch2D::from_recipe(&serde_json::from_value(raw).unwrap()).unwrap(),
        c1,
    )
}

pub(crate) fn default_policy() -> oblikovati_part::PrismResolutionPolicy {
    oblikovati_part::PrismResolutionPolicy::ModelRelative {
        reference: oblikovati_part::PrismResolution {
            version: 1,
            weld: 1.0e-4,
            sew: 1.0e-4,
            angular: 1.0e-4,
            display_chordal: 1.0e-2,
            display_angular: 0.25,
            maximum_tolerance: 1.0e-2,
        },
        reference_size: 10.0,
        minimum_size: 1.0e-2,
    }
}
