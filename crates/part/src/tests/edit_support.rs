// SPDX-License-Identifier: GPL-2.0-only
//! Sketch and document fixtures of the feature-edit suites, on the types internal to the crate.

use crate::{PartDocument, SketchDirectedCurve, SketchPrismSelection};
use oblikovati_foundation::DocumentId;
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane, SketchPlaneOptions};
use serde_json::json;
use std::sync::atomic::{AtomicU64, Ordering};

static NEXT_ENTITY_ID: AtomicU64 = AtomicU64::new(100);

fn alloc_id() -> u64 {
    NEXT_ENTITY_ID.fetch_add(1, Ordering::Relaxed)
}

/// Construct a fresh `PartDocument` with a valid non-zero `DocumentId`.
pub(super) fn part_doc(raw_id: u64, name: &str) -> PartDocument {
    PartDocument::new(DocumentId::new(raw_id).unwrap(), name)
}

/// XY plane offset by `z`.
pub(super) fn xy_at_z(z: f64) -> SketchPlane {
    SketchPlane::new(
        [0.0, 0.0, z],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        SketchPlaneOptions::default(),
    )
    .unwrap()
}

/// Build a closed rectangular `Sketch2D` from `(x0, y0)` to `(x0 + w, y0 + h)` plus its selection.
pub(super) fn rect_sketch(x0: f64, y0: f64, w: f64, h: f64) -> (Sketch2D, SketchPrismSelection) {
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
    let sketch = Sketch2D::from_recipe(&recipe).unwrap();
    let selection = SketchPrismSelection {
        outer: [l1, l2, l3, l4]
            .into_iter()
            .map(|id| SketchDirectedCurve {
                curve: SketchEntityId(id),
                reversed: false,
            })
            .collect(),
        holes: Vec::new(),
    };
    (sketch, selection)
}
