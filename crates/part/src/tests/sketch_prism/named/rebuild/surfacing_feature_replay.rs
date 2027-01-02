// SPDX-License-Identifier: GPL-2.0-only
//! Real-kernel Martensite verification for first-class M49 `Surfacing` features:
//! ordinary `NamedSolid` surface bodies with producing `FeatureId`s, exact analytic area,
//! and cross-tool `StitchDefinition` sewing of `Skin1` + an `Extrude`-derived surface (#4251, #4261).

use super::*;
use crate::tests::harness::oblikovati_martensite::analyze_stitch_surfaces;
use crate::tests::harness::oblikovati_model::{
    feature::{
        stitch::{StitchDefinition, StitchRecipe},
        surfacing_feature::{SurfacingFeatureDefinition, SurfacingOperation},
        thicken_offset::{
            ThickenApproximationTolerance, ThickenApproximationType, ThickenBoolean,
            ThickenDirection, ThickenOffsetDefinition, ThickenOffsetRecipe, ThickenOutputMode,
        },
    },
    surfacing::NurbsCurve3D,
};

fn total_surface_area_cm2(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    doc: DocumentGuid,
) -> f64 {
    body.face_reference_keys(history, doc)
        .expect("face_reference_keys")
        .iter()
        .map(|key| body.face_area(history, doc, key).expect("face_area"))
        .sum()
}

#[test]
fn surfacing_skin_and_primitive_plane_produce_named_surface_bodies_and_stitch_with_extrude_surface()
{
    let doc = document();
    // Base selected_prism_document() is a 4 x 3 x 2 cm Extrude solid (x in [0, 4], y in [0, 3], z in [0, 2]).
    let mut history = owner(selected_prism_document());

    // 1. Create first-class Skin1 on z = 0 spanning x in [4, 8], y in [0, 3] (area = 12.0 cm^2),
    //    sharing exact edge x = 4, y in [0, 3], z = 0 with Extrusion1's vertical x = 4 face.
    let skin_def = SurfacingFeatureDefinition::new(SurfacingOperation::Skin {
        sections: vec![
            NurbsCurve3D::line([4.0, 0.0, 0.0], [8.0, 0.0, 0.0]),
            NurbsCurve3D::line([4.0, 3.0, 0.0], [8.0, 3.0, 0.0]),
        ],
        options: None,
    })
    .unwrap();
    let tok_skin = history.begin("Create Skin1").unwrap();
    let skin_id = history
        .edit(&tok_skin, |snapshot, ids| {
            snapshot.create_surfacing_feature("Skin1", skin_def, ids)
        })
        .unwrap();
    history.commit(&tok_skin, false).unwrap();

    // 2. Create first-class PrimitivePlane1 (2 x 5 cm = 10.0 cm^2).
    let plane_def = SurfacingFeatureDefinition::new(SurfacingOperation::PrimitivePlane {
        origin: [0.0, 10.0, 0.0],
        u_axis: [1.0, 0.0, 0.0],
        v_axis: [0.0, 1.0, 0.0],
        width: 2.0,
        height: 5.0,
        degree: None,
        spans: None,
    })
    .unwrap();
    let tok_plane = history.begin("Create PrimitivePlane1").unwrap();
    let plane_id = history
        .edit(&tok_plane, |snapshot, ids| {
            snapshot.create_surfacing_feature("PrimitivePlane1", plane_def, ids)
        })
        .unwrap();
    history.commit(&tok_plane, false).unwrap();

    // 3. Evaluate part history and verify ordinary NamedSolid surface bodies & analytic areas.
    let mut eval = CertifiedNamedSolidEvaluator::new(&history, doc, certified_resolution());
    let part = history
        .snapshot()
        .evaluate_part_features(&mut eval)
        .expect("evaluate surfacing features");

    let skin_body = part.body(skin_id).expect("Skin1 body");
    let plane_body = part.body(plane_id).expect("PrimitivePlane1 body");
    assert!(skin_body.is_surface(), "Skin1 must be a surface body");
    assert!(
        plane_body.is_surface(),
        "PrimitivePlane1 must be a surface body"
    );

    let skin_area = total_surface_area_cm2(skin_body, &history, doc);
    let plane_area = total_surface_area_cm2(plane_body, &history, doc);
    assert!(
        (skin_area - 12.0).abs() < 1e-3,
        "Skin1 area {skin_area}, expected 12.0 cm^2"
    );
    assert!(
        (plane_area - 10.0).abs() < 1e-3,
        "PrimitivePlane1 area {plane_area}, expected 10.0 cm^2"
    );

    let skin_key = skin_body
        .body_reference_key(&history, doc)
        .expect("Skin1 body_reference_key")
        .to_vec();

    // 4. Extract the vertical x = 4 face of Extrusion1 (3 x 2 cm = 6.0 cm^2) as a zero-offset surface.
    let extrude_body = part.ordered_bodies().next().expect("Extrusion1 body");
    let extrude_key = extrude_body
        .body_reference_key(&history, doc)
        .unwrap()
        .to_vec();
    let x4_face_key = extrude_body
        .face_reference_keys(&history, doc)
        .unwrap()
        .into_iter()
        .find(|key| {
            let c = extrude_body.face_bounds_center(&history, doc, key).unwrap();
            (c[0] - 4.0).abs() < 1e-3 && (c[2] - 1.0).abs() < 1e-3
        })
        .expect("x=4 vertical face on Extrusion1");

    let offset_def = ThickenOffsetDefinition::from_recipe(ThickenOffsetRecipe {
        version: 1,
        target_body: extrude_key,
        faces: vec![x4_face_key],
        output: ThickenOutputMode::Surface,
        distance: 0.0,
        direction: ThickenDirection::Positive,
        boolean: ThickenBoolean::NewSolid,
        automatic_face_chain: false,
        automatic_blending: false,
        allow_approximation: false,
        approximation_type: ThickenApproximationType::Mean,
        approximation_tolerance: ThickenApproximationTolerance::Optimized,
        approximation_percent: None,
    })
    .unwrap();
    let tok_offset = history.begin("Create OffsetSrf1").unwrap();
    let offset_id = history
        .edit(&tok_offset, |snapshot, ids| {
            snapshot.create_thicken_offset("OffsetSrf1", offset_def, ids)
        })
        .unwrap();
    history.commit(&tok_offset, false).unwrap();

    let mut eval2 = CertifiedNamedSolidEvaluator::new(&history, doc, certified_resolution());
    let part2 = history
        .snapshot()
        .evaluate_part_features(&mut eval2)
        .expect("evaluate with OffsetSrf1");
    let offset_body = part2.body(offset_id).expect("OffsetSrf1 body");
    let offset_key = offset_body
        .body_reference_key(&history, doc)
        .unwrap()
        .to_vec();

    // 5. Stitch Skin1 (new M49 surfacing feature) + OffsetSrf1 (Extrude-derived surface)!
    let analysis = analyze_stitch_surfaces(
        &[part2.body(skin_id).unwrap(), offset_body],
        &history,
        doc,
        0.05,
    )
    .expect("analyze stitch between Skin1 and Extrude surface");
    assert_eq!(
        analysis.stitched_edge_count, 1,
        "expected 1 shared sewn edge between Skin1 and Extrude surface"
    );

    let stitch_def = StitchDefinition::from_recipe(StitchRecipe {
        version: 1,
        surfaces: vec![skin_key, offset_key],
        maintain_as_surface: true,
        maximum_tolerance_mm: 0.5,
        show_edge_conditions: false,
        show_near_tangent: false,
        options: Default::default(),
    })
    .expect("StitchDefinition accepts Skin1 + Extrude surface body keys");

    let tok_stitch = history.begin("Create Stitch Surface1").unwrap();
    let stitch_id = history
        .edit(&tok_stitch, |snapshot, ids| {
            snapshot.create_stitch("Stitch Surface1", stitch_def, ids)
        })
        .unwrap();
    history.commit(&tok_stitch, false).unwrap();

    let mut eval3 = CertifiedNamedSolidEvaluator::new(&history, doc, certified_resolution());
    let part3 = history
        .snapshot()
        .evaluate_part_features(&mut eval3)
        .expect("evaluate stitched shell");
    let stitched = part3.body(stitch_id).expect("stitched body");
    assert!(stitched.is_surface(), "stitched shell remains a surface");
    let stitched_area = total_surface_area_cm2(stitched, &history, doc);
    assert!(
        (stitched_area - 18.0).abs() < 1e-2,
        "stitched shell area {stitched_area}, expected 18.0 cm^2 (12 + 6)"
    );
}
