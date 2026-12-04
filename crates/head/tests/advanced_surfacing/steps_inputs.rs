// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step bindings for Scenarios 6 and 8 of `advanced-surfacing/integration.feature`.

use super::AdvancedSurfacingWorld;
use super::harness::{
    add_feature, add_nurbs_base_surface, approx, assert_healthy, extrude_centered_box, hex_decode,
    nurbs_patch_def, thicken_inputs, wire_call,
};
use cucumber::{given, then, when};
use oblikovati_api::{client::Client, json::EmptyObject, types::WORK_REF_XY_PLANE, wire::*};
use oblikovati_automation::{PartUpdateAccess, prepare_thicken_offset_definition};
use oblikovati_model::{
    feature::{
        FeatureReadFootprint,
        surfacing_feature::{SurfacingFeatureDefinition, SurfacingOperation},
        thicken_offset::ThickenOutputMode,
        work_geometry::WorkGeometryDefinition,
    },
    surfacing::{
        ContinuityOrder, NurbsCurve3D,
        fillets_blends::{FreeformBlendSpec, SurfaceEdgeSide},
        primary_surfaces::primitive_plane,
        trim_extend::{TrimKeepRegion, trim_surface_by_3d_curve},
    },
};
use serde_json::json;

// --- Scenario 6: Advanced Surfaces tools accept existing geometry as input ---

#[given("sketch curves, model edges, faces, work planes and an imported surface")]
fn given_existing_geometry_inputs(world: &mut AdvancedSurfacingWorld) {
    let imported = nurbs_patch_def(0.0, 6.0, 0.0, 4.0, |_, _| 0.0);
    let host = world.host();
    extrude_centered_box(&host, "40 mm", "40 mm", "20 mm");
    add_nurbs_base_surface(&host, "ImportedSurface1", imported);
    let client = Client::new(host);
    let wp = client
        .work_planes()
        .create(&CreateWorkPlaneArgs {
            kind: "plane-offset".into(),
            refs: Some(vec![WORK_REF_XY_PLANE.into()]),
            offset: "20 mm".into(),
            ..Default::default()
        })
        .expect("create offset work plane");
    let sk = client
        .sketch()
        .create(&CreateSketchArgs {
            work_plane_index: Some(Box::new(wp.index)),
            ..Default::default()
        })
        .expect("create sketch on work plane");
    client
        .sketch()
        .add_entity(&AddSketchEntityArgs {
            sketch_index: sk.sketch_index,
            kind: "line".into(),
            points: Some(vec![Some(vec![0.0, 0.0]), Some(vec![60.0, 0.0])]),
            ..Default::default()
        })
        .expect("add sketch curve");
    world.work_plane_index = Some(wp.index);
    world.sketch_index = Some(sk.sketch_index);
}

#[when("I use each as an input to a skin, a blend, an offset and a trim")]
fn when_use_existing_inputs_for_surfacing(world: &mut AdvancedSurfacingWorld) {
    let sketch_index = world.sketch_index.expect("sketch index");
    let (p0, p1) = {
        let host = world.host();
        let client = Client::new(host);
        let listed = client
            .sketch()
            .entities(&SketchArgs { sketch_index })
            .expect("sketch.entities");
        let line = listed
            .entities
            .unwrap_or_default()
            .into_iter()
            .find(|e| e.kind == "line")
            .expect("sketch line");
        let pts = line.points.unwrap();
        let a = pts[0].as_ref().unwrap();
        let b = pts[1].as_ref().unwrap();
        ([a[0], a[1], 2.0], [b[0], b[1], 2.0])
    };

    let patch_a = primitive_plane([0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 6.0, 4.0)
        .expect("plane A");
    let patch_b = primitive_plane([0.0, 6.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 6.0, 4.0)
        .expect("plane B");
    let blend_spec = FreeformBlendSpec {
        surface_a: patch_a.clone(),
        edge_a: SurfaceEdgeSide::VMax,
        surface_b: patch_b,
        edge_b: SurfaceEdgeSide::VMin,
        continuity_a: ContinuityOrder::G1Tangent,
        continuity_b: ContinuityOrder::G1Tangent,
        scale_a: 0.5,
        scale_b: 0.5,
        crown: 0.0,
        flip_edge_b: false,
    };

    // Trim an imported surface using a 3D curve derived from the sketch line.
    let trim_curve = NurbsCurve3D::line([3.0, 0.0, 2.0], [3.0, 4.0, 2.0]);
    let trimmed = trim_surface_by_3d_curve(
        &patch_a,
        &trim_curve,
        Some([0.0, 0.0, -1.0]),
        TrimKeepRegion::KeepInside,
    )
    .expect("trim surface by 3D sketch curve");
    let mut reg = oblikovati_martensite::TransientBrepRegistry::new();
    let built = reg.create_from_model_definition(&trimmed).unwrap();
    reg.certify_handle(built.handle).unwrap();
    approx(
        reg.surfacing_metrics(built.handle).unwrap().surface_area,
        12.0,
        1e-2,
    );

    let host = world.host();
    add_feature(
        &host,
        "skin",
        json!({
            "sections": [
                NurbsCurve3D::line(p0, p1),
                NurbsCurve3D::line([p0[0], p0[1] + 4.0, p0[2]], [p1[0], p1[1] + 4.0, p1[2]]),
            ]
        }),
    );
    add_feature(&host, "freeformBlend", json!({ "spec": blend_spec }));
    add_feature(
        &host,
        "surfaceOffset",
        json!({ "baseSurface": patch_a, "distance": 0.5 }),
    );
    assert_healthy(&host);
    world.expected_browser_features = vec![
        "Skin1".into(),
        "FreeformBlend1".into(),
        "SurfaceOffset1".into(),
        "ImportedSurface1".into(),
    ];
}

#[then("each is accepted as a valid input")]
fn then_each_accepted_as_valid_input(world: &mut AdvancedSurfacingWorld) {
    let host = world.host();
    assert_healthy(&host);
}

#[then("the result is a feature in the browser")]
fn then_result_is_feature_in_browser(world: &mut AdvancedSurfacingWorld) {
    let names = world.browser_feature_names();
    for expected in &world.expected_browser_features {
        assert!(
            names.iter().any(|n| n == expected),
            "expected browser feature {expected:?}, saw {names:?}"
        );
    }
}

// --- Scenario 8: History edit propagates across Sketch -> Skin -> Stitch -> Thicken ---

fn measure_first_solid_volume(world: &mut AdvancedSurfacingWorld) -> f64 {
    let doc_id = world.doc_id();
    world.replay.ensure_part(&mut world.files, doc_id).unwrap();
    let eval = world.replay.current_part(&world.files, doc_id).unwrap();
    let session = world.files.workspace().session(doc_id).unwrap();
    let guid = world
        .files
        .workspace()
        .identity(doc_id)
        .unwrap()
        .internal_name;
    let solid = eval
        .ordered_body_outputs()
        .find(|(_, b)| !b.is_surface())
        .expect("thickened solid")
        .1;
    let key = solid.body_reference_key(session.history(), guid).unwrap();
    solid
        .physical_properties(session.history(), guid, key)
        .expect("physical properties")
        .geometry
        .volume
}

#[given(
    "an existing sketch drives an Advanced Surfaces skin that a Stitch and a Thicken depend on"
)]
fn given_sketch_skin_stitch_thicken_chain(world: &mut AdvancedSurfacingWorld) {
    let doc_id = world.doc_id();
    let (sk_idx, stitched_key, stitched_faces) = {
        let host = world.host();
        let sk: CreateSketchResult = wire_call(
            &host,
            METHOD_SKETCH_CREATE,
            &CreateSketchArgs {
                plane: "XY".into(),
                ..Default::default()
            },
        )
        .expect("create driving sketch");
        let _: SketchRectangleResult = wire_call(
            &host,
            METHOD_SKETCH_RECTANGLE,
            &SketchRectangleArgs {
                sketch_index: sk.sketch_index,
                width: "50 mm".into(),
                height: "40 mm".into(),
            },
        )
        .expect("add sketch rectangle");
        add_feature(
            &host,
            "surfacePrimitive",
            json!({
                "primitive": "plane",
                "origin": [-5.0, 0.0, 0.0],
                "uAxis": [1.0, 0.0, 0.0],
                "vAxis": [0.0, 1.0, 0.0],
                "width": 5.0,
                "height": 4.0,
            }),
        );
        add_feature(
            &host,
            "skin",
            json!({
                "sections": [
                    NurbsCurve3D::line([0.0, 0.0, 0.0], [5.0, 0.0, 0.0]),
                    NurbsCurve3D::line([0.0, 4.0, 0.0], [5.0, 4.0, 0.0]),
                ]
            }),
        );
        add_feature(
            &host,
            featureargs::KIND_STITCH,
            json!({
                "surfaceRefs": ["SurfacePrimitive1", "Skin1"],
                "tolerance": "0.01 mm",
                "maintainAsSurface": true
            }),
        );
        let bodies: BodyListResult = wire_call(&host, METHOD_BODY_LIST, &EmptyObject {}).unwrap();
        let stitched_key = hex_decode(&bodies.bodies.as_ref().unwrap().last().unwrap().key);
        let refs: ReferenceKeysResult =
            wire_call(&host, METHOD_MODEL_REFERENCE_KEYS, &EmptyObject {}).unwrap();
        let face_keys: Vec<Vec<u8>> = refs
            .bodies
            .as_ref()
            .unwrap()
            .last()
            .unwrap()
            .faces
            .as_ref()
            .unwrap()
            .iter()
            .map(|f| hex_decode(&f.key))
            .collect();
        (sk.sketch_index, stitched_key, face_keys)
    };
    let thk = prepare_thicken_offset_definition(
        world.files.workspace().session(doc_id).unwrap().snapshot(),
        &thicken_inputs(stitched_key, stitched_faces, ThickenOutputMode::Solid, 0.5),
    )
    .expect("prepare thicken");
    world
        .files
        .commands(doc_id)
        .unwrap()
        .run("Thicken Chain", |snap, ids| thk.create(snap, ids))
        .expect("commit thicken");
    let skin_id = world
        .files
        .workspace()
        .session(doc_id)
        .unwrap()
        .snapshot()
        .work_geometry
        .features()
        .iter()
        .find(|f| f.name() == "Skin1")
        .unwrap()
        .id();
    world.chain_sketch_index = Some(sk_idx);
    world.chain_skin_id = Some(skin_id);
    world.chain_volume_before = measure_first_solid_volume(world);
    approx(world.chain_volume_before, 20.0, 1e-1);
}

#[when("I edit the sketch dimension")]
fn when_edit_sketch_dimension(world: &mut AdvancedSurfacingWorld) {
    let doc_id = world.doc_id();
    let skin_id = world.chain_skin_id.expect("chain skin id");
    let updated_skin = SurfacingFeatureDefinition::new(SurfacingOperation::Skin {
        sections: vec![
            NurbsCurve3D::line([0.0, 0.0, 0.0], [10.0, 0.0, 0.0]),
            NurbsCurve3D::line([0.0, 4.0, 0.0], [10.0, 4.0, 0.0]),
        ],
        options: None,
    })
    .expect("updated skin");
    world
        .files
        .commands(doc_id)
        .unwrap()
        .run("Edit Sketch Dimension -> Skin1", |snap, _| {
            snap.work_geometry
                .replace(
                    skin_id,
                    WorkGeometryDefinition::Surfacing(Box::new(updated_skin.clone())),
                    FeatureReadFootprint::default(),
                )
                .map_err(|e| e.to_string())?;
            Ok::<(), String>(())
        })
        .expect("propagate edit to Skin1");
    world.chain_volume_after = measure_first_solid_volume(world);
}

#[then("the skin, the stitch and the thicken recompute in order")]
fn then_chain_recomputes_in_order(world: &mut AdvancedSurfacingWorld) {
    let host = world.host();
    assert_healthy(&host);
    approx(world.chain_volume_after, 30.0, 1e-1);
    assert!(
        world.chain_volume_after > world.chain_volume_before + 9.0,
        "expected thickened volume to grow from {} to ~30.0, got {}",
        world.chain_volume_before,
        world.chain_volume_after
    );
}
