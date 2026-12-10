// SPDX-License-Identifier: GPL-2.0-only
//! End-to-end Martensite B-Rep tests for #4190:
//! 1. General non-helical 3D Sketch Sweep (3D line, 3D arc, 3D spline, multi-segment chain, declines).
//! 2. Live planar (2D Sketch) <-> spatial (3D Sketch) associative endpoint links driving downstream recompute.

use crate::{
    document_sketch::DocumentSketchId,
    feature::{
        AuthoredFeature, FeatureId, FeatureReadFootprint,
        part::PartFeatureDefinition,
        sketch_prism::{SketchDirectedCurve, SketchPrismSelection},
        sketch_sweep::SketchSweepDefinition,
    },
    history::DocumentSnapshot,
    identity::{DocumentGuid, RecipeIdAllocator},
    kernel::{CertifiedNamedSolidEvaluator, PrismResolution, PrismResolutionPolicy},
    sketch::{Sketch2D, SketchEntityId, SketchPlane},
    spatial_sketch::SpatialSketch,
    tests::harness::{document_snapshot, oblikovati_model::history::DocumentEditHistory},
};
use serde_json::{Value, json};
use std::f64::consts::{FRAC_PI_2, PI};

pub(super) fn spatial_from_json(value: Value) -> SpatialSketch {
    let recipe = serde_json::from_value(value).expect("valid SpatialSketchRecipe JSON");
    SpatialSketch::from_recipe(&recipe).expect("valid SpatialSketch from recipe")
}

pub(super) fn policy() -> PrismResolutionPolicy {
    PrismResolutionPolicy::Fixed(PrismResolution {
        version: 1,
        weld: 1e-7,
        sew: 1e-7,
        angular: 1e-9,
        display_chordal: 0.01,
        display_angular: 0.1,
        maximum_tolerance: 1e-4,
    })
}

pub(super) fn test_guid() -> DocumentGuid {
    "11111111-2222-3333-4444-555555555555".parse().unwrap()
}

pub(super) fn try_eval_volume(
    snapshot: &DocumentSnapshot,
    feature: FeatureId,
) -> Result<f64, String> {
    let mut solved_snap = snapshot.clone();
    let solved = solved_snap.solve_document_sketches(Default::default(), || false);
    solved_snap.sketches = solved.candidate;
    let history = DocumentEditHistory::new(solved_snap, RecipeIdAllocator::default())
        .map_err(|e| e.to_string())?;
    let mut evaluator = CertifiedNamedSolidEvaluator::with_policy(&history, test_guid(), policy());
    let eval = evaluator
        .evaluate_private_candidate(history.snapshot())
        .map_err(|e| e.to_string())?;
    if let Some(body) = eval.body(feature) {
        return body.volume(&history, test_guid());
    }
    let diag = eval
        .health()
        .iter()
        .find(|r| r.feature == feature)
        .map(|r| format!("{r:?}"))
        .unwrap_or_else(|| format!("missing body {feature:?}"));
    Err(diag)
}

pub(super) fn eval_volume(snapshot: &DocumentSnapshot, feature: FeatureId) -> f64 {
    try_eval_volume(snapshot, feature).expect("evaluate part feature volume")
}

pub(super) fn eval_has_body(snapshot: &DocumentSnapshot, feature: FeatureId) -> bool {
    let mut solved_snap = snapshot.clone();
    let solved = solved_snap.solve_document_sketches(Default::default(), || false);
    solved_snap.sketches = solved.candidate;
    let history = DocumentEditHistory::new(solved_snap, RecipeIdAllocator::default()).unwrap();
    let mut evaluator = CertifiedNamedSolidEvaluator::with_policy(&history, test_guid(), policy());
    let eval = evaluator
        .evaluate_private_candidate(history.snapshot())
        .expect("evaluate part");
    eval.body(feature).is_some()
}

pub(super) fn append_feature(
    snapshot: &mut DocumentSnapshot,
    id: FeatureId,
    name: &str,
    def: PartFeatureDefinition,
    reads: FeatureReadFootprint,
) {
    snapshot
        .work_geometry
        .append(AuthoredFeature::new(id, name, def, reads))
        .unwrap();
}

pub(super) fn add_circle_sketch(
    snapshot: &mut DocumentSnapshot,
    id: DocumentSketchId,
    name: &str,
    plane: SketchPlane,
    center_id: SketchEntityId,
    circle_id: SketchEntityId,
    radius: f64,
) {
    let mut sk = Sketch2D::default();
    sk.add_point(center_id, [0.0, 0.0]).unwrap();
    sk.add_circle(circle_id, center_id, radius).unwrap();
    snapshot.sketches.add(id, name, plane, sk).unwrap();
}

#[test]
fn spatial_sweep_supports_3d_line_arc_spline_and_multi_segment_chain() {
    let mut snapshot = document_snapshot::empty_snapshot();
    let r_prof = 0.5;
    let r_bend = 2.0;
    add_circle_sketch(
        &mut snapshot,
        DocumentSketchId(1),
        "Profile",
        SketchPlane::xy(),
        SketchEntityId(10),
        SketchEntityId(11),
        r_prof,
    );
    // 90-degree arc in XZ plane (center at (2, 0, 3), start (0, 0, 3), end (2, 0, 5), normal (0, 1, 0)).
    let pipe = spatial_from_json(json!({
        "id": 2,
        "name": "3D Pipe",
        "points": [
            {"id": 101, "position": [0.0, 0.0, 0.0]},
            {"id": 102, "position": [0.0, 0.0, 3.0]},
            {"id": 103, "position": [2.0, 0.0, 5.0]},
            {"id": 104, "position": [5.0, 0.0, 5.0]},
            {"id": 105, "position": [2.0, 0.0, 3.0]},
            {"id": 106, "position": [0.0, 0.0, 0.0]},
            {"id": 107, "position": [0.0, 0.5, 2.0]},
            {"id": 108, "position": [1.0, 1.0, 4.0]},
            {"id": 109, "position": [2.0, 1.5, 6.0]}
        ],
        "lines": [
            {"id": 201, "endpoints": [101, 102]},
            {"id": 203, "endpoints": [103, 104]}
        ],
        "arcs": [{
            "id": 202,
            "center": 105,
            "start": 102,
            "end": 103,
            "normal": [0.0, 1.0, 0.0],
            "radius": r_bend,
            "sweep_radians": FRAC_PI_2
        }],
        "splines": [{
            "id": 204,
            "control_vertices": [106, 107, 108, 109]
        }]
    }));
    snapshot.sketches.add_spatial(pipe).unwrap();

    let profile_sel = SketchPrismSelection {
        outer: vec![SketchDirectedCurve {
            curve: SketchEntityId(11),
            reversed: false,
        }],
        holes: Vec::new(),
    };
    let chain_sweep = SketchSweepDefinition::new(
        DocumentSketchId(1),
        profile_sel.clone(),
        DocumentSketchId(2),
        vec![
            SketchDirectedCurve {
                curve: SketchEntityId(201),
                reversed: false,
            },
            SketchDirectedCurve {
                curve: SketchEntityId(202),
                reversed: false,
            },
            SketchDirectedCurve {
                curve: SketchEntityId(203),
                reversed: false,
            },
        ],
    )
    .unwrap();
    let reads = chain_sweep.reads(&snapshot).unwrap();
    append_feature(
        &mut snapshot,
        FeatureId(1),
        "Sweep1",
        PartFeatureDefinition::SketchSweep(Box::new(chain_sweep)),
        reads,
    );

    let spline_sweep = SketchSweepDefinition::new(
        DocumentSketchId(1),
        profile_sel,
        DocumentSketchId(2),
        vec![SketchDirectedCurve {
            curve: SketchEntityId(204),
            reversed: false,
        }],
    )
    .unwrap();
    let s_reads = spline_sweep.reads(&snapshot).unwrap();
    append_feature(
        &mut snapshot,
        FeatureId(2),
        "Sweep2",
        PartFeatureDefinition::SketchSweep(Box::new(spline_sweep)),
        s_reads,
    );

    let expected_chain_vol = PI * r_prof * r_prof * (3.0 + 0.5 * PI * r_bend + 3.0);
    let actual_chain_vol = eval_volume(&snapshot, FeatureId(1));
    assert!(
        (actual_chain_vol - expected_chain_vol).abs() < 0.05,
        "chain sweep volume {actual_chain_vol} vs expected {expected_chain_vol}"
    );
    let actual_spline_vol = eval_volume(&snapshot, FeatureId(2));
    assert!(
        actual_spline_vol > 4.0,
        "3D spline sweep volume expected > 4.0, got {actual_spline_vol}"
    );
}

#[test]
fn planar_to_spatial_endpoint_link_associatively_recomputes_downstream_3d_sweep() {
    let mut snapshot = document_snapshot::empty_snapshot();
    add_circle_sketch(
        &mut snapshot,
        DocumentSketchId(1),
        "Profile",
        SketchPlane::xy(),
        SketchEntityId(10),
        SketchEntityId(11),
        0.5,
    );
    let mut anchor = Sketch2D::default();
    anchor.add_point(SketchEntityId(20), [0.0, 4.0]).unwrap();
    snapshot
        .sketches
        .add(DocumentSketchId(2), "Anchor2D", SketchPlane::xz(), anchor)
        .unwrap();

    let spatial = spatial_from_json(json!({
        "id": 3,
        "name": "3D Linked Path",
        "points": [
            {"id": 30, "position": [0.0, 0.0, 0.0]},
            {"id": 31, "position": [0.0, 0.0, 1.0]}
        ],
        "lines": [{"id": 32, "endpoints": [30, 31]}],
        "planar_point_links": [{
            "id": 35,
            "spatial_point": 31,
            "source_sketch": 2,
            "source_point": 20
        }]
    }));
    snapshot.sketches.add_spatial(spatial).unwrap();

    let sweep = SketchSweepDefinition::new(
        DocumentSketchId(1),
        SketchPrismSelection {
            outer: vec![SketchDirectedCurve {
                curve: SketchEntityId(11),
                reversed: false,
            }],
            holes: Vec::new(),
        },
        DocumentSketchId(3),
        vec![SketchDirectedCurve {
            curve: SketchEntityId(32),
            reversed: false,
        }],
    )
    .unwrap();
    let reads = sweep.reads(&snapshot).unwrap();
    assert!(
        reads
            .keys()
            .contains(&crate::feature::FeatureReadKey::Sketch(2)),
        "expected Sweep reads() to include linked parent 2D Sketch2"
    );
    append_feature(
        &mut snapshot,
        FeatureId(1),
        "Sweep1",
        PartFeatureDefinition::SketchSweep(Box::new(sweep)),
        reads,
    );

    let vol1 = eval_volume(&snapshot, FeatureId(1));
    assert!(
        (vol1 - PI).abs() < 1e-3,
        "initial linked sweep volume {vol1} vs pi"
    );

    let mut edited_anchor = Sketch2D::default();
    edited_anchor
        .add_point(SketchEntityId(20), [0.0, 10.0])
        .unwrap();
    snapshot
        .sketches
        .replace_geometry(DocumentSketchId(2), edited_anchor)
        .unwrap();
    let vol2 = eval_volume(&snapshot, FeatureId(1));
    assert!(
        (vol2 - 2.5 * PI).abs() < 1e-3,
        "recomputed linked sweep volume {vol2} vs 2.5*pi"
    );
}

#[test]
fn spatial_sweep_supports_equation_curve_reversed_arc_and_declines_construction_paths() {
    let mut snapshot = document_snapshot::empty_snapshot();
    add_circle_sketch(
        &mut snapshot,
        DocumentSketchId(1),
        "Profile",
        SketchPlane::xy(),
        SketchEntityId(10),
        SketchEntityId(11),
        0.4,
    );
    let spatial = spatial_from_json(json!({
        "id": 2,
        "name": "3D Eq & Curves",
        "points": [
            {"id": 101, "position": [0.0, 0.0, 0.0]},
            {"id": 102, "position": [0.0, 0.0, 4.0]},
            {"id": 103, "position": [2.0, 0.0, 0.0]},
            {"id": 104, "position": [0.0, 0.0, 0.0]},
            {"id": 105, "position": [2.0, 0.0, 2.0]}
        ],
        "lines": [
            {"id": 110, "endpoints": [101, 102], "construction": true}
        ],
        "arcs": [{
            "id": 111,
            "center": 103,
            "start": 104,
            "end": 105,
            "normal": [0.0, 1.0, 0.0],
            "radius": 2.0,
            "sweep_radians": FRAC_PI_2
        }],
        "equation_curves": [{
            "id": 112,
            "coordinate_system": "Cartesian",
            "expr_1": "0",
            "expr_2": "0",
            "expr_3": "40 * t",
            "t_min": 0.0,
            "t_max": 1.0,
            "start_point": 101,
            "end_point": 102
        }]
    }));
    snapshot.sketches.add_spatial(spatial).unwrap();

    let prof = SketchPrismSelection {
        outer: vec![SketchDirectedCurve {
            curve: SketchEntityId(11),
            reversed: false,
        }],
        holes: Vec::new(),
    };
    let eq_sweep = SketchSweepDefinition::new(
        DocumentSketchId(1),
        prof.clone(),
        DocumentSketchId(2),
        vec![SketchDirectedCurve {
            curve: SketchEntityId(112),
            reversed: false,
        }],
    )
    .unwrap();
    let eq_reads = eq_sweep.reads(&snapshot).unwrap();
    append_feature(
        &mut snapshot,
        FeatureId(1),
        "EqSweep",
        PartFeatureDefinition::SketchSweep(Box::new(eq_sweep)),
        eq_reads,
    );
    let eq_vol = eval_volume(&snapshot, FeatureId(1));
    let expected_eq_vol = PI * 0.4 * 0.4 * 4.0;
    assert!(
        (eq_vol - expected_eq_vol).abs() < 1e-3,
        "equation curve sweep volume {eq_vol} vs {expected_eq_vol}"
    );

    let rev_arc = SketchSweepDefinition::new(
        DocumentSketchId(1),
        prof.clone(),
        DocumentSketchId(2),
        vec![SketchDirectedCurve {
            curve: SketchEntityId(111),
            reversed: true,
        }],
    )
    .unwrap();
    let arc_reads = rev_arc.reads(&snapshot).unwrap();
    append_feature(
        &mut snapshot,
        FeatureId(2),
        "RevArcSweep",
        PartFeatureDefinition::SketchSweep(Box::new(rev_arc)),
        arc_reads,
    );
    let arc_vol = eval_volume(&snapshot, FeatureId(2));
    assert!(arc_vol > 1.0, "reversed arc sweep volume {arc_vol} vs >1.0");

    let bad_const = SketchSweepDefinition::new(
        DocumentSketchId(1),
        prof,
        DocumentSketchId(2),
        vec![SketchDirectedCurve {
            curve: SketchEntityId(110),
            reversed: false,
        }],
    )
    .unwrap();
    assert!(bad_const.resolve(&snapshot, &Default::default()).is_err());
}
