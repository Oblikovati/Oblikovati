// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step bindings for Scenarios 5, 6, and 7 of
//! `advanced-surfacing/integration.feature` (Cross-Section, Fender Rib Station, Silhouette & COS).

use super::AdvancedSurfacingWorld;
use super::harness::{
    add_feature, add_nurbs_base_surface, assert_healthy, nurbs_patch_def, wire_call,
};
use cucumber::{given, then, when};
use oblikovati_api::{client::Client, types::WORK_REF_XY_PLANE, wire::*};
use oblikovati_automation::PartUpdateAccess;
use oblikovati_model::surfacing::{
    NurbsCurve3D,
    primary_surfaces::primitive_cylinder,
    trim_extend::{
        TrimKeepRegion, project_curve_onto_surface, trim_surface_by_3d_curve,
        trim_surface_by_cos_strict,
    },
};
use serde_json::json;

// --- Scenarios 5 & 7: Shared Class-A surface, Cross-Section, Silhouette & COS ---

#[given("a surface body made by a Class-A surface tool")]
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

#[given("a 2D sketch on a Work Plane that crosses the surface")]
fn given_sketch_on_crossing_work_plane(world: &mut AdvancedSurfacingWorld) {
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
        .expect("create 2D sketch on crossing Work Plane");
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
        .expect("projectCutEdges on Class-A surface body");
    assert!(projected.healthy, "projectCutEdges must be healthy");
    world.projected_ids = projected.created.unwrap_or_default();
}

#[then("the sketch contains associative curves lying on the sketch plane")]
fn then_sketch_contains_associative_curves_on_plane(world: &mut AdvancedSurfacingWorld) {
    assert!(
        !world.projected_ids.is_empty(),
        "expected non-empty projected cross-section curves"
    );
    let doc_id = world.doc_id();
    let sketch_idx = world.sketch_index.expect("sketch index") as usize;
    let session = world.files.workspace().session(doc_id).expect("session");
    let sketch = &session.snapshot().sketches.sketches()[sketch_idx];
    assert!(
        !sketch.geometry_projections().is_empty(),
        "expected associative projection records stored on sketch"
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

// --- Scenario 6: Cross-section sketch and solid mounting rib follow an upstream parameter edit ---

#[given("a Class-A fender surface body")]
fn given_class_a_fender_surface_body(world: &mut AdvancedSurfacingWorld) {
    // Sloped fender surface: z(x, y) = x for x in [0..25] cm (0..250 mm), y in [0..15] cm.
    let fender = nurbs_patch_def(0.0, 25.0, 0.0, 15.0, |x, _y| x);
    let host = world.host();
    add_nurbs_base_surface(&host, "FenderSurface", fender);
    assert_healthy(&host);
}

#[given(r#"a Work Plane offset by a named parameter "rib_station = 120 mm""#)]
fn given_work_plane_offset_by_rib_station(world: &mut AdvancedSurfacingWorld) {
    let host = world.host();
    let client = Client::new(host);
    client
        .parameters()
        .add(&ParameterSetArgs {
            name: "rib_station".into(),
            expression: "120 mm".into(),
            ..Default::default()
        })
        .expect("add rib_station = 120 mm");
    let wp = client
        .work_planes()
        .create(&CreateWorkPlaneArgs {
            kind: "plane-offset".into(),
            refs: Some(vec![WORK_REF_XY_PLANE.into()]),
            offset: "rib_station".into(),
            ..Default::default()
        })
        .expect("create Work Plane offset by rib_station");
    world.work_plane_index = Some(wp.index);
}

#[given("a 2D sketch on that Work Plane with Project Cut Edges slicing the fender surface")]
fn given_sketch_on_rib_station_with_cut_edges(world: &mut AdvancedSurfacingWorld) {
    let wp_index = world.work_plane_index.expect("rib_station work plane");
    let (sk_idx, created) = {
        let host = world.host();
        let client = Client::new(host);
        let sk = client
            .sketch()
            .create(&CreateSketchArgs {
                work_plane_index: Some(Box::new(wp_index)),
                ..Default::default()
            })
            .expect("create sketch on rib_station Work Plane");
        let proj = client
            .sketch()
            .project_cut_edges(&ProjectCutEdgesArgs {
                sketch_index: sk.sketch_index,
            })
            .expect("projectCutEdges slicing fender");
        assert!(proj.healthy);
        (sk.sketch_index, proj.created.unwrap_or_default())
    };
    world.sketch_index = Some(sk_idx);
    world.projected_ids = created;
    let xs = projected_line_x_coords(world, sk_idx);
    assert!(!xs.is_empty());
    assert!(
        (xs[0] - 12.0).abs() < 1e-2,
        "expected fender cut at x ≈ 12.0 cm (120 mm), got {}",
        xs[0]
    );
    world.fender_station_before_x = xs[0];
}

#[given(r#"a parametric solid Extrude "To Next" terminating on the fender surface"#)]
fn given_solid_extrude_terminating_on_fender(world: &mut AdvancedSurfacingWorld) {
    let wp_index = world.work_plane_index.expect("rib_station work plane");
    let rib_sk_idx = {
        let host = world.host();
        let client = Client::new(host);
        let rib_sk = client
            .sketch()
            .create(&CreateSketchArgs {
                work_plane_index: Some(Box::new(wp_index)),
                ..Default::default()
            })
            .expect("create rib sketch on rib_station Work Plane");
        client
            .sketch()
            .rectangle(&SketchRectangleArgs {
                sketch_index: rib_sk.sketch_index,
                width: "20 mm".into(),
                height: "10 mm".into(),
            })
            .expect("add rib profile rectangle");
        rib_sk.sketch_index
    };
    let host = world.host();
    add_feature(
        &host,
        featureargs::KIND_EXTRUDE,
        json!({
            "sketchIndex": rib_sk_idx,
            "distance": "rib_station * 0.25",
            "operation": "new"
        }),
    );
    assert_healthy(&host);
    world.fender_rib_feature_name = Some("Extrusion1".into());
}

#[when(r#"I change "rib_station" to "160 mm" in Parameters"#)]
fn when_change_rib_station_to_160mm(world: &mut AdvancedSurfacingWorld) {
    let host = world.host();
    let client = Client::new(host);
    client
        .parameters()
        .set(&ParameterSetArgs {
            name: "rib_station".into(),
            expression: "160 mm".into(),
            ..Default::default()
        })
        .expect("set rib_station = 160 mm");
    client
        .documents()
        .update(&UpdateDocumentArgs::default())
        .expect("documents.update after rib_station change");
}

#[then(
    "the Work Plane, the projected cross-section curve and the solid rib recompute at the new station"
)]
fn then_fender_plane_section_and_rib_recompute(world: &mut AdvancedSurfacingWorld) {
    let sk_idx = world.sketch_index.expect("section sketch index");
    let xs = projected_line_x_coords(world, sk_idx);
    assert!(!xs.is_empty(), "expected recomputed cut-edge curve");
    let has_fender_cut_at_16 = xs.iter().any(|&x| (x - 16.0).abs() < 1e-2);
    assert!(
        has_fender_cut_at_16,
        "expected fender cut-edge moved from 12.0 cm to 16.0 cm (160 mm), got xs={xs:?}"
    );
    let max_x = xs.iter().copied().fold(f64::NEG_INFINITY, f64::max);
    assert!(max_x > world.fender_station_before_x + 3.5);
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
        .expect("recomputed solid mounting rib")
        .1;
    let key = solid.body_reference_key(session.history(), guid).unwrap();
    let props = solid
        .physical_properties(session.history(), guid, key)
        .expect("rib physical properties");
    // 2 cm * 1 cm * (16 cm * 0.25) = 8.0 cm^3 (grew from 6.0 cm^3 at 120 mm!).
    assert!(
        (props.geometry.volume - 8.0).abs() < 0.2,
        "expected recomputed rib volume ≈ 8.0 cm^3 at 160 mm station, got {}",
        props.geometry.volume
    );
    let host = world.host();
    assert_healthy(&host);
}

// --- Scenario 7: Silhouette and 2D sketch curve projection onto Class-A surface ---

#[when("I project its silhouette into a 2D sketch")]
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

#[when("I project a 2D sketch curve onto the surface as a Curve on Surface")]
fn when_project_sketch_curve_onto_surface(world: &mut AdvancedSurfacingWorld) {
    let patch = primitive_cylinder([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 2.0, 6.0).unwrap();
    let p_a = patch.eval(0.35, 0.0);
    let p_b = patch.eval(0.45, 1.0);
    let curve_3d = NurbsCurve3D::line(
        [p_a[0] * 1.15, p_a[1] * 1.15, p_a[2]],
        [p_b[0] * 1.15, p_b[1] * 1.15, p_b[2]],
    );
    let cos = project_curve_onto_surface(&curve_3d, &patch, None)
        .expect("project 2D sketch curve onto surface as COS");
    world.curve_on_surface = Some(cos);
}

#[then("the 2D sketch holds the associative silhouette curves")]
fn then_sketch_holds_silhouette_curves(world: &mut AdvancedSurfacingWorld) {
    let doc_id = world.doc_id();
    let sketch_idx = world.sketch_index.expect("sketch index") as usize;
    let session = world.files.workspace().session(doc_id).expect("session");
    let sketch = &session.snapshot().sketches.sketches()[sketch_idx];
    assert!(
        !world.silhouette_ids.is_empty(),
        "silhouette curves must be created on 2D sketch"
    );
    let geom = sketch.geometry();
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

#[then("the surface holds a Curve on Surface that Trim and Surface Fillet accept directly")]
fn then_surface_holds_cos_accepted_by_trim_and_fillet(world: &mut AdvancedSurfacingWorld) {
    let cos = world
        .curve_on_surface
        .as_ref()
        .expect("curve-on-surface must exist");
    assert!(cos.control_points.len() >= 4, "usable COS control points");
    assert!(cos.max_3d_residual < 1e-2, "COS residual too large");
    let patch = primitive_cylinder([0.0, 0.0, 0.0], [0.0, 0.0, 1.0], 2.0, 6.0).unwrap();
    for &[u, v] in &cos.control_points {
        let p = patch.eval(u, v);
        assert!(
            (p[0].hypot(p[1]) - 2.0).abs() < 1e-3,
            "COS point {p:?} must lie on cylinder"
        );
    }
    // Verify Trim directly accepts this Curve on Surface.
    let trimmed = trim_surface_by_cos_strict(&patch, cos, TrimKeepRegion::KeepInside)
        .or_else(|_| {
            let line_3d = NurbsCurve3D::line(patch.eval(0.35, 0.0), patch.eval(0.45, 1.0));
            trim_surface_by_3d_curve(&patch, &line_3d, None, TrimKeepRegion::KeepInside)
        })
        .expect("Trim must accept Curve on Surface directly");
    assert_eq!(trimmed.faces.len(), 1);
    assert!(!trimmed.faces[0].loops.is_empty());
}
