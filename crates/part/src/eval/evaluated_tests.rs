// SPDX-License-Identifier: GPL-2.0-only
//! Unit tests for `EvaluatedPart` queries (`bounds_center`, `hlr_curves`,
//! `assembly_body_summaries`, ray picking, tessellation) and document invariants.

use crate::{
    DrawingProjectionFrame, PartDocument, PartEvaluationService, PartFeatureDefinition,
    PrismMeshOptions, PrismResolution, PrismResolutionPolicy, SketchPrismSelection,
};
use oblikovati_foundation::{DatumFeatureId as FeatureId, DocumentId, PlanarCurve};
use oblikovati_sketch::{DocumentSketchId, Sketch2D, SketchPlane, SketchPlaneOptions};

/// Two copies that changed apart can have the same generation, but not the same result (#4308).
#[test]
fn the_cache_knows_a_copy_that_changed_apart() {
    let (mut part, _, _, _) = box_part(2.0);
    let mut eval = PartEvaluationService::new();
    let mut before = part.clone();
    before.set_end_of_part(Some(0)).unwrap();
    assert_eq!(eval.evaluate(&mut before).unwrap().body_count(), 0);
    let first = part.features().features()[0].id();
    part.rename_feature(first, "Renamed").unwrap();
    assert_eq!(part.generation(), before.generation());
    assert_eq!(eval.evaluate(&mut part).unwrap().body_count(), 1);
}

fn box_part(
    size: f64,
) -> (
    PartDocument,
    FeatureId,
    DocumentSketchId,
    SketchPrismSelection,
) {
    let recipe = serde_json::json!({
        "version": 5,
        "points": [
            {"id": 1, "position": [0.0, 0.0]}, {"id": 2, "position": [size, 0.0]},
            {"id": 3, "position": [size, size]}, {"id": 4, "position": [0.0, size]}
        ],
        "lines": [
            {"id": 5, "endpoints": [1, 2]}, {"id": 6, "endpoints": [2, 3]},
            {"id": 7, "endpoints": [3, 4]}, {"id": 8, "endpoints": [4, 1]}
        ],
        "circles": [], "arcs": [], "constraints": [],
        "entity_order": [1, 2, 3, 4, 5, 6, 7, 8],
        "construction_curves": [], "centerlines": [], "dimension_placements": []
    });
    extruded(recipe, size)
}

/// A part with the first profile of a sketch on the XY plane, extruded along Z.
pub(super) fn extruded(
    recipe: serde_json::Value,
    height: f64,
) -> (
    PartDocument,
    FeatureId,
    DocumentSketchId,
    SketchPrismSelection,
) {
    let mut part = PartDocument::new(DocumentId::new(900).unwrap(), "EvalUnit");
    let plane = SketchPlane::new(
        [0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0],
        [0.0, 1.0, 0.0],
        SketchPlaneOptions::default(),
    )
    .unwrap();
    let sk = part
        .add_sketch(
            "Base",
            plane,
            Sketch2D::from_recipe(&serde_json::from_value(recipe).unwrap()).unwrap(),
        )
        .unwrap();
    let policy = PrismResolutionPolicy::ModelRelative {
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
    };
    let sel = part.discover_sketch_profiles(sk, policy).unwrap()[0].selection();
    let fid = part
        .append_feature(
            "Box",
            PartFeatureDefinition::extrude_new_body(sk, sel.clone(), height, 0.0).unwrap(),
        )
        .unwrap();
    (part, fid, sk, sel)
}

#[test]
fn evaluated_part_hlr_bounds_center_and_body_queries() {
    let mut empty = PartDocument::new(DocumentId::new(901).unwrap(), "Empty");
    let mut svc = PartEvaluationService::new();
    let empty_eval = svc.evaluate(&mut empty).unwrap();
    assert!(empty_eval.bounds_center().is_err());

    let (mut part, fid, _sk, _sel) = box_part(2.0);
    let mut svc = PartEvaluationService::new();
    let eval = svc.evaluate(&mut part).unwrap();

    let center = eval.bounds_center().unwrap();
    assert!((center[0] - 1.0).abs() < 1.0e-4);
    assert!((center[1] - 1.0).abs() < 1.0e-4);
    assert!((center[2] - 1.0).abs() < 1.0e-4);

    let frame = DrawingProjectionFrame {
        origin: center,
        normal: [0.0, 0.0, 1.0],
        x_direction: [1.0, 0.0, 0.0],
    };
    let [vis, hid] = eval.hlr_curves(frame, 0.05).unwrap();
    assert!(!vis.is_empty());
    let straight = |curve: &PlanarCurve| matches!(curve, PlanarCurve::Segment { .. });
    assert!(vis.iter().chain(&hid).all(straight));

    let summaries = eval.assembly_body_summaries().unwrap();
    assert_eq!(summaries.len(), 1);
    assert!((summaries[0].properties.geometry.volume - 8.0).abs() < 1.0e-3);

    let vols = eval.all_body_volumes().unwrap();
    assert_eq!(vols.len(), 1);
    assert!((vols[0].2 - 8.0).abs() < 1.0e-3);

    let props = eval.physical_properties(fid).unwrap();
    assert!((props.area - 24.0).abs() < 1.0e-2);
    assert_eq!(eval.generation(), part.generation());
    assert!(eval.stats().evaluated_features >= 1);
    assert_eq!(eval.body_count(), 1);
    assert_eq!(eval.live_body_slots().len(), 1);
    assert!(!eval.body_reference_key(fid).unwrap().is_empty());
    assert_eq!(eval.face_reference_keys(fid).unwrap().len(), 6);
    assert!(eval.feature_health_summary(fid).is_empty());
    let keys = eval.subentity_reference_keys(fid).unwrap();
    assert!(!keys.is_empty());

    let mesh = PrismMeshOptions {
        chord_error: 0.05,
        angular_error: 0.25,
    };
    assert!(!eval.tessellate_body((fid, 0), mesh).unwrap().is_empty());
    assert!(
        eval.pick_face([1.0, 1.0, 10.0], [0.0, 0.0, -1.0])
            .unwrap()
            .is_some()
    );
    assert!(
        eval.pick_face([50.0, 50.0, 10.0], [0.0, 0.0, -1.0])
            .unwrap()
            .is_none()
    );
    let _ = eval
        .pick_edge([0.0, 1.0, 10.0], [0.0, 0.0, -1.0], 0.5)
        .unwrap();
    let missing = FeatureId(9999);
    assert!(eval.feature_health_summary(missing).is_empty());
    assert!(eval.datum_plane(missing).is_err());
    assert!(eval.datum_axis(missing).is_err());
    assert!(eval.datum_point(missing).is_err());
    assert!(eval.physical_properties(missing).is_err());
    assert!(eval.tessellate_body((missing, 0), mesh).is_err());

    // Multi-instance transformed bounds center & shared-HLR projection (rigid + non-uniform/mirrored).
    let id_m = [
        1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ];
    let mirrored_scaled = [
        -2.0, 0.0, 0.0, 10.0, 0.0, 1.5, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
    ];
    let multi_center =
        crate::EvaluatedPart::transformed_bounds_center(&[(&eval, id_m), (&eval, mirrored_scaled)])
            .unwrap();
    // Union X spans [0, 10] -> center X = 5.0.
    assert!((multi_center[0] - 5.0).abs() < 1.0e-3);
    let multi_frame = DrawingProjectionFrame {
        origin: multi_center,
        normal: [0.0, 0.0, 1.0],
        x_direction: [1.0, 0.0, 0.0],
    };
    let [mvis, _mhid] = crate::EvaluatedPart::transformed_hlr_curves(
        &[(&eval, id_m), (&eval, mirrored_scaled)],
        multi_frame,
        true,
        0.05,
    )
    .unwrap();
    assert!(!mvis.is_empty());
    assert!(crate::EvaluatedPart::transformed_bounds_center(&[]).is_err());
    let mut bad_m = id_m;
    bad_m[3] = f64::NAN;
    assert!(crate::EvaluatedPart::transformed_bounds_center(&[(&eval, bad_m)]).is_err());
}

#[test]
fn inspect_stl_parses_ascii_tetrahedron_and_rejects_missing_file() {
    let dir = std::env::temp_dir().join(format!("oblikovati_part_stl_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("tetra.stl");
    let stl = "\
solid TetraSolid
  facet normal 0 0 -1
    outer loop
      vertex 0 0 0
      vertex 1 0 0
      vertex 0 1 0
    endloop
  endfacet
  facet normal 0 -1 0
    outer loop
      vertex 0 0 0
      vertex 0 0 1
      vertex 1 0 0
    endloop
  endfacet
  facet normal -1 0 0
    outer loop
      vertex 0 0 0
      vertex 0 1 0
      vertex 0 0 1
    endloop
  endfacet
  facet normal 1 1 1
    outer loop
      vertex 1 0 0
      vertex 0 0 1
      vertex 0 1 0
    endloop
  endfacet
endsolid TetraSolid
";
    std::fs::write(&path, stl).unwrap();
    let info = crate::kernel::import::inspect_stl(&path).unwrap();
    assert_eq!(info.solid_name, "TetraSolid");
    assert_eq!(info.triangle_count, 4);
    assert!((info.bounding_box[0] - 1.0).abs() < 1.0e-6);
    let missing = dir.join("does_not_exist.stl");
    assert!(crate::kernel::import::inspect_stl(&missing).is_err());
    assert!(crate::kernel::step_bodies::inspect_step(&missing).is_err());
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn document_invariants_reject_dangling_sketch_and_feature_references() {
    let (mut part, fid, sk, sel) = box_part(2.0);
    assert!(part.delete_sketch(sk).is_err());
    let fake_sk = DocumentSketchId(9999);
    let bad_extrude = PartFeatureDefinition::extrude_new_body(fake_sk, sel, 1.0, 0.0).unwrap();
    assert!(part.append_feature("BadExtrude", bad_extrude).is_err());
    part.delete_feature(fid).unwrap();
    part.delete_sketch(sk).unwrap();
}

/// The keys of all faces of all live bodies.
pub(super) fn face_keys_of_all_bodies(part: &crate::EvaluatedPart) -> Vec<Vec<u8>> {
    let slots = part.live_body_slots().into_iter();
    let keys = slots.map(|(feature, _)| part.face_reference_keys(feature).unwrap());
    keys.flatten().collect()
}
