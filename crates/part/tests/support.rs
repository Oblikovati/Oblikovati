// SPDX-License-Identifier: GPL-2.0-only
//! Reusable sketch, selection, and document fixtures for `oblikovati-part` integration tests.

use oblikovati_foundation::DocumentId;
use oblikovati_part::{
    PartDocument, PrismMeshOptions, PrismResolution, PrismResolutionPolicy, SketchDirectedCurve,
    SketchPrismSelection,
};
use oblikovati_sketch::{Sketch2D, SketchEntityId, SketchPlane, SketchPlaneOptions};
use serde_json::json;
use std::sync::atomic::{AtomicU64, Ordering};

pub const VOLUME_TOL: f64 = 1.0e-3;
pub const AREA_TOL: f64 = 1.0e-3;
pub const PICK_TOL: f64 = 1.0e-2;
pub const COORD_TOL: f64 = 1.0e-4;

static NEXT_ENTITY_ID: AtomicU64 = AtomicU64::new(100);

fn alloc_id() -> u64 {
    NEXT_ENTITY_ID.fetch_add(1, Ordering::Relaxed)
}

/// Construct a fresh `PartDocument` with a valid non-zero `DocumentId`.
pub fn part_doc(raw_id: u64, name: &str) -> PartDocument {
    PartDocument::new(DocumentId::new(raw_id).unwrap(), name)
}

/// Default certified Martensite resolution policy matching `PartEvaluationService::default()`.
pub fn default_policy() -> PrismResolutionPolicy {
    PrismResolutionPolicy::ModelRelative {
        reference: PrismResolution {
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

/// Standard tessellation options for viewport mesh verification.
pub fn default_mesh_options() -> PrismMeshOptions {
    PrismMeshOptions {
        chord_error: 0.05,
        angular_error: 0.35,
    }
}

/// Top-down XY projection frame for HLR drawing verification.
pub fn xy_projection_frame() -> oblikovati_part::DrawingProjectionFrame {
    oblikovati_part::DrawingProjectionFrame {
        origin: [0.0, 0.0, 0.0],
        normal: [0.0, 0.0, 1.0],
        x_direction: [1.0, 0.0, 0.0],
    }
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

/// Build a closed rectangular `Sketch2D` from `(x0, y0)` to `(x0 + w, y0 + h)` plus its selection.
pub fn rect_sketch(x0: f64, y0: f64, w: f64, h: f64) -> (Sketch2D, SketchPrismSelection) {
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

/// Build a fully constrained parametric rectangle whose width and height are driven by parameter IDs.
pub fn parametric_rect_sketch(
    w_init: f64,
    h_init: f64,
    width_param: u64,
    height_param: u64,
) -> (Sketch2D, SketchPrismSelection) {
    let (p1, p2, p3, p4) = (alloc_id(), alloc_id(), alloc_id(), alloc_id());
    let (l1, l2, l3, l4) = (alloc_id(), alloc_id(), alloc_id(), alloc_id());
    let (c1, c2, c3, c4, c5, c6, c7) = (
        alloc_id(),
        alloc_id(),
        alloc_id(),
        alloc_id(),
        alloc_id(),
        alloc_id(),
        alloc_id(),
    );
    let raw = json!({
        "version": 5,
        "points": [
            {"id": p1, "position": [0.0, 0.0]},
            {"id": p2, "position": [w_init, 0.0]},
            {"id": p3, "position": [w_init, h_init]},
            {"id": p4, "position": [0.0, h_init]}
        ],
        "lines": [
            {"id": l1, "endpoints": [p1, p2]},
            {"id": l2, "endpoints": [p2, p3]},
            {"id": l3, "endpoints": [p3, p4]},
            {"id": l4, "endpoints": [p4, p1]}
        ],
        "circles": [],
        "arcs": [],
        "constraints": [
            {"id": c1, "relation": {"fix": {"point": p1, "position": [0.0, 0.0]}}},
            {"id": c2, "relation": {"line_horizontal": {"line": l1}}},
            {"id": c3, "relation": {"line_horizontal": {"line": l3}}},
            {"id": c4, "relation": {"line_vertical": {"line": l2}}},
            {"id": c5, "relation": {"line_vertical": {"line": l4}}},
            {"id": c6, "relation": {"distance": {"points": [p1, p2], "parameter": width_param, "measure": "aligned"}}},
            {"id": c7, "relation": {"distance": {"points": [p1, p4], "parameter": height_param, "measure": "aligned"}}}
        ],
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

/// Build a single sketch containing three disjoint rectangles for multi-body extrusion tests.
pub fn three_disjoint_rects_sketch() -> (Sketch2D, Vec<SketchPrismSelection>) {
    let mut points = Vec::new();
    let mut lines = Vec::new();
    let mut order = Vec::new();
    let mut selections = Vec::new();
    for idx in 0..3 {
        let x0 = idx as f64 * 3.0;
        let (p1, p2, p3, p4) = (alloc_id(), alloc_id(), alloc_id(), alloc_id());
        let (l1, l2, l3, l4) = (alloc_id(), alloc_id(), alloc_id(), alloc_id());
        points.extend([
            json!({"id": p1, "position": [x0, 0.0]}),
            json!({"id": p2, "position": [x0 + 1.0, 0.0]}),
            json!({"id": p3, "position": [x0 + 1.0, 1.0]}),
            json!({"id": p4, "position": [x0, 1.0]}),
        ]);
        lines.extend([
            json!({"id": l1, "endpoints": [p1, p2]}),
            json!({"id": l2, "endpoints": [p2, p3]}),
            json!({"id": l3, "endpoints": [p3, p4]}),
            json!({"id": l4, "endpoints": [p4, p1]}),
        ]);
        order.extend([p1, p2, p3, p4, l1, l2, l3, l4]);
        selections.push(SketchPrismSelection {
            outer: [l1, l2, l3, l4]
                .into_iter()
                .map(|id| SketchDirectedCurve {
                    curve: SketchEntityId(id),
                    reversed: false,
                })
                .collect(),
            holes: Vec::new(),
        });
    }
    let raw = json!({
        "version": 5,
        "points": points,
        "lines": lines,
        "circles": [],
        "arcs": [],
        "constraints": [],
        "entity_order": order,
        "construction_curves": [],
        "centerlines": [],
        "dimension_placements": []
    });
    let recipe = serde_json::from_value(raw).unwrap();
    (Sketch2D::from_recipe(&recipe).unwrap(), selections)
}

/// Build an outer circle with a concentric inner hole circle for ADR-0041 profile discovery.
pub fn annulus_sketch(outer_r: f64, inner_r: f64) -> Sketch2D {
    let (center, c_outer, c_inner) = (alloc_id(), alloc_id(), alloc_id());
    let raw = json!({
        "version": 5,
        "points": [{"id": center, "position": [0.0, 0.0]}],
        "lines": [],
        "circles": [
            {"id": c_outer, "center": center, "radius": outer_r},
            {"id": c_inner, "center": center, "radius": inner_r}
        ],
        "arcs": [],
        "constraints": [],
        "entity_order": [center, c_outer, c_inner],
        "construction_curves": [],
        "centerlines": [],
        "dimension_placements": []
    });
    let recipe = serde_json::from_value(raw).unwrap();
    Sketch2D::from_recipe(&recipe).unwrap()
}
