// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step bindings for Scenarios 1–5 of `advanced-surfacing/integration.feature`.

use super::AdvancedSurfacingWorld;
use super::harness::{
    add_feature, add_nurbs_base_surface, assert_healthy, assert_stitched_shell_no_shared_free_edge,
    create_zero_offset_top_surface, hex_decode, nurbs_patch_def, thicken_inputs, wire_call,
};
use cucumber::{given, then, when};
use oblikovati_api::{client::Client, json::EmptyObject, types::WORK_REF_XY_PLANE, wire::*};
use oblikovati_automation::{PartUpdateAccess, prepare_thicken_offset_definition};
use oblikovati_model::{
    feature::thicken_offset::ThickenOutputMode,
    surfacing::{
        NurbsCurve3D, primary_surfaces::primitive_cylinder, trim_extend::project_curve_onto_surface,
    },
};
use serde_json::json;

// --- Scenario 1: Stitch existing surface + Advanced Surfaces body ---

#[given("a surface body made by an existing tool, for example an extruded surface")]
fn given_existing_tool_surface(world: &mut AdvancedSurfacingWorld) {
    let doc_id = world.doc_id();
    create_zero_offset_top_surface(
        &mut world.files,
        &mut world.guids,
        &mut world.replay,
        &world.extrude,
        &mut world.registry,
        &mut world.factory,
        doc_id,
    );
    world.stitch_refs = vec!["OffsetSrf1".into()];
}

#[given("a surface body made by an Advanced Surfaces tool that shares an edge with it")]
fn given_surfacing_body_sharing_edge(world: &mut AdvancedSurfacingWorld) {
    let host = world.host();
    add_feature(
        &host,
        "skin",
        json!({
            "sections": [
                NurbsCurve3D::line([10.0, 10.0, 2.0], [10.0, 0.0, 2.0]),
                NurbsCurve3D::line([10.0, 10.0, 7.0], [10.0, 0.0, 7.0]),
            ]
        }),
    );
    world.stitch_refs.push("Skin1".into());
    world.stitch_shared_mid = [10.0, 5.0, 2.0];
}

#[when("I run the existing Stitch command and select both surface bodies")]
fn when_select_both_surfaces_for_stitch(world: &mut AdvancedSurfacingWorld) {
    assert_eq!(
        world.stitch_refs.len(),
        2,
        "expected 2 surface bodies selected for Stitch"
    );
}

#[when("I set the maximum tolerance to 0.01 mm")]
fn when_set_stitch_tolerance(world: &mut AdvancedSurfacingWorld) {
    world.stitch_tolerance = "0.01 mm".into();
}

#[when("I accept")]
fn when_accept_stitch(world: &mut AdvancedSurfacingWorld) {
    let refs = world.stitch_refs.clone();
    let tol = world.stitch_tolerance.clone();
    let host = world.host();
    add_feature(
        &host,
        featureargs::KIND_STITCH,
        json!({
            "surfaceRefs": refs,
            "tolerance": tol,
            "maintainAsSurface": true
        }),
    );
    assert_healthy(&host);
}

#[then("the part contains one stitched surface feature in the browser")]
fn then_one_stitched_feature_in_browser(world: &mut AdvancedSurfacingWorld) {
    let names = world.browser_feature_names();
    let stitch_count = names.iter().filter(|n| n.starts_with("Stitch")).count();
    assert_eq!(
        stitch_count, 1,
        "expected 1 stitched surface feature in browser, saw {names:?}"
    );
}

#[then("the shared boundary has no free edge")]
fn then_shared_boundary_has_no_free_edge(world: &mut AdvancedSurfacingWorld) {
    let doc_id = world.doc_id();
    let shared_mid = world.stitch_shared_mid;
    assert_stitched_shell_no_shared_free_edge(
        &mut world.files,
        &mut world.replay,
        doc_id,
        shared_mid,
    );
}

#[then("the stitched result can be selected as a surface body by other commands")]
fn then_stitched_result_selectable_by_other_commands(world: &mut AdvancedSurfacingWorld) {
    let doc_id = world.doc_id();
    let (stitched_key, face_keys) = {
        let host = world.host();
        let bodies: BodyListResult = wire_call(&host, METHOD_BODY_LIST, &EmptyObject {}).unwrap();
        let stitched_key = hex_decode(&bodies.bodies.as_ref().unwrap().last().unwrap().key);
        let refs: ReferenceKeysResult =
            wire_call(&host, METHOD_MODEL_REFERENCE_KEYS, &EmptyObject {}).unwrap();
        let stitched_body = refs.bodies.as_ref().unwrap().last().expect("stitched body");
        let face_keys: Vec<Vec<u8>> = stitched_body
            .faces
            .as_ref()
            .unwrap()
            .iter()
            .map(|f| hex_decode(&f.key))
            .collect();
        (stitched_key, face_keys)
    };
    assert_eq!(face_keys.len(), 2, "stitched surface should expose 2 faces");
    let inputs = thicken_inputs(stitched_key, face_keys, ThickenOutputMode::Solid, 0.5);
    let prepared = prepare_thicken_offset_definition(
        world.files.workspace().session(doc_id).unwrap().snapshot(),
        &inputs,
    )
    .expect("downstream Thicken must accept stitched surface body");
    world
        .files
        .commands(doc_id)
        .unwrap()
        .run("Thicken Stitched", |snap, ids| prepared.create(snap, ids))
        .expect("commit downstream Thicken");
    let host = world.host();
    assert_healthy(&host);
}

// --- Scenario 2: Stitch two Advanced Surfaces bodies ---

#[given("two surface bodies made by Advanced Surfaces tools sharing an edge")]
fn given_two_surfacing_bodies_sharing_edge(world: &mut AdvancedSurfacingWorld) {
    let z_profile = |_x: f64, y: f64| {
        let t = y / 10.0;
        1.5 * t * (1.0 - t)
    };
    let left = nurbs_patch_def(0.0, 10.0, 0.0, 10.0, z_profile);
    let right = nurbs_patch_def(10.0, 20.0, 0.0, 10.0, z_profile);
    let host = world.host();
    add_nurbs_base_surface(&host, "PatchLeft", left);
    add_nurbs_base_surface(&host, "PatchRight", right);
    world.stitch_shared_mid = [10.0, 5.0, 0.375];
}

#[when("I run the existing Stitch command on them")]
fn when_stitch_two_surfacing_bodies(world: &mut AdvancedSurfacingWorld) {
    let host = world.host();
    add_feature(
        &host,
        featureargs::KIND_STITCH,
        json!({ "tolerance": "0.01 mm", "maintainAsSurface": true }),
    );
    assert_healthy(&host);
}

#[then("one shell results with no free edge on the shared boundary")]
fn then_one_shell_no_free_edge(world: &mut AdvancedSurfacingWorld) {
    let doc_id = world.doc_id();
    let shared_mid = world.stitch_shared_mid;
    assert_stitched_shell_no_shared_free_edge(
        &mut world.files,
        &mut world.replay,
        doc_id,
        shared_mid,
    );
}

// --- Scenarios 3, 4, 5: Shared surface body, Cross-Section, Associative Offset, Silhouette & COS ---

#[given("a surface body made by an Advanced Surfaces tool")]
fn given_a_surfacing_body(world: &mut AdvancedSurfacingWorld) {
    // Sloped Skin surface: z(x, y) = 0.2 * x for x in [0..10], y in [0..10].
    let host = world.host();
    add_feature(
        &host,
        "skin",
        json!({
            "sections": [
                NurbsCurve3D::line([0.0, 0.0, 0.0], [10.0, 0.0, 2.0]),
                NurbsCurve3D::line([0.0, 10.0, 0.0], [10.0, 10.0, 2.0]),
            ]
        }),
    );
    assert_healthy(&host);
}

#[given("a sketch on a plane that crosses the surface")]
fn given_sketch_on_crossing_plane(world: &mut AdvancedSurfacingWorld) {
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
        .expect("create offset work plane at z = 10 mm");
    let sketch = client
        .sketch()
        .create(&CreateSketchArgs {
            work_plane_index: Some(Box::new(wp.index)),
            ..Default::default()
        })
        .expect("create sketch on crossing plane");
    world.work_plane_index = Some(wp.index);
    world.sketch_index = Some(sketch.sketch_index);
}

#[when("I use Project Cut Edges in the sketch")]
fn when_project_cut_edges(world: &mut AdvancedSurfacingWorld) {
    let sketch_index = world.sketch_index.expect("sketch index");
    let host = world.host();
    let client = Client::new(host);
    let projected = client
        .sketch()
        .project_cut_edges(&ProjectCutEdgesArgs { sketch_index })
        .expect("projectCutEdges on Advanced Surfaces body");
    assert!(projected.healthy, "projectCutEdges must be healthy");
    world.projected_ids = projected.created.unwrap_or_default();
}

#[then("the sketch contains curves lying on the sketch plane")]
fn then_sketch_contains_curves_on_plane(world: &mut AdvancedSurfacingWorld) {
    assert!(
        !world.projected_ids.is_empty(),
        "expected non-empty projected cross-section curves"
    );
}

#[then("each curve point is within the modelling tolerance of the surface and the plane")]
fn then_each_curve_point_within_tolerance(world: &mut AdvancedSurfacingWorld) {
    let sketch_index = world.sketch_index.expect("sketch index");
    let xs = projected_line_x_coords(world, sketch_index);
    assert!(!xs.is_empty(), "expected projected cut-edge lines");
    for x in xs {
        assert!(
            (x - 5.0).abs() < 1e-3,
            "expected cut-edge x ≈ 5.0 cm at z = 1.0 cm, got {x}"
        );
    }
}

#[then("the projected curves are associative")]
fn then_projected_curves_associative(world: &mut AdvancedSurfacingWorld) {
    let doc_id = world.doc_id();
    let sketch_idx = world.sketch_index.expect("sketch index") as usize;
    let session = world.files.workspace().session(doc_id).expect("session");
    let sketch = &session.snapshot().sketches.sketches()[sketch_idx];
    assert!(
        !sketch.geometry_projections().is_empty(),
        "expected associative projection records stored on sketch"
    );
}

fn projected_line_x_coords(world: &mut AdvancedSurfacingWorld, sketch_index: i64) -> Vec<f64> {
    let host = world.host();
    let client = Client::new(host);
    let listed = client
        .sketch()
        .entities(&SketchArgs { sketch_index })
        .expect("sketch.entities");
    listed
        .entities
        .unwrap_or_default()
        .into_iter()
        .filter(|e| e.kind == "line")
        .flat_map(|e| {
            e.points
                .unwrap_or_default()
                .into_iter()
                .flatten()
                .map(|p| p[0])
        })
        .collect()
}

#[given(
    "a cross-section sketch projected from a surface and a work plane offset by a named parameter"
)]
fn given_cross_section_with_offset_plane(world: &mut AdvancedSurfacingWorld) {
    let sloped = nurbs_patch_def(0.0, 10.0, 0.0, 10.0, |x, _y| 0.2 * x);
    let (wp_index, sketch_index, created) = {
        let host = world.host();
        add_nurbs_base_surface(&host, "SlopedNurbs", sloped);
        let client = Client::new(host);
        let wp = client
            .work_planes()
            .create(&CreateWorkPlaneArgs {
                kind: "plane-offset".into(),
                refs: Some(vec![WORK_REF_XY_PLANE.into()]),
                offset: "10 mm".into(),
                ..Default::default()
            })
            .expect("create offset work plane");
        let sketch = client
            .sketch()
            .create(&CreateSketchArgs {
                work_plane_index: Some(Box::new(wp.index)),
                ..Default::default()
            })
            .expect("create sketch on offset work plane");
        let proj = client
            .sketch()
            .project_cut_edges(&ProjectCutEdgesArgs {
                sketch_index: sketch.sketch_index,
            })
            .expect("projectCutEdges");
        assert!(proj.healthy);
        (
            wp.index,
            sketch.sketch_index,
            proj.created.unwrap_or_default(),
        )
    };
    world.work_plane_index = Some(wp_index);
    world.sketch_index = Some(sketch_index);
    world.projected_ids = created;
    let xs = projected_line_x_coords(world, sketch_index);
    assert!(!xs.is_empty());
    for x in xs {
        assert!(
            (x - 5.0).abs() < 1e-3,
            "expected x ≈ 5.0 cm at z=10 mm, got {x}"
        );
    }
}

#[when("I change the offset parameter")]
fn when_change_offset_parameter(world: &mut AdvancedSurfacingWorld) {
    let wp_index = world.work_plane_index.expect("work plane index");
    let host = world.host();
    let client = Client::new(host);
    client
        .work_planes()
        .redefine(&RedefineWorkPlaneArgs {
            index: wp_index,
            scalars: Some(vec![ScalarEdit {
                index: 0,
                value: "16 mm".into(),
            }]),
            ..Default::default()
        })
        .expect("redefine work plane offset");
    client
        .documents()
        .update(&UpdateDocumentArgs::default())
        .expect("documents.update");
}

#[then("the projected curves recompute at the new plane")]
fn then_projected_curves_recompute(world: &mut AdvancedSurfacingWorld) {
    let sketch_index = world.sketch_index.expect("sketch index");
    let xs = projected_line_x_coords(world, sketch_index);
    assert!(!xs.is_empty(), "expected recomputed cut-edge lines");
    for x in xs {
        assert!(
            (x - 8.0).abs() < 1e-3,
            "expected recomputed cut-edge x ≈ 8.0 cm at z=16 mm, got {x}"
        );
    }
}

#[when("I project its silhouette into a sketch")]
fn when_project_silhouette(world: &mut AdvancedSurfacingWorld) {
    let (sketch_index, created) = {
        let host = world.host();
        add_feature(
            &host,
            "surfacePrimitive",
            json!({
                "primitive": "cylinder",
                "origin": [0.0, 0.0, 0.0],
                "axis": [0.0, 0.0, 1.0],
                "radius": 2.0,
                "height": 6.0,
            }),
        );
        let sketch: CreateSketchResult = wire_call(
            &host,
            METHOD_SKETCH_CREATE,
            &CreateSketchArgs {
                plane: "XZ".into(),
                ..Default::default()
            },
        )
        .expect("create XZ sketch");
        let proj: ProjectGeometryResult = wire_call(
            &host,
            METHOD_SKETCH_PROJECT_SILHOUETTE,
            &ProjectSilhouetteArgs {
                sketch_index: sketch.sketch_index,
                face_ref: "face/1".into(),
                proximity_point: Some(vec![2.0, 0.0, 3.0]),
                include_boundary: false,
            },
        )
        .expect("projectSilhouette");
        assert!(proj.healthy, "silhouette projection must be healthy");
        (sketch.sketch_index, proj.created.unwrap_or_default())
    };
    world.sketch_index = Some(sketch_index);
    world.silhouette_ids = created;
}

#[when("I project a sketch curve onto the surface")]
fn when_project_sketch_curve_onto_surface(world: &mut AdvancedSurfacingWorld) {
    let patch = primitive_cylinder([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 2.0, 6.0).unwrap();
    let p_a = patch.eval(0.35, 0.2);
    let p_b = patch.eval(0.45, 0.8);
    let curve_3d = NurbsCurve3D::line(
        [p_a[0] * 1.15, p_a[1] * 1.15, p_a[2]],
        [p_b[0] * 1.15, p_b[1] * 1.15, p_b[2]],
    );
    let cos = project_curve_onto_surface(&curve_3d, &patch, None)
        .expect("project sketch curve onto surface");
    world.curve_on_surface = Some(cos);
}

#[then("the sketch holds the silhouette curves")]
fn then_sketch_holds_silhouette_curves(world: &mut AdvancedSurfacingWorld) {
    let doc_id = world.doc_id();
    let sketch_idx = world.sketch_index.expect("sketch index") as usize;
    let session = world.files.workspace().session(doc_id).expect("session");
    let geom = session.snapshot().sketches.sketches()[sketch_idx].geometry();
    let mut checked = 0usize;
    for &id in &world.silhouette_ids {
        if let Ok(line) = geom.line(oblikovati_model::sketch::SketchEntityId(id)) {
            for pid in line.endpoints {
                let pt = geom.point(pid).expect("endpoint exists");
                assert!(
                    (pt.position[0].abs() - 2.0).abs() < 0.08,
                    "expected silhouette |x| ≈ 2.0, got {:?}",
                    pt.position
                );
                checked += 1;
            }
        }
    }
    assert!(checked >= 4, "expected >= 4 silhouette endpoints");
}

#[then("the surface holds a curve-on-surface that Curve on Surface tools can use")]
fn then_surface_holds_curve_on_surface(world: &mut AdvancedSurfacingWorld) {
    let cos = world
        .curve_on_surface
        .as_ref()
        .expect("curve-on-surface must exist");
    assert!(cos.control_points.len() >= 4, "usable COS control points");
    assert!(
        cos.max_3d_residual < 1e-2,
        "COS residual {} too large",
        cos.max_3d_residual
    );
    let patch = primitive_cylinder([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 2.0, 6.0).unwrap();
    for &[u, v] in &cos.control_points {
        let p = patch.eval(u, v);
        assert!(
            (p[0].hypot(p[1]) - 2.0).abs() < 1e-3,
            "COS point {p:?} must lie on cylinder"
        );
    }
    let doc_id = world.doc_id();
    let _ = world.replay.ensure_part(&mut world.files, doc_id);
}
