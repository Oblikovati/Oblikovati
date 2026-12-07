// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step bindings for Scenario 4 of `advanced-surfacing/integration.feature`
//! (Stable ID references survive renaming upstream sketches and features in the Model Browser).

use super::AdvancedSurfacingWorld;
use super::harness::{add_feature, assert_healthy};
use cucumber::{given, then, when};
use oblikovati_api::{client::Client, wire::*};
use oblikovati_automation::PartUpdateAccess;
use oblikovati_model::{
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{
            SurfaceTrimTool, SurfacingFeatureDefinition, SurfacingGeometryRef, SurfacingInputRefs,
            SurfacingOperation,
        },
    },
    surfacing::{
        ContinuityOrder, NurbsCurve3D,
        fillets_blends::{FilletTrimType, SurfaceFilletMode, SurfaceFilletSpec},
        primary_surfaces::{NurbsSurfacePatch, primitive_plane},
        trim_extend::TrimKeepRegion,
    },
};
use serde_json::json;

#[given(r#"a 2D sketch "Sketch1" and a 3D curve "Crv1" driving a Skin feature "Skin1""#)]
fn given_sketch1_and_crv1_driving_skin1(world: &mut AdvancedSurfacingWorld) {
    let doc_id = world.doc_id();
    let (sk_idx, width_param, sketch_id) = {
        let host = world.host();
        let client = Client::new(host);
        let sk = client
            .sketch()
            .create(&CreateSketchArgs {
                plane: "XY".into(),
                ..Default::default()
            })
            .expect("create Sketch1");
        let line = client
            .sketch()
            .add_entity(&AddSketchEntityArgs {
                sketch_index: sk.sketch_index,
                kind: "line".into(),
                points: Some(vec![Some(vec![0.0, 0.0]), Some(vec![5.0, 0.0])]),
                ..Default::default()
            })
            .expect("add line to Sketch1");
        let pts = line.point_i_ds.as_deref().expect("line point_i_ds");
        client
            .constrain()
            .add(&AddConstraintArgs {
                sketch_index: sk.sketch_index,
                kind: "fix".into(),
                entities: Some(vec![pts[0]]),
                ..Default::default()
            })
            .expect("fix start");
        client
            .constrain()
            .add(&AddConstraintArgs {
                sketch_index: sk.sketch_index,
                kind: "horizontal".into(),
                entities: Some(vec![line.entity_id]),
                ..Default::default()
            })
            .expect("horizontal");
        let dim = client
            .dimension()
            .add(&AddDimensionArgs {
                sketch_index: sk.sketch_index,
                kind: "distance".into(),
                entities: Some(vec![pts[0], pts[1]]),
                expression: "50 mm".into(),
                orientation: "horizontal".into(),
                ..Default::default()
            })
            .expect("add Sketch1 width dimension");
        drop(client);
        let crv1 = NurbsCurve3D::line([0.0, 6.0, 0.0], [5.0, 6.0, 0.0]);
        let host2 = world.host();
        add_feature(
            &host2,
            "curve3d",
            json!({ "name": "Crv1", "mode": "cv", "curve": crv1 }),
        );
        drop(host2);
        let sid = world
            .files
            .workspace()
            .session(doc_id)
            .unwrap()
            .snapshot()
            .sketches
            .sketches()[sk.sketch_index as usize]
            .id();
        (sk.sketch_index, dim.parameter, sid)
    };
    let crv1_id = world
        .files
        .workspace()
        .session(doc_id)
        .unwrap()
        .snapshot()
        .work_geometry
        .features()
        .iter()
        .find(|f| f.name() == "Crv1")
        .expect("Crv1 feature")
        .id();
    let skin_def = SurfacingFeatureDefinition::new_with_refs(
        SurfacingOperation::Skin {
            sections: vec![
                NurbsCurve3D::line([0.0, 0.0, 0.0], [5.0, 0.0, 0.0]),
                NurbsCurve3D::line([0.0, 6.0, 0.0], [5.0, 6.0, 0.0]),
            ],
            options: None,
        },
        SurfacingInputRefs {
            sketch_curve_refs: vec![
                SurfacingGeometryRef::SketchCurve {
                    sketch: "Sketch1".into(),
                    sketch_id: Some(sketch_id),
                    entity_index: Some(0),
                    reference_key: None,
                },
                SurfacingGeometryRef::ModelEdge {
                    feature: "Crv1".into(),
                    feature_id: Some(crv1_id),
                    edge_index: 0,
                    reference_key: None,
                },
            ],
            ..Default::default()
        },
    )
    .expect("Skin1 def with stable IDs");
    let skin_id = world
        .files
        .commands(doc_id)
        .unwrap()
        .run("Create Skin1", |snap, ids| {
            snap.create_surfacing_feature("Skin1", skin_def.clone(), ids)
                .map_err(|e| e.to_string())
        })
        .expect("commit Skin1");
    world.rename_sketch_idx = Some(sk_idx);
    world.rename_width_param = Some(width_param);
    world.rename_skin_id = Some(skin_id);
    world.rename_skin_width_before = 5.0;
}

#[given(r#"a Trim feature and a Surface Fillet feature referencing "Skin1""#)]
fn given_trim_and_fillet_referencing_skin1(world: &mut AdvancedSurfacingWorld) {
    let doc_id = world.doc_id();
    let skin_id = world.rename_skin_id.expect("Skin1 id");
    let base_patch = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 5.0, 6.0).unwrap();
    let wall_patch = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], 5.0, 6.0).unwrap();
    let trim_def = SurfacingFeatureDefinition::new_with_refs(
        SurfacingOperation::TrimSurface {
            base_surface: base_patch.clone(),
            base_body: None,
            tool: SurfaceTrimTool::UvLoop {
                uv_loop: vec![[0.2, 0.2], [0.8, 0.2], [0.8, 0.8], [0.2, 0.8]],
            },
            keep: TrimKeepRegion::KeepOutside,
        },
        SurfacingInputRefs {
            body_refs: vec![SurfacingGeometryRef::SurfaceBody {
                feature: "Skin1".into(),
                feature_id: Some(skin_id),
                face_index: 0,
                reference_key: None,
            }],
            ..Default::default()
        },
    )
    .expect("Trim def referencing Skin1 by FeatureId");
    let fillet_def = SurfacingFeatureDefinition::new_with_refs(
        SurfacingOperation::SurfaceFillet {
            spec: Box::new(SurfaceFilletSpec {
                surface_a: base_patch,
                surface_b: wall_patch,
                mode: SurfaceFilletMode::Circular,
                radius: 0.5,
                radius_law: None,
                form_factor: 1.0,
                continuity: ContinuityOrder::G1Tangent,
                trim_type: FilletTrimType::None,
                flip_normal_a: false,
                flip_normal_b: true,
                u_samples: 7,
            }),
        },
        SurfacingInputRefs {
            body_refs: vec![SurfacingGeometryRef::SurfaceBody {
                feature: "Skin1".into(),
                feature_id: Some(skin_id),
                face_index: 0,
                reference_key: None,
            }],
            ..Default::default()
        },
    )
    .expect("SurfaceFillet def referencing Skin1 by FeatureId");
    let (trim_id, fillet_id) = world
        .files
        .commands(doc_id)
        .unwrap()
        .run("Create Trim & Fillet referencing Skin1", |snap, ids| {
            let tid = snap
                .create_surfacing_feature("Trim1", trim_def.clone(), ids)
                .map_err(|e| e.to_string())?;
            let fid = snap
                .create_surfacing_feature("SurfaceFillet1", fillet_def.clone(), ids)
                .map_err(|e| e.to_string())?;
            Ok::<_, String>((tid, fid))
        })
        .expect("commit Trim1 and SurfaceFillet1");
    world.rename_trim_id = Some(trim_id);
    world.rename_fillet_id = Some(fillet_id);
    let host = world.host();
    assert_healthy(&host);
}

#[when(r#"I rename "Sketch1" to "NoseProfile" and "Skin1" to "HoodOuter" in the Model Browser"#)]
fn when_rename_sketch1_and_skin1_in_browser(world: &mut AdvancedSurfacingWorld) {
    let doc_id = world.doc_id();
    let sk_idx = world.rename_sketch_idx.expect("Sketch1 index") as usize;
    let skin_id = world.rename_skin_id.expect("Skin1 id");
    let sketch_id = world
        .files
        .workspace()
        .session(doc_id)
        .unwrap()
        .snapshot()
        .sketches
        .sketches()[sk_idx]
        .id();
    world
        .files
        .commands(doc_id)
        .unwrap()
        .run("Rename Sketch1 and Skin1", |snap, _| {
            snap.sketches
                .rename(sketch_id, "NoseProfile")
                .map_err(|e| e.to_string())?;
            snap.work_geometry
                .rename(skin_id, "HoodOuter")
                .map_err(|e| e.to_string())?;
            Ok::<(), String>(())
        })
        .expect("rename Sketch1 -> NoseProfile and Skin1 -> HoodOuter");
}

#[when(r#"I modify a dimension in "NoseProfile""#)]
fn when_modify_dimension_in_nose_profile(world: &mut AdvancedSurfacingWorld) {
    let sk_idx = world.rename_sketch_idx.expect("NoseProfile sketch index");
    let param = world
        .rename_width_param
        .clone()
        .expect("NoseProfile width parameter");
    let host = world.host();
    let client = Client::new(host);
    client
        .parameters()
        .set(&ParameterSetArgs {
            name: param,
            expression: "90 mm".into(),
            ..Default::default()
        })
        .expect("update NoseProfile width dimension to 90 mm");
    let _ = client.sketch().solve(&SketchArgs {
        sketch_index: sk_idx,
    });
    client
        .documents()
        .update(&UpdateDocumentArgs::default())
        .expect("recompute after NoseProfile dimension edit");
}

#[then(
    r#""HoodOuter", the Trim feature and the Surface Fillet feature recompute cleanly without broken references"#
)]
fn then_hood_outer_trim_fillet_recompute_cleanly(world: &mut AdvancedSurfacingWorld) {
    let doc_id = world.doc_id();
    let skin_id = world.rename_skin_id.expect("HoodOuter id");
    let trim_id = world.rename_trim_id.expect("Trim1 id");
    let fillet_id = world.rename_fillet_id.expect("SurfaceFillet1 id");
    world.replay.ensure_part(&mut world.files, doc_id).unwrap();
    let snap = world.files.workspace().session(doc_id).unwrap().snapshot();
    assert!(
        snap.sketches
            .sketches()
            .iter()
            .any(|s| s.name() == "NoseProfile"),
        "expected renamed sketch NoseProfile"
    );
    let names = world.browser_feature_names();
    assert!(names.iter().any(|n| n == "HoodOuter"), "saw {names:?}");
    assert!(names.iter().any(|n| n == "Trim1"), "saw {names:?}");
    assert!(names.iter().any(|n| n == "SurfaceFillet1"), "saw {names:?}");

    for id in [skin_id, trim_id, fillet_id] {
        let rec = snap.work_geometry.get(id).expect("feature exists");
        let PartFeatureDefinition::Surfacing(def) = rec.definition() else {
            panic!("expected Surfacing feature");
        };
        let resolved = def
            .resolve_with_snapshot(snap, Some(id))
            .expect("stable ID ref must resolve cleanly after rename");
        if id == skin_id {
            let patch: NurbsSurfacePatch = resolved.build_patch().expect("recomputed HoodOuter");
            assert!(
                patch.eval(1.0, 0.0)[0] > 8.5,
                "HoodOuter width must grow from 5.0 cm to 9.0 cm after NoseProfile edit, got {:?}",
                patch.eval(1.0, 0.0)
            );
            assert!(patch.eval(1.0, 0.0)[0] > world.rename_skin_width_before + 3.0);
        }
    }
    let host = world.host();
    assert_healthy(&host);
}
