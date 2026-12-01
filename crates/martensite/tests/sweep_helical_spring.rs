// SPDX-License-Identifier: GPL-2.0-only
//! Certified Martensite helical Sweep kernel verification (#3918).
#[path = "../../model/tests/common/document_snapshot.rs"]
mod document_snapshot;

use oblikovati_martensite::{
    BodyPresentationSource, CertifiedNamedSolidEvaluator, PrismMeshOptions, PrismResolution,
    PrismResolutionPolicy, certified_sketch_regions_with_policy, sweep::build_sweep,
};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::{
        sketch_prism::{SketchDirectedCurve, SketchPrismSelection},
        sketch_sweep::{
            ResolvedSketchSweep, ResolvedSweepPath, SketchSweepDefinition, SketchSweepOrientation,
        },
    },
    history::DocumentEditHistory,
    identity::{DocumentGuid, RecipeIdAllocator},
    sketch::{Sketch2D, SketchEntityId, SketchPlane, SketchPlaneOptions},
    spatial_sketch::{SpatialSketch, SpatialSketchHelix},
};

fn policy() -> PrismResolutionPolicy {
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

fn build_spring_volume(diameter: f64, wire_radius: f64) -> f64 {
    let helix = SpatialSketchHelix {
        id: SketchEntityId(10),
        axis_start: [0.0, 0.0, 0.0],
        axis_end: [0.0, 0.0, 3.0],
        start_point: [diameter * 0.5, 0.0, 0.0],
        diameter,
        pitch: 0.6,
        revolutions: 5.0,
        taper_radians: 0.0,
        construction: false,
        endpoints: None,
    };
    let (origin, normal) = helix.endpoint(false).unwrap();
    let plane =
        SketchPlane::from_origin_normal(origin, normal, SketchPlaneOptions::default()).unwrap();
    let mut sketch = Sketch2D::default();
    sketch.add_point(SketchEntityId(2), [0.0, 0.0]).unwrap();
    sketch
        .add_circle(SketchEntityId(3), SketchEntityId(2), wire_radius)
        .unwrap();
    let mut snapshot = document_snapshot::empty_snapshot();
    snapshot
        .sketches
        .add(DocumentSketchId(1), "Sketch1", plane, sketch)
        .unwrap();
    let spatial = SpatialSketch::with_geometry(
        DocumentSketchId(2),
        Some("3D Sketch1".into()),
        Vec::new(),
        Vec::new(),
        vec![helix],
        true,
    )
    .unwrap();
    snapshot.sketches.add_spatial(spatial).unwrap();
    let solved = snapshot.solve_document_sketches(Default::default(), || false);
    snapshot.sketches = solved.candidate;

    let regions =
        certified_sketch_regions_with_policy(&snapshot, DocumentSketchId(1), policy()).unwrap();
    assert_eq!(regions.len(), 1);
    let profile = snapshot
        .require_converged_resolved_sketch(DocumentSketchId(1))
        .unwrap();
    let boundary = SketchPrismSelection {
        outer: vec![SketchDirectedCurve {
            curve: SketchEntityId(3),
            reversed: false,
        }],
        holes: Vec::new(),
    };
    let traversal = [SketchDirectedCurve {
        curve: SketchEntityId(10),
        reversed: false,
    }];
    let candidate = build_sweep(
        ResolvedSketchSweep {
            profile,
            boundary: &boundary,
            path: ResolvedSweepPath::Spatial(
                snapshot.sketches.spatial(DocumentSketchId(2)).unwrap(),
            ),
            traversal: &traversal,
            taper: 0.0,
            twist: 0.0,
            orientation: SketchSweepOrientation::FollowPath,
            surface: false,
        },
        policy(),
    )
    .unwrap();
    candidate.properties().unwrap().volume
}

#[test]
fn helical_spring_sweep_builds_certified_solid_and_grows_with_diameter() {
    let v20 = build_spring_volume(2.0, 0.12);
    let v24 = build_spring_volume(2.4, 0.12);
    assert!(
        v20 > 1.0 && v20 < 2.0,
        "unexpected 20 mm spring volume {v20}"
    );
    assert!(
        v24 > v20 * 1.15,
        "expected 24 mm spring volume {v24} to exceed 20 mm volume {v20}"
    );
}

#[test]
fn helical_spring_sweep_meshes_with_display_mesh() {
    let helix = SpatialSketchHelix {
        id: SketchEntityId(10),
        axis_start: [0.0, 0.0, 0.0],
        axis_end: [0.0, 0.0, 3.0],
        start_point: [1.0, 0.0, 0.0],
        diameter: 2.0,
        pitch: 0.6,
        revolutions: 1.0,
        taper_radians: 0.0,
        construction: false,
        endpoints: None,
    };
    let (origin, normal) = helix.endpoint(false).unwrap();
    let plane =
        SketchPlane::from_origin_normal(origin, normal, SketchPlaneOptions::default()).unwrap();
    let mut sketch = Sketch2D::default();
    sketch.add_point(SketchEntityId(2), [0.0, 0.0]).unwrap();
    sketch
        .add_circle(SketchEntityId(3), SketchEntityId(2), 0.12)
        .unwrap();
    let mut snapshot = document_snapshot::empty_snapshot();
    snapshot
        .sketches
        .add(DocumentSketchId(1), "Sketch1", plane, sketch)
        .unwrap();
    let spatial = SpatialSketch::with_geometry(
        DocumentSketchId(2),
        Some("3D Sketch1".into()),
        Vec::new(),
        Vec::new(),
        vec![helix],
        true,
    )
    .unwrap();
    snapshot.sketches.add_spatial(spatial).unwrap();
    let solved = snapshot.solve_document_sketches(Default::default(), || false);
    snapshot.sketches = solved.candidate;
    let boundary = SketchPrismSelection {
        outer: vec![SketchDirectedCurve {
            curve: SketchEntityId(3),
            reversed: false,
        }],
        holes: Vec::new(),
    };
    let definition = SketchSweepDefinition::new(
        DocumentSketchId(1),
        boundary,
        DocumentSketchId(2),
        vec![SketchDirectedCurve {
            curve: SketchEntityId(10),
            reversed: false,
        }],
    )
    .unwrap();
    let mut history = DocumentEditHistory::new(snapshot, RecipeIdAllocator::default()).unwrap();
    let token = history.begin("sweep").unwrap();
    let feature = history
        .edit(&token, |snap, ids| {
            snap.create_sketch_sweep("Sweep1", definition, ids)
        })
        .unwrap();
    history.commit(&token, false).unwrap();
    let doc: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let mut evaluator = CertifiedNamedSolidEvaluator::with_policy(&history, doc, policy());
    let evaluated = evaluator
        .evaluate_private_candidate(history.snapshot())
        .unwrap();
    let body = evaluated.body(feature).expect("expected Sweep1 body");
    let faces = body
        .body_face_display_triangles(PrismMeshOptions {
            chord_error: 0.02,
            angular_error: 0.25,
        })
        .unwrap();
    let total_tris: usize = faces.iter().map(Vec::len).sum();
    assert_eq!(faces.len(), 3);
    assert!(total_tris > 100);
}

#[test]
fn helical_spring_recomputes_when_helix_diameter_changes() {
    use oblikovati_model::feature::{
        AuthoredFeature, part::PartFeatureDefinition, work_plane::WorkPlaneExtendedDefinition,
    };
    let mut snapshot = document_snapshot::empty_snapshot();
    let helix20 = SpatialSketchHelix {
        id: SketchEntityId(10),
        axis_start: [0.0, 0.0, 0.0],
        axis_end: [0.0, 0.0, 3.0],
        start_point: [1.0, 0.0, 0.0],
        diameter: 2.0,
        pitch: 0.6,
        revolutions: 5.0,
        taper_radians: 0.0,
        construction: false,
        endpoints: None,
    };
    let spatial = SpatialSketch::with_geometry(
        DocumentSketchId(1),
        Some("3D Sketch1".into()),
        Vec::new(),
        Vec::new(),
        vec![helix20],
        true,
    )
    .unwrap();
    snapshot.sketches.add_spatial(spatial).unwrap();
    let mut history = DocumentEditHistory::new(snapshot, RecipeIdAllocator::default()).unwrap();
    let t1 = history.begin("wp").unwrap();
    let wp = history
        .edit(&t1, |snap, ids| {
            let def = WorkPlaneExtendedDefinition::NormalToCurveAtPoint {
                sketch: DocumentSketchId(1),
                curve: SketchEntityId(10),
                at_end: false,
            };
            let reads = def.reads();
            let id = ids.allocate_feature().unwrap();
            snap.work_geometry
                .append(AuthoredFeature::new(
                    id,
                    "Work Plane1",
                    PartFeatureDefinition::WorkPlaneExtended(Box::new(def)),
                    reads,
                ))
                .map_err(|cause| cause.to_string())?;
            Ok::<_, String>(id)
        })
        .unwrap();
    history.commit(&t1, false).unwrap();

    let t2 = history.begin("sketch").unwrap();
    let sketch_id = history
        .edit(&t2, |snap, ids| {
            let id = ids.allocate_sketch().unwrap();
            let mut s = Sketch2D::default();
            let c_pt = ids.allocate_sketch_entity().unwrap();
            let c_ent = ids.allocate_sketch_entity().unwrap();
            s.add_point(c_pt, [0.0, 0.0]).unwrap();
            s.add_circle(c_ent, c_pt, 0.12).unwrap();
            snap.sketches
                .add_on_work_plane(id, "Sketch1", wp, s)
                .unwrap();
            let solved = snap.solve_document_sketches(Default::default(), || false);
            snap.sketches = solved.candidate;
            Ok::<_, String>((id, c_ent))
        })
        .unwrap();
    history.commit(&t2, false).unwrap();

    let t3 = history.begin("sweep").unwrap();
    let sweep = history
        .edit(&t3, |snap, ids| {
            let def = SketchSweepDefinition::new(
                sketch_id.0,
                SketchPrismSelection {
                    outer: vec![SketchDirectedCurve {
                        curve: sketch_id.1,
                        reversed: false,
                    }],
                    holes: Vec::new(),
                },
                DocumentSketchId(1),
                vec![SketchDirectedCurve {
                    curve: SketchEntityId(10),
                    reversed: false,
                }],
            )
            .unwrap();
            snap.create_sketch_sweep("Sweep1", def, ids)
        })
        .unwrap();
    history.commit(&t3, false).unwrap();

    let doc: DocumentGuid = "11111111-2222-3333-4444-555555555555".parse().unwrap();
    let model_relative = PrismResolutionPolicy::ModelRelative {
        reference: PrismResolution {
            version: 1,
            weld: 1e-9,
            sew: 1e-4,
            angular: 1e-9,
            display_chordal: 0.002,
            display_angular: 0.1,
            maximum_tolerance: 1e-4,
        },
        reference_size: 1.0,
        minimum_size: 1e-9,
    };
    let mut ev1 = CertifiedNamedSolidEvaluator::with_policy(&history, doc, model_relative);
    let part1 = ev1.evaluate_private_candidate(history.snapshot()).unwrap();
    assert!(
        part1.body(sweep).is_some(),
        "initial health: {:?}",
        part1.health()
    );
    let v1 = part1.body(sweep).unwrap().volume(&history, doc).unwrap();

    let t4 = history.begin("edit helix").unwrap();
    history
        .edit(&t4, |snap, _| {
            let cur = snap.sketches.spatial(DocumentSketchId(1)).unwrap().clone();
            let mut h = cur.helices()[0];
            h.diameter = 2.4;
            let updated = cur.with_helices(vec![h]).unwrap();
            snap.sketches.replace_spatial(updated)
        })
        .unwrap();
    history.commit(&t4, false).unwrap();

    let mut ev2 = CertifiedNamedSolidEvaluator::with_policy(&history, doc, model_relative);
    let part2 = ev2.evaluate_private_candidate(history.snapshot()).unwrap();
    assert!(
        part2.body(sweep).is_some(),
        "recomputed health: {:?}",
        part2.health()
    );
    let v2 = part2.body(sweep).unwrap().volume(&history, doc).unwrap();
    assert!(v2 > v1 * 1.15, "expected v2 ({v2}) > v1 ({v1}) * 1.15");
}
