// SPDX-License-Identifier: GPL-2.0-only
//! Wave 1 unit tests for parametric expressions (`reads()` + recompute) and non-destructive
//! `CvSculpt` UVN editing across upstream sketch changes (#4248, #4249, #4251, #4253, #4261).

use super::tests_unified_w1::{UnifiedW1Backend, add_line_sketch, commit_surfacing, empty_history};
use super::{
    CvSculptOffset, SurfacingFeatureDefinition, SurfacingFeatureRecipe, SurfacingGeometryRef,
    SurfacingInputRefs, SurfacingOperation, resolve_curve_ref, resolve_surface_body_ref,
    resolve_surface_ref,
};
use crate::feature::FeatureReadKey;
use crate::history::HistoryError;
use crate::sketch::{Sketch2D, SketchPlane};
use crate::surfacing::{
    NurbsCurve3D,
    primary_surfaces::{SkinCrownMode, SkinOptions},
};
use oblikovati_api::types::USER_PARAM;
use std::collections::BTreeMap;

#[test]
fn w1_parameter_expression_drives_skin_crown_and_populates_reads() {
    let mut history = empty_history();
    let tok = history.begin("Add panel_width").unwrap();
    let param_id = history
        .edit(&tok, |snap, ids| {
            let pid = ids.allocate()?;
            snap.parameters
                .insert_expression(pid, "panel_width", USER_PARAM, "400 mm")
                .unwrap();
            Ok::<_, HistoryError>(pid)
        })
        .unwrap();
    history.commit(&tok, false).unwrap();

    let mut exprs = BTreeMap::new();
    exprs.insert("crown".into(), "0.05 * panel_width".into());
    let skin_id = commit_surfacing(
        &mut history,
        "HoodSkin",
        SurfacingFeatureDefinition::new_with_refs(
            SurfacingOperation::Skin {
                sections: vec![
                    NurbsCurve3D::line([0.0, 0.0, 0.0], [40.0, 0.0, 0.0]),
                    NurbsCurve3D::line([0.0, 20.0, 0.0], [40.0, 20.0, 0.0]),
                ],
                options: Some(SkinOptions {
                    crown: SkinCrownMode::Absolute(2.0),
                    ..Default::default()
                }),
            },
            SurfacingInputRefs {
                parameter_expressions: exprs,
                ..Default::default()
            },
        )
        .unwrap(),
    );

    let rec = history.snapshot().work_geometry.get(skin_id).unwrap();
    assert!(
        rec.reads()
            .keys()
            .contains(&FeatureReadKey::Parameter(param_id))
    );

    let p400 = resolve_surface_ref(
        history.snapshot(),
        &SurfacingGeometryRef::surface_body("HoodSkin", 0),
    )
    .unwrap();
    assert!((p400.eval(0.5, 0.5)[2].abs() - 2.0).abs() < 1e-4);

    let tok = history.begin("Update panel_width").unwrap();
    history
        .edit(&tok, |snap, _| {
            snap.parameters.set_expression(param_id, "500 mm").unwrap();
            Ok::<_, HistoryError>(())
        })
        .unwrap();
    history.commit(&tok, false).unwrap();

    let p500 = resolve_surface_ref(
        history.snapshot(),
        &SurfacingGeometryRef::surface_body("HoodSkin", 0),
    )
    .unwrap();
    assert!((p500.eval(0.5, 0.5)[2].abs() - 2.5).abs() < 1e-4);
}

#[test]
fn w1_cv_sculpt_supersedes_skin_in_place_and_preserves_normal_offset_on_sketch_edit() {
    let mut history = empty_history();
    let (sk1_id, _) = add_line_sketch(
        &mut history,
        "Sketch1",
        SketchPlane::xy(),
        [0.0, 0.0],
        [10.0, 0.0],
    );
    add_line_sketch(
        &mut history,
        "Sketch2",
        SketchPlane::xy(),
        [0.0, 5.0],
        [10.0, 5.0],
    );
    add_line_sketch(
        &mut history,
        "Sketch3",
        SketchPlane::xy(),
        [0.0, 10.0],
        [10.0, 10.0],
    );

    let curves: Vec<NurbsCurve3D> = ["Sketch1", "Sketch2", "Sketch3"]
        .iter()
        .map(|name| {
            resolve_curve_ref(
                history.snapshot(),
                &SurfacingGeometryRef::sketch_curve(*name, Some(0)),
            )
            .unwrap()
        })
        .collect();
    let skin_id = commit_surfacing(
        &mut history,
        "Skin1",
        SurfacingFeatureDefinition::new_with_refs(
            SurfacingOperation::Skin {
                sections: curves,
                options: Some(SkinOptions {
                    rebuild_spans: Some(2),
                    ..Default::default()
                }),
            },
            SurfacingInputRefs {
                sketch_curve_refs: vec![
                    SurfacingGeometryRef::sketch_curve("Sketch1", Some(0)),
                    SurfacingGeometryRef::sketch_curve("Sketch2", Some(0)),
                    SurfacingGeometryRef::sketch_curve("Sketch3", Some(0)),
                ],
                ..Default::default()
            },
        )
        .unwrap(),
    );

    let base_skin = resolve_surface_ref(
        history.snapshot(),
        &SurfacingGeometryRef::surface_body("Skin1", 0),
    )
    .unwrap();
    let (ui, vi) = (base_skin.poles_u() / 2, base_skin.poles_v() / 2);
    let sculpt_def = SurfacingFeatureDefinition::new_with_refs(
        SurfacingOperation::CvSculpt {
            base_surface: base_skin,
            offsets: vec![CvSculptOffset {
                u_index: ui,
                v_index: vi,
                delta_uvn: [0.0, 0.0, 0.2],
            }],
        },
        SurfacingInputRefs {
            body_refs: vec![SurfacingGeometryRef::surface_body("Skin1", 0)],
            ..Default::default()
        },
    )
    .unwrap();
    let json = serde_json::to_string(&sculpt_def.recipe()).unwrap();
    let rt: SurfacingFeatureRecipe = serde_json::from_str(&json).unwrap();
    assert_eq!(
        SurfacingFeatureDefinition::from_recipe(&rt).unwrap(),
        sculpt_def
    );

    let sculpt_id = commit_surfacing(&mut history, "CvSculpt1", sculpt_def);
    let mut backend = UnifiedW1Backend;
    let eval1 = history
        .snapshot()
        .evaluate_part_features(&mut backend)
        .unwrap();
    assert_eq!(eval1.ordered_bodies().count(), 1);
    assert!(eval1.body(skin_id).is_none() && eval1.body(sculpt_id).is_some());

    // Widen Sketch1 from 10.0 cm -> 16.0 cm
    let tok = history.begin("Widen Sketch1").unwrap();
    history
        .edit(&tok, |snap, _| {
            let old = snap.sketches.get(sk1_id).unwrap().geometry();
            let line = old.lines()[0];
            let mut geom = Sketch2D::default();
            geom.add_point(line.endpoints[0], [0.0, 0.0]).unwrap();
            geom.add_point(line.endpoints[1], [16.0, 0.0]).unwrap();
            geom.add_line(line.id, line.endpoints).unwrap();
            snap.sketches.replace_geometry(sk1_id, geom).unwrap();
            Ok::<_, HistoryError>(())
        })
        .unwrap();
    history.commit(&tok, false).unwrap();

    let (sculpted_after, _) = resolve_surface_body_ref(
        history.snapshot(),
        &SurfacingGeometryRef::surface_body("Skin1", 0),
    )
    .unwrap();
    let max_x = sculpted_after
        .cv_grid
        .iter()
        .flatten()
        .map(|p| p[0])
        .fold(f64::NEG_INFINITY, f64::max);
    assert!(
        (max_x - 16.0).abs() < 1e-4,
        "expected max_x=16, got {max_x}"
    );
    assert!(
        (sculpted_after.cv_grid[ui][vi][2] - 0.2).abs() < 1e-6,
        "CvSculpt1 must preserve +2.0 mm (0.2 cm) normal offset after Sketch1 width edit"
    );
}
