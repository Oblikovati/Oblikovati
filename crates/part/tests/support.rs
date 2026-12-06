// SPDX-License-Identifier: GPL-2.0-only
//! Reusable sketch & part fixture builders for `oblikovati-part` integration tests.

use oblikovati_sketch::{Sketch2D, SketchPlane, SketchPlaneOptions};
use serde_json::json;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_ENTITY_ID: AtomicU64 = AtomicU64::new(1);

fn alloc_id() -> u64 {
    NEXT_ENTITY_ID.fetch_add(1, Ordering::Relaxed)
}

/// Build a closed rectangular `Sketch2D` from `(x0, y0)` to `(x0 + w, y0 + h)`.
pub fn rect_sketch(x0: f64, y0: f64, w: f64, h: f64) -> Sketch2D {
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
        "circles": [],
        "arcs": [],
        "constraints": [],
        "entity_order": [p1, p2, p3, p4, l1, l2, l3, l4],
        "construction_curves": [],
        "centerlines": [],
        "dimension_placements": []
    });
    let recipe = serde_json::from_value(raw).unwrap();
    Sketch2D::from_recipe(&recipe).unwrap()
}

/// Build a closed circular `Sketch2D` centered at `(cx, cy)` with radius `r`.
pub fn circle_sketch(cx: f64, cy: f64, r: f64) -> Sketch2D {
    let (p1, c1) = (alloc_id(), alloc_id());
    let raw = json!({
        "version": 5,
        "points": [{"id": p1, "position": [cx, cy]}],
        "lines": [],
        "circles": [{"id": c1, "center": p1, "radius": r}],
        "arcs": [],
        "constraints": [],
        "entity_order": [p1, c1],
        "construction_curves": [],
        "centerlines": [],
        "dimension_placements": []
    });
    let recipe = serde_json::from_value(raw).unwrap();
    Sketch2D::from_recipe(&recipe).unwrap()
}

/// XY plane offset by `z`.
pub fn xy_at_z(z: f64) -> SketchPlane {
    SketchPlane::new(
        [0.0, 0.0, z],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        SketchPlaneOptions::default(),
    )
    .unwrap()
}
