// SPDX-License-Identifier: GPL-2.0-only
//! Real-kernel verification of Copy Object Surface, Composite, Delete Original, and Join Existing (#3918).
use super::*;
use crate::tests::harness::oblikovati_model::{
    document_sketch::DocumentSketchId,
    feature::{
        AuthoredFeature, FeatureSequence,
        copy_object::{CopyObjectDefinition, CopyObjectMethod, CopyObjectOutput, CopyObjectRecipe},
        sketch_prism::{SketchDirectedCurve, SketchPrismSelection},
        work_plane::WorkPlaneOrigin,
    },
    identity::RecipeIdAllocator,
    sketch::{Sketch2D, SketchEntityId},
};

fn add_cylinder_extrusion(
    snapshot: &mut DocumentSnapshot,
    sketch_id: u64,
    feature_id: u64,
    center: [f64; 2],
    radius: f64,
    height: f64,
    name: &str,
) {
    let mut geometry = Sketch2D::default();
    geometry
        .add_point(SketchEntityId(sketch_id * 100 + 1), center)
        .unwrap();
    geometry
        .add_circle(
            SketchEntityId(sketch_id * 100 + 2),
            SketchEntityId(sketch_id * 100 + 1),
            radius,
        )
        .unwrap();
    let sketch = DocumentSketchId(sketch_id);
    snapshot
        .sketches
        .add_on_origin_plane(
            sketch,
            &format!("CylSketch{sketch_id}"),
            WorkPlaneOrigin::XY,
            geometry,
        )
        .unwrap();
    let selection = SketchPrismSelection {
        outer: vec![SketchDirectedCurve {
            curve: SketchEntityId(sketch_id * 100 + 2),
            reversed: false,
        }],
        holes: vec![],
    };
    let definition = SketchPrismDefinition::new(
        sketch,
        selection,
        [0.0, 0.0, height].map(DatumLength::Constant),
    )
    .unwrap();
    let reads = definition.reads(snapshot).unwrap();
    snapshot
        .work_geometry
        .append(AuthoredFeature::new(
            FeatureId(feature_id),
            name,
            PartFeatureDefinition::SketchPrism(Box::new(definition)),
            reads,
        ))
        .unwrap();
}

fn two_solid_part() -> DocumentSnapshot {
    let mut snapshot = selected_prism_document();
    add_cylinder_extrusion(&mut snapshot, 2, 2, [2.0, 1.5], 0.5, 3.0, "Extrude2");
    solve_selected_sketches(&mut snapshot);
    snapshot
}

#[test]
fn copy_object_surface_and_composite_preserve_originals_and_build_real_shells() {
    let mut snapshot = two_solid_part();
    let history = DocumentEditHistory::new(
        snapshot.clone(),
        RecipeIdAllocator::restore(Some(10), &[]).unwrap(),
    )
    .unwrap();
    let doc = document();
    let mut eval = CertifiedNamedSolidEvaluator::with_optional_policy(&history, doc, None);
    let initial = snapshot.evaluate_part_features(&mut eval).unwrap();
    let block_key = initial
        .body(FeatureId(1))
        .unwrap()
        .body_reference_key(&history, doc)
        .unwrap()
        .to_vec();
    let cyl_key = initial
        .body(FeatureId(2))
        .unwrap()
        .body_reference_key(&history, doc)
        .unwrap()
        .to_vec();

    // 1. Copy two solids into Composite1 with Delete Original = false.
    let composite = CopyObjectDefinition::from_recipe(CopyObjectRecipe {
        version: 1,
        source_bodies: vec![block_key.clone(), cyl_key.clone()],
        method: CopyObjectMethod::CreateObject,
        output: CopyObjectOutput::Composite,
        existing_target: None,
        delete_original: false,
    })
    .unwrap();
    let reads = composite.reads();
    snapshot
        .work_geometry
        .append(AuthoredFeature::new(
            FeatureId(3),
            "Composite1",
            PartFeatureDefinition::CopyObject(Box::new(composite)),
            reads,
        ))
        .unwrap();

    let history2 = DocumentEditHistory::new(
        snapshot.clone(),
        RecipeIdAllocator::restore(Some(10), &[]).unwrap(),
    )
    .unwrap();
    let mut eval2 = CertifiedNamedSolidEvaluator::with_optional_policy(&history2, doc, None);
    let replayed = snapshot.evaluate_part_features(&mut eval2).unwrap();
    let solids = replayed
        .ordered_bodies()
        .filter(|body| !body.is_surface())
        .count();
    let surfaces = replayed
        .ordered_bodies()
        .filter(|body| body.is_surface())
        .count();
    assert_eq!(solids, 2, "originals must be retained");
    assert_eq!(surfaces, 1, "Composite1 produces one surface body");
    let comp_body = replayed.body(FeatureId(3)).unwrap();
    assert!(comp_body.is_surface());
    let comp_key = comp_body
        .body_reference_key(&history2, doc)
        .unwrap()
        .to_vec();
    let comp_topo = comp_body
        .topology_summary(&history2, doc, &comp_key)
        .unwrap();
    assert_eq!(comp_topo.faces, 9, "6 block faces + 3 cylinder faces");
    let comp_area = comp_body.surface_area_mm2(&history2, doc).unwrap();
    assert!(comp_area > 100.0);

    // 2. Join Existing: join cylinder copy into Composite1 and delete original cylinder.
    let join = CopyObjectDefinition::from_recipe(CopyObjectRecipe {
        version: 1,
        source_bodies: vec![cyl_key],
        method: CopyObjectMethod::JoinExisting,
        output: CopyObjectOutput::Surface,
        existing_target: Some(comp_key),
        delete_original: true,
    })
    .unwrap();
    let join_reads = join.reads();
    snapshot
        .work_geometry
        .append(AuthoredFeature::new(
            FeatureId(4),
            "CopyObject1",
            PartFeatureDefinition::CopyObject(Box::new(join)),
            join_reads,
        ))
        .unwrap();

    let history3 = DocumentEditHistory::new(
        snapshot.clone(),
        RecipeIdAllocator::restore(Some(10), &[]).unwrap(),
    )
    .unwrap();
    let mut eval3 = CertifiedNamedSolidEvaluator::with_optional_policy(&history3, doc, None);
    let joined = snapshot.evaluate_part_features(&mut eval3).unwrap();
    let solids_after = joined
        .ordered_bodies()
        .filter(|body| !body.is_surface())
        .count();
    let surfaces_after = joined
        .ordered_bodies()
        .filter(|body| body.is_surface())
        .count();
    assert_eq!(solids_after, 1, "original cylinder must be deleted");
    assert_eq!(surfaces_after, 1, "joined into existing surface body");
    let joined_body = joined.body(FeatureId(4)).unwrap();
    let joined_key = joined_body
        .body_reference_key(&history3, doc)
        .unwrap()
        .to_vec();
    let joined_topo = joined_body
        .topology_summary(&history3, doc, &joined_key)
        .unwrap();
    assert_eq!(
        joined_topo.faces, 12,
        "9 composite faces + 3 cylinder faces"
    );

    // 3. Program recipe round-trip uses version 84.
    let program_recipe = snapshot.work_geometry.part_recipe().unwrap();
    assert_eq!(program_recipe.version, 84);
    let restored = FeatureSequence::from_part_recipe(&program_recipe).unwrap();
    assert_eq!(restored.features().len(), 4);
}
