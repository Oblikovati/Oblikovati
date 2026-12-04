// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step bindings for Scenario 7 of `advanced-surfacing/integration.feature`.

use super::AdvancedSurfacingWorld;
use super::harness::{
    add_feature, approx, assert_healthy, extrude_centered_box, hex_decode, thicken_inputs,
    wire_call,
};
use cucumber::{then, when};
use oblikovati_api::{client::Client, json::EmptyObject, types::WORK_REF_XY_PLANE, wire::*};
use oblikovati_automation::{
    FilletEdgeSetInput, FilletV2Inputs, MirrorInputs, PartUpdateAccess, RectangularPatternInputs,
    SculptFeatureInputs, prepare_fillet_v2, prepare_mirror_definition,
    prepare_rectangular_pattern_definition, prepare_sculpt_definition,
    prepare_thicken_offset_definition,
};
use oblikovati_martensite::TransientBrepRegistry;
use oblikovati_model::{
    feature::{
        fillet_options::{FilletAdvancedOptions, FilletContinuity, FilletMode},
        mirror::{MirrorComputeMethod, MirrorMode, MirrorSolidOperation},
        rectangular_pattern::{
            PatternCreationMethod, PatternOrientation, PatternTargetMode, RectangularDistribution,
        },
        sculpt::{SculptOperation, SculptSurfaceSelection, SculptSurfaceSide},
        thicken_offset::ThickenOutputMode,
    },
    surfacing::{
        NurbsCurve3D,
        primary_surfaces::primitive_plane,
        trim_extend::{TrimKeepRegion, trim_surface_by_3d_curve},
    },
};
use serde_json::json;
use std::collections::BTreeSet;

#[when("I trim, thicken, fillet, mirror, pattern, combine, measure and section it")]
fn when_run_all_downstream_tools_on_surface(world: &mut AdvancedSurfacingWorld) {
    let doc_id = world.doc_id();

    // 1. Section (projectCutEdges) on the sloped Skin1 surface body already in the part.
    {
        let host = world.host();
        let client = Client::new(host);
        let wp = client
            .work_planes()
            .create(&CreateWorkPlaneArgs {
                kind: "plane-offset".into(),
                refs: Some(vec![WORK_REF_XY_PLANE.into()]),
                offset: "10 mm".into(),
                ..Default::default()
            })
            .expect("section plane");
        let sk = client
            .sketch()
            .create(&CreateSketchArgs {
                work_plane_index: Some(Box::new(wp.index)),
                ..Default::default()
            })
            .expect("section sketch");
        let proj = client
            .sketch()
            .project_cut_edges(&ProjectCutEdgesArgs {
                sketch_index: sk.sketch_index,
            })
            .expect("section projectCutEdges");
        assert!(proj.healthy && !proj.created.unwrap_or_default().is_empty());
    }
    world.downstream_completed.push("section");

    // 2. Trim a planar NURBS surface with a 3D curve and verify certification + area.
    let patch = primitive_plane([0.0; 3], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], 10.0, 4.0).unwrap();
    let trim_curve = NurbsCurve3D::line([4.0, 0.0, 2.0], [4.0, 4.0, 2.0]);
    let trimmed = trim_surface_by_3d_curve(
        &patch,
        &trim_curve,
        Some([0.0, 0.0, -1.0]),
        TrimKeepRegion::KeepInside,
    )
    .expect("trim surface");
    let mut reg = TransientBrepRegistry::new();
    let built = reg.create_from_model_definition(&trimmed).unwrap();
    reg.certify_handle(built.handle).unwrap();
    approx(
        reg.surfacing_metrics(built.handle).unwrap().surface_area,
        16.0,
        1e-2,
    );
    world.downstream_completed.push("trim");

    // 3. Add Skin2 + Skin3 sharing an edge, Stitch -> Thicken -> Fillet -> Measure.
    let (skin_id, skin_key, stitched_key, stitched_faces) = {
        let host = world.host();
        add_feature(
            &host,
            "skin",
            json!({
                "sections": [
                    NurbsCurve3D::line([10.0, 0.0, 0.0], [15.0, 0.0, 0.0]),
                    NurbsCurve3D::line([10.0, 4.0, 0.0], [15.0, 4.0, 0.0]),
                ]
            }),
        );
        let bodies: BodyListResult = wire_call(&host, METHOD_BODY_LIST, &EmptyObject {}).unwrap();
        let skin_key = hex_decode(&bodies.bodies.as_ref().unwrap().last().unwrap().key);
        add_feature(
            &host,
            "skin",
            json!({
                "sections": [
                    NurbsCurve3D::line([15.0, 0.0, 0.0], [15.0, 0.0, 4.0]),
                    NurbsCurve3D::line([15.0, 4.0, 0.0], [15.0, 4.0, 4.0]),
                ]
            }),
        );
        add_feature(
            &host,
            featureargs::KIND_STITCH,
            json!({
                "surfaceRefs": ["Skin2", "Skin3"],
                "tolerance": "0.01 mm",
                "maintainAsSurface": true
            }),
        );
        let bodies2: BodyListResult = wire_call(&host, METHOD_BODY_LIST, &EmptyObject {}).unwrap();
        let stitched_key = hex_decode(&bodies2.bodies.as_ref().unwrap().last().unwrap().key);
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
        drop(host);
        let skin_id = world
            .files
            .workspace()
            .session(doc_id)
            .unwrap()
            .snapshot()
            .work_geometry
            .features()
            .iter()
            .find(|f| f.name() == "Skin2")
            .unwrap()
            .id();
        (skin_id, skin_key, stitched_key, face_keys)
    };

    // 4. Thicken stitched L-shell into a solid.
    let thk = prepare_thicken_offset_definition(
        world.files.workspace().session(doc_id).unwrap().snapshot(),
        &thicken_inputs(stitched_key, stitched_faces, ThickenOutputMode::Solid, 0.5),
    )
    .expect("prepare thicken");
    world
        .files
        .commands(doc_id)
        .unwrap()
        .run("Thicken", |snap, ids| thk.create(snap, ids))
        .expect("commit thicken");
    world.downstream_completed.push("thicken");

    // 5. Fillet shared edge of thickened solid.
    let (thick_key, edge_key) = {
        let host = world.host();
        let bodies: BodyListResult = wire_call(&host, METHOD_BODY_LIST, &EmptyObject {}).unwrap();
        let thick_key = hex_decode(&bodies.bodies.as_ref().unwrap().last().unwrap().key);
        let refs: ReferenceKeysResult =
            wire_call(&host, METHOD_MODEL_REFERENCE_KEYS, &EmptyObject {}).unwrap();
        let thick_body = refs.bodies.as_ref().unwrap().last().unwrap();
        let edge = thick_body
            .edges
            .as_ref()
            .unwrap()
            .iter()
            .find(|e| {
                let p = e.point.as_ref().unwrap();
                (p[0] - 15.0).abs() < 0.1 && (p[1] - 2.0).abs() < 0.6 && p[2].abs() < 0.1
            })
            .expect("shared edge for fillet");
        (thick_key, hex_decode(&edge.key))
    };
    let fil = prepare_fillet_v2(
        world.files.workspace().session(doc_id).unwrap().snapshot(),
        &FilletV2Inputs {
            body: thick_key,
            mode: FilletMode::default(),
            continuity: FilletContinuity::Tangent,
            smooth_radius_transition: false,
            edge_sets: vec![FilletEdgeSetInput {
                edges: vec![edge_key],
                radius: "1.0 mm".into(),
            }],
            variable_points: Vec::new(),
            corner_setback: None,
            advanced: FilletAdvancedOptions::default(),
        },
    )
    .expect("prepare fillet");
    world
        .files
        .commands(doc_id)
        .unwrap()
        .run("Fillet", |snap, ids| fil.create(snap, ids))
        .expect("commit fillet");
    world.downstream_completed.push("fillet");

    // 6. Mirror Skin2.
    let mir = prepare_mirror_definition(
        world.files.workspace().session(doc_id).unwrap().snapshot(),
        &MirrorInputs {
            mode: MirrorMode::Solid,
            sources: Vec::new(),
            target_body: Some(skin_key),
            origin: [0.0; 3],
            normal: [1.0, 0.0, 0.0],
            plane_ref: None,
            remove_original: false,
            solid_operation: MirrorSolidOperation::NewSolid,
            compute_method: MirrorComputeMethod::Identical,
            included_surfaces: Vec::new(),
        },
    )
    .expect("prepare mirror");
    world
        .files
        .commands(doc_id)
        .unwrap()
        .run("Mirror", |snap, ids| mir.create(snap, ids))
        .expect("commit mirror");
    world.downstream_completed.push("mirror");

    // 7. Rectangular pattern Skin2.
    let pat = prepare_rectangular_pattern_definition(
        world.files.workspace().session(doc_id).unwrap().snapshot(),
        &RectangularPatternInputs {
            mode: PatternTargetMode::Solid,
            sources: vec![skin_id],
            direction_axes: [None, None],
            direction_vectors: [Some([0.0, 1.0, 0.0]), None],
            direction_reversed: [false, false],
            counts: [2, 1],
            distances: ["60 mm".into(), "0 mm".into()],
            distribution: [
                RectangularDistribution::Spacing,
                RectangularDistribution::Spacing,
            ],
            mid_plane: [false, false],
            irregular: [Vec::new(), Vec::new()],
            creation_method: PatternCreationMethod::Identical,
            orientation: PatternOrientation::Identical,
            boundary: None,
            suppressed: BTreeSet::new(),
        },
    )
    .expect("prepare pattern");
    world
        .files
        .commands(doc_id)
        .unwrap()
        .run("Pattern", |snap, ids| pat.create(snap, ids))
        .expect("commit pattern");
    world.downstream_completed.push("pattern");

    // 8. Combine / Sculpt: cut an extruded solid with a Skin surface.
    let (solid_key, cut_surf_key) = {
        let host = world.host();
        extrude_centered_box(&host, "40 mm", "40 mm", "30 mm");
        let b1: BodyListResult = wire_call(&host, METHOD_BODY_LIST, &EmptyObject {}).unwrap();
        let solid_key = hex_decode(&b1.bodies.as_ref().unwrap().last().unwrap().key);
        add_feature(
            &host,
            "skin",
            json!({
                "sections": [
                    NurbsCurve3D::line([-5.0, -5.0, 1.5], [10.0, -5.0, 1.5]),
                    NurbsCurve3D::line([-5.0, 10.0, 1.5], [10.0, 10.0, 1.5]),
                ]
            }),
        );
        let b2: BodyListResult = wire_call(&host, METHOD_BODY_LIST, &EmptyObject {}).unwrap();
        let surf_key = hex_decode(&b2.bodies.as_ref().unwrap().last().unwrap().key);
        (solid_key, surf_key)
    };
    let sculpt = prepare_sculpt_definition(
        world.files.workspace().session(doc_id).unwrap().snapshot(),
        &SculptFeatureInputs {
            operation: SculptOperation::Remove,
            surfaces: vec![SculptSurfaceSelection {
                body: cut_surf_key,
                side: SculptSurfaceSide::Direction1,
            }],
            target_solid: Some(solid_key),
        },
    )
    .expect("prepare sculpt");
    world
        .files
        .commands(doc_id)
        .unwrap()
        .run("Sculpt", |snap, ids| sculpt.create(snap, ids))
        .expect("commit sculpt");
    world.downstream_completed.push("combine");

    // 9. Measure physical properties of the resulting solid.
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
        .expect("solid for measure")
        .1;
    let key = solid.body_reference_key(session.history(), guid).unwrap();
    let props = solid
        .physical_properties(session.history(), guid, key)
        .expect("measure physical properties");
    assert!(props.geometry.volume > 0.0);
    world.downstream_completed.push("measure");
}

#[then("each existing tool completes without a special mode")]
fn then_each_downstream_tool_completed(world: &mut AdvancedSurfacingWorld) {
    assert_eq!(
        world.downstream_completed.len(),
        8,
        "expected all 8 downstream tools to complete: {:?}",
        world.downstream_completed
    );
    let host = world.host();
    assert_healthy(&host);
}

#[then("the browser shows ordinary features for each")]
fn then_browser_shows_ordinary_features(world: &mut AdvancedSurfacingWorld) {
    let names = world.browser_feature_names();
    for prefix in [
        "Thicken",
        "Fillet",
        "Mirror",
        "Rectangular Pattern",
        "Sculpt",
    ] {
        assert!(
            names.iter().any(|n| n.starts_with(prefix)),
            "expected ordinary browser feature starting with {prefix:?}, saw {names:?}"
        );
    }
}
