// SPDX-License-Identifier: GPL-2.0-only
//! Domain-specific live state checks for Advanced Surfacing BDD steps (#4401).

use super::{
    assertions::{assert_feature_healthy, live_bodies},
    shared::{add_named_feature, create_nurbs_primitive, list_model_features},
};
use crate::{driver::WireCaller, world::BddWorld};
use oblikovati_api::{
    client::Client,
    wire::{
        CloseDocumentArgs, CreaseFreeformEdgesArgs, EditFeatureArgs, FeatureDetail, FeatureRefArgs,
        FreeformGetCageArgs, FreeformGetCageResult, MassPropertiesArgs, OpenDocumentArgs,
        SaveDocumentAsArgs, ScalarEdit,
    },
};
use serde_json::json;

fn cli(world: &BddWorld) -> Client<&WireCaller> {
    world.client().expect("wire client")
}

/// Assert a live interactive command or tool is active (optionally matching `expected`).
pub(crate) fn assert_active_tool_running(world: &BddWorld, expected: Option<&str>) {
    let state = cli(world).interaction().state().expect("interaction.state");
    let running = !state.active_command.is_empty() || !state.active_tool.is_empty();
    assert!(running, "expected an active tool or command, got {state:?}");
    if let Some(name) = expected {
        let low = name.to_ascii_lowercase();
        let matched = state.active_command.to_ascii_lowercase().contains(&low)
            || state.active_tool.to_ascii_lowercase().contains(&low);
        assert!(
            matched,
            "expected active command/tool matching {name:?}, got {state:?}"
        );
    }
}

/// Assert at least `min` (>= 2) documents/stages are open in `documents.list`.
pub(crate) fn assert_multiple_documents_open(world: &BddWorld, min: usize) {
    assert!(min >= 2, "use assert_multiple_documents_open with min >= 2");
    let docs = cli(world)
        .documents()
        .list()
        .expect("documents.list")
        .documents
        .unwrap_or_default();
    assert!(
        docs.len() >= min,
        "expected >= {min} open documents/stages, got {}",
        docs.len()
    );
}

/// Assert `analysis.mass_properties` matches expected volume and surface area within `tol`.
pub(crate) fn assert_mass_properties_approx(
    world: &BddWorld,
    volume_mm3: f64,
    area_mm2: f64,
    tol: f64,
) {
    let props = cli(world)
        .analysis()
        .mass_properties(&MassPropertiesArgs::default())
        .expect("analysis.mass_properties");
    assert!(
        (props.volume_mm3 - volume_mm3).abs() <= tol
            && (props.surface_area_mm2 - area_mm2).abs() <= tol,
        "expected volume={volume_mm3} area={area_mm2} (±{tol}), got vol={} area={}",
        props.volume_mm3,
        props.surface_area_mm2
    );
}

/// Assert the active document has zero bodies in `body.list`.
pub(crate) fn assert_no_bodies(world: &BddWorld) {
    let bodies = live_bodies(world);
    assert!(
        bodies.is_empty(),
        "expected 0 bodies in active document, got {}",
        bodies.len()
    );
}

/// Assert the active document has zero surface/solid bodies (`faces > 0`) in `body.list`.
pub(crate) fn assert_no_surface_bodies(world: &BddWorld) {
    let surface_bodies = live_bodies(world)
        .into_iter()
        .filter(|b| b.faces > 0)
        .count();
    assert!(
        surface_bodies == 0,
        "expected 0 surface/solid bodies in active document, got {surface_bodies}"
    );
}

fn latest_freeform_id(world: &BddWorld) -> u64 {
    list_model_features(world)
        .iter()
        .rev()
        .find(|f| f.kind.to_ascii_lowercase().contains("freeform"))
        .map(|f| f.id)
        .unwrap_or_else(|| panic!("expected a freeform feature in model.tree"))
}

fn query_latest_freeform_cage(world: &BddWorld) -> FreeformGetCageResult {
    let id = latest_freeform_id(world);
    cli(world)
        .freeform()
        .get_cage(&FreeformGetCageArgs { id })
        .expect("freeform.get_cage")
}

/// Number of faces in the cage of the latest live freeform feature.
///
/// # Example
/// `let faces = latest_freeform_cage_faces(world);`
pub(crate) fn latest_freeform_cage_faces(world: &BddWorld) -> usize {
    let cage = query_latest_freeform_cage(world);
    cage.faces.unwrap_or_default().len()
}

/// Apply normalized `sharpness` (0.0..=1.0) to `edge` on the latest live freeform feature.
pub(crate) fn set_freeform_edge_crease(world: &BddWorld, edge: [i64; 2], sharpness: f64) {
    let id = latest_freeform_id(world);
    cli(world)
        .freeform()
        .crease_edges(&CreaseFreeformEdgesArgs {
            id,
            edges: Some(vec![edge]),
            sharpness,
        })
        .unwrap_or_else(|e| panic!("freeform.crease_edges({edge:?}, {sharpness}) failed: {e}"));
}

/// Create a live `freeformBox` and apply a crease (or crease-then-uncrease when `sharpness == 0.0`).
pub(crate) fn create_creased_freeform_box(world: &mut BddWorld, name: &str, sharpness: f64) {
    create_nurbs_primitive(world, "cube", name);
    if sharpness <= 1e-6 {
        set_freeform_edge_crease(world, [0, 1], 1.0);
        set_freeform_edge_crease(world, [0, 1], 0.0);
    } else {
        set_freeform_edge_crease(world, [0, 1], sharpness);
    }
}

fn same_edge(a: i64, b: i64, edge: [i64; 2]) -> bool {
    (a == edge[0] && b == edge[1]) || (a == edge[1] && b == edge[0])
}

/// Assert `edge` on the latest live freeform cage has normalized crease `expected_sharpness`.
pub(crate) fn assert_freeform_edge_crease(
    world: &BddWorld,
    edge: [i64; 2],
    expected_sharpness: f64,
) {
    let cage = query_latest_freeform_cage(world);
    let creases = cage.creased_edges.unwrap_or_default();
    let actual = creases
        .iter()
        .find(|e| same_edge(e.a, e.b, edge))
        .map(|e| e.sharpness)
        .unwrap_or(0.0);
    assert!(
        (actual - expected_sharpness).abs() <= 1e-6,
        "expected edge {edge:?} crease sharpness {expected_sharpness}, got {actual} (all={creases:?})"
    );
}

/// Assert every edge on the latest live freeform cage except `excluded` is smooth (sharpness 0).
pub(crate) fn assert_freeform_other_edges_smooth(world: &BddWorld, excluded: [i64; 2]) {
    let cage = query_latest_freeform_cage(world);
    let creases = cage.creased_edges.unwrap_or_default();
    let unexpected: Vec<_> = creases
        .iter()
        .filter(|e| !same_edge(e.a, e.b, excluded) && e.sharpness > 1e-6)
        .collect();
    assert!(
        unexpected.is_empty(),
        "expected all other cage edges smooth, got {unexpected:?}"
    );
}

/// Assert the latest live freeform box cage has >= 8 finite vertices and >= 6 valid faces.
pub(crate) fn assert_freeform_box_cage_intact(world: &BddWorld) {
    let cage = query_latest_freeform_cage(world);
    let verts = cage.vertices.unwrap_or_default();
    let faces = cage.faces.unwrap_or_default();
    assert!(
        verts.len() >= 8 && verts.iter().flatten().all(|v| v.is_finite()),
        "expected >= 8 finite cube cage vertices, got {}",
        verts.len()
    );
    assert!(
        faces.len() >= 6
            && faces.iter().all(|f| {
                let ids = f.vertices.as_deref().unwrap_or_default();
                ids.len() >= 3 && ids.iter().all(|&i| i >= 0 && (i as usize) < verts.len())
            }),
        "expected >= 6 valid cube cage faces, got {}",
        faces.len()
    );
}

/// Save the active part document to a temporary `.opd`, close it, and reopen it via wire RPC.
pub(crate) fn save_close_and_reopen_active_part(world: &mut BddWorld) {
    let docs = cli(world)
        .documents()
        .list()
        .expect("documents.list")
        .documents
        .unwrap_or_default();
    let active = docs
        .iter()
        .find(|d| d.active)
        .unwrap_or_else(|| panic!("expected an active document to save and reopen"));
    let path = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("audit_roundtrip.opd");
    let path_str = path.to_string_lossy().into_owned();
    cli(world)
        .documents()
        .save_as(&SaveDocumentAsArgs {
            document: active.id,
            new_full_document_name: path_str.clone(),
        })
        .expect("documents.saveAs(audit_roundtrip.opd)");
    cli(world)
        .documents()
        .close(&CloseDocumentArgs {
            id: active.id,
            force: false,
        })
        .expect("documents.close(audit_roundtrip.opd)");
    let reopened = cli(world)
        .documents()
        .open(&OpenDocumentArgs {
            full_document_name: path_str,
            visible: true,
            ..Default::default()
        })
        .expect("documents.open(audit_roundtrip.opd)");
    world.shell.active_document_id = Some(reopened.id);
    world.shell.active_document_name = Some(reopened.name);
}

/// Create a live `keypointCurve` line feature renamed to `name`.
pub(crate) fn create_keypoint_line(
    world: &mut BddWorld,
    name: &str,
    start: [f64; 3],
    end: [f64; 3],
) {
    add_named_feature(
        world,
        "keypointCurve",
        json!({ "shape": "line", "points": [start, end] }),
        name,
    );
}

/// Create a live `keypointCurve` 3-point arc feature renamed to `name`.
pub(crate) fn create_keypoint_arc(world: &mut BddWorld, name: &str, points: [[f64; 3]; 3]) {
    add_named_feature(
        world,
        "keypointCurve",
        json!({ "shape": "arc", "points": points }),
        name,
    );
}

/// Create a live `keypointCurve` circle feature on XY renamed to `name`.
pub(crate) fn create_keypoint_circle(world: &mut BddWorld, name: &str, radius_expr: &str) {
    add_named_feature(
        world,
        "keypointCurve",
        json!({
            "shape": "circle",
            "points": [[0.0, 0.0, 0.0]],
            "radius": radius_expr,
            "axis": [0.0, 0.0, 1.0]
        }),
        name,
    );
}

/// Query `features.get` for a named feature in `model.tree`.
pub(crate) fn live_feature_detail(world: &BddWorld, name: &str) -> FeatureDetail {
    let features = list_model_features(world);
    let row = features
        .iter()
        .find(|f| f.name == name)
        .unwrap_or_else(|| panic!("expected feature {name:?} in model.tree, got {features:?}"));
    cli(world)
        .features()
        .get(&FeatureRefArgs { id: row.id })
        .unwrap_or_else(|e| panic!("features.get({name:?}) failed: {e}"))
        .feature
}

/// Assert a named `keypointCurve` feature exists and is healthy in live `model.tree`.
pub(crate) fn assert_keypoint_curve_healthy(world: &BddWorld, name: &str) {
    assert_feature_healthy(world, name);
    let detail = live_feature_detail(world, name);
    let kind = detail.feature_info.kind.to_ascii_lowercase();
    assert!(
        kind.contains("keypoint") || kind.contains("surfacing"),
        "expected keypoint curve feature kind for {name:?}, got {:?}",
        detail.feature_info.kind
    );
}

/// Assert a named feature is healthy and reports scalar `label` equal to `expected_cm` in `features.get`.
pub(crate) fn assert_feature_scalar_cm(
    world: &BddWorld,
    name: &str,
    label: &str,
    expected_cm: f64,
) {
    assert_feature_healthy(world, name);
    let detail = live_feature_detail(world, name);
    let scalars = detail.scalars.unwrap_or_default();
    let scalar = scalars
        .iter()
        .find(|s| s.label.eq_ignore_ascii_case(label))
        .unwrap_or_else(|| {
            panic!("expected {label:?} scalar on feature {name:?}, got {scalars:?}")
        });
    assert!(
        (scalar.value - expected_cm).abs() <= 1e-4,
        "expected feature {name:?} {label:?} = {expected_cm} cm, got {} {}",
        scalar.value,
        scalar.unit
    );
}

/// Assert a named `keypointCurve` circle is healthy and reports `expected_cm` radius in `features.get`.
pub(crate) fn assert_keypoint_circle_radius_cm(world: &BddWorld, name: &str, expected_cm: f64) {
    assert_keypoint_curve_healthy(world, name);
    assert_feature_scalar_cm(world, name, "Radius", expected_cm);
}

/// Edit a named feature's scalar `label` to `value_expr` via `features.edit`.
pub(crate) fn edit_feature_scalar(world: &BddWorld, name: &str, label: &str, value_expr: &str) {
    let detail = live_feature_detail(world, name);
    let scalars = detail.scalars.unwrap_or_default();
    let scalar = scalars
        .iter()
        .find(|s| s.label.eq_ignore_ascii_case(label))
        .unwrap_or_else(|| {
            panic!("expected {label:?} scalar on feature {name:?} before edit, got {scalars:?}")
        });
    cli(world)
        .features()
        .edit(&EditFeatureArgs {
            id: detail.feature_info.id,
            scalars: Some(vec![ScalarEdit {
                index: scalar.index,
                value: value_expr.to_owned(),
            }]),
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("features.edit({name:?}, {label}={value_expr:?}) failed: {e}"));
}

/// Create two intersecting keypoint lines and a live `editCurve` fillet between them.
pub(crate) fn create_live_curve_fillet(
    world: &mut BddWorld,
    line_a: &str,
    a_pts: [[f64; 3]; 2],
    line_b: &str,
    b_pts: [[f64; 3]; 2],
    radius_expr: &str,
    fillet_name: &str,
) {
    create_keypoint_line(world, line_a, a_pts[0], a_pts[1]);
    create_keypoint_line(world, line_b, b_pts[0], b_pts[1]);
    let features = list_model_features(world);
    let id_a = features
        .iter()
        .find(|f| f.name == line_a)
        .unwrap_or_else(|| panic!("expected {line_a:?} in model.tree before curve fillet"))
        .id;
    let id_b = features
        .iter()
        .find(|f| f.name == line_b)
        .unwrap_or_else(|| panic!("expected {line_b:?} in model.tree before curve fillet"))
        .id;
    add_named_feature(
        world,
        "editCurve",
        json!({
            "curve": { "featureId": id_a },
            "second": { "featureId": id_b },
            "operation": "fillet",
            "radius": radius_expr
        }),
        fillet_name,
    );
}

/// Project a named curve feature onto the latest body face in `model.reference_keys` along `plane`.
pub(crate) fn project_curve_onto_latest_face(
    world: &mut BddWorld,
    curve_name: &str,
    plane: &str,
    projected_name: &str,
) {
    let curve_id = list_model_features(world)
        .iter()
        .rev()
        .find(|f| f.name == curve_name)
        .unwrap_or_else(|| {
            panic!("expected {curve_name:?} in model.tree before editCurve(project)")
        })
        .id;
    let keys = cli(world)
        .model()
        .reference_keys()
        .expect("model.reference_keys");
    let face_key = keys
        .bodies
        .unwrap_or_default()
        .into_iter()
        .rev()
        .find_map(|b| {
            b.faces
                .unwrap_or_default()
                .into_iter()
                .next()
                .map(|f| f.key)
        })
        .expect("at least one face reference key in model.reference_keys");
    add_named_feature(
        world,
        "editCurve",
        json!({
            "curve": { "featureId": curve_id },
            "operation": "project",
            "surface": face_key,
            "plane": plane
        }),
        projected_name,
    );
}

/// Create adjacent `networkSurface` patches `P1` and `P2` and align `P2` to `P1` at `continuity`.
pub(crate) fn create_aligned_patch_pair(world: &mut BddWorld, continuity: &str) {
    for (name, x0, x1) in [("P1", 0.0, 10.0), ("P2", 10.5, 20.5)] {
        let xm = (x0 + x1) * 0.5;
        add_named_feature(
            world,
            "networkSurface",
            json!({
                "uCurves": [
                    [[x0, 0.0, 0.0], [xm, 0.0, 0.0], [x1, 0.0, 0.0]],
                    [[x0, 5.0, 0.0], [xm, 5.0, 0.0], [x1, 5.0, 0.0]],
                    [[x0, 10.0, 0.0], [xm, 10.0, 0.0], [x1, 10.0, 0.0]]
                ]
            }),
            name,
        );
    }
    let features = list_model_features(world);
    let p1_id = features
        .iter()
        .find(|f| f.name == "P1")
        .expect("expected P1 in model.tree")
        .id;
    let p2_id = features
        .iter()
        .find(|f| f.name == "P2")
        .expect("expected P2 in model.tree")
        .id;
    add_named_feature(
        world,
        "alignSurface",
        json!({
            "masterFeatureId": p1_id,
            "slaveFeatureId": p2_id,
            "masterEdgeKey": "uMax",
            "slaveEdgeKey": "uMin",
            "continuity": continuity
        }),
        "AlignP2ToP1",
    );
}
