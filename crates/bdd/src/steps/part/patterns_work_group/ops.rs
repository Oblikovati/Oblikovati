// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire RPC, native OS input, and AccessKit assertion helpers
//! for Solid-Model / Part Cucumber step groups (#4305).

use crate::world::BddWorld;
use oblikovati_api::{
    json::EmptyObject,
    wire::{
        BodyPhysicalPropertiesArgs, BodySetVisibleArgs, CreaseFreeformEdgesArgs,
        CreateWorkAxisArgs, CreateWorkPlaneArgs, CreateWorkPointArgs, ModelTreeResult, SelectArgs,
        SetWorkFeatureVisibleArgs, ValidateBodyArgs,
    },
};

/// Query the live model tree via `model.tree`.
pub(in crate::steps::part) fn model_tree(world: &BddWorld) -> ModelTreeResult {
    world
        .client()
        .expect("wire client")
        .model()
        .tree()
        .unwrap_or_else(|e| panic!("model.tree failed: {e}"))
}

fn feature_names(world: &BddWorld) -> Vec<String> {
    model_tree(world)
        .features
        .unwrap_or_default()
        .into_iter()
        .map(|f| f.name)
        .collect()
}

/// Assert that the live model tree contains a feature whose name matches `needle`.
pub(in crate::steps::part) fn assert_feature_exists(world: &BddWorld, needle: &str) {
    let names = feature_names(world);
    let lower = needle.to_ascii_lowercase();
    assert!(
        names
            .iter()
            .any(|n| n.to_ascii_lowercase().contains(&lower)),
        "expected feature containing {needle:?} in {names:?}"
    );
}

fn body_count(world: &BddWorld) -> usize {
    world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject::default())
        .unwrap_or_else(|e| panic!("body.list failed: {e}"))
        .bodies
        .unwrap_or_default()
        .len()
}

/// Assert the live solid body count is at least `min`.
pub(in crate::steps::part) fn assert_body_count_at_least(world: &BddWorld, min: usize) {
    let actual = body_count(world);
    assert!(
        actual >= min,
        "expected at least {min} solid bodies, got {actual}"
    );
}

/// Assert the live solid body count equals `expected`.
pub(in crate::steps::part) fn assert_body_count(world: &BddWorld, expected: usize) {
    let actual = body_count(world);
    assert_eq!(actual, expected, "expected {expected} solid bodies");
}

/// Query a body's analytic volume in cm^3 via `body.physicalProperties`.
pub(in crate::steps::part) fn body_volume_cm3(world: &BddWorld, body_index: i64) -> f64 {
    let props = world
        .client()
        .expect("wire client")
        .body()
        .physical_properties(&BodyPhysicalPropertiesArgs {
            body_index,
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("body.physicalProperties({body_index}) failed: {e}"));
    props.volume_mm3 / 1000.0
}

/// Validate a live body via `body.validate`.
pub(in crate::steps::part) fn assert_body_valid(world: &BddWorld, body_index: i64) {
    let res = world
        .client()
        .expect("wire client")
        .body()
        .validate(&ValidateBodyArgs {
            body_index,
            check_level: 1,
        })
        .unwrap_or_else(|e| panic!("body.validate({body_index}) failed: {e}"));
    assert!(res.valid, "body {body_index} failed validation: {res:?}");
}

/// Set visibility of a solid body via `body.setVisible`.
pub(in crate::steps::part) fn set_body_visible(world: &BddWorld, body_index: i64, visible: bool) {
    let reply = world
        .client()
        .expect("wire client")
        .body()
        .set_visible(&BodySetVisibleArgs {
            body_index,
            visible,
        })
        .unwrap_or_else(|e| panic!("body.setVisible({body_index}, {visible}) failed: {e}"));
    assert_eq!(
        reply.body.visible, visible,
        "body visibility did not update"
    );
}

/// Select entities by reference key via `model.select`.
pub(in crate::steps::part) fn select_refs(world: &BddWorld, refs: &[&str]) {
    world
        .client()
        .expect("wire client")
        .model()
        .select(&SelectArgs {
            refs: Some(refs.iter().map(|s| (*s).to_owned()).collect()),
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("model.select({refs:?}) failed: {e}"));
}

/// Create a work plane via `workPlanes.create`.
pub(in crate::steps::part) fn create_work_plane(
    world: &BddWorld,
    kind: &str,
    refs: &[&str],
    offset: &str,
) {
    world
        .client()
        .expect("wire client")
        .work_planes()
        .create(&CreateWorkPlaneArgs {
            kind: kind.to_owned(),
            refs: Some(refs.iter().map(|s| (*s).to_owned()).collect()),
            offset: offset.to_owned(),
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("workPlanes.create({kind:?}) failed: {e}"));
}

/// Return the live work plane count via `workPlanes.list`.
pub(in crate::steps::part) fn work_plane_count(world: &BddWorld) -> usize {
    world
        .client()
        .expect("wire client")
        .work_planes()
        .list()
        .unwrap_or_else(|e| panic!("workPlanes.list failed: {e}"))
        .planes
        .unwrap_or_default()
        .len()
}

/// Create a work axis via `workAxes.create`.
pub(in crate::steps::part) fn create_work_axis(world: &BddWorld, kind: &str, refs: &[&str]) {
    world
        .client()
        .expect("wire client")
        .work_axes()
        .create(&CreateWorkAxisArgs {
            kind: kind.to_owned(),
            refs: Some(refs.iter().map(|s| (*s).to_owned()).collect()),
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("workAxes.create({kind:?}) failed: {e}"));
}

/// Return the live work axis count via `workAxes.list`.
pub(in crate::steps::part) fn work_axis_count(world: &BddWorld) -> usize {
    world
        .client()
        .expect("wire client")
        .work_axes()
        .list()
        .unwrap_or_else(|e| panic!("workAxes.list failed: {e}"))
        .axes
        .unwrap_or_default()
        .len()
}

/// Create a work point via `workPoints.create`.
pub(in crate::steps::part) fn create_work_point(
    world: &BddWorld,
    kind: &str,
    refs: &[&str],
    at: Option<Vec<f64>>,
) {
    world
        .client()
        .expect("wire client")
        .work_points()
        .create(&CreateWorkPointArgs {
            kind: kind.to_owned(),
            refs: Some(refs.iter().map(|s| (*s).to_owned()).collect()),
            at,
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("workPoints.create({kind:?}) failed: {e}"));
}

/// Return the live work point count via `workPoints.list`.
pub(in crate::steps::part) fn work_point_count(world: &BddWorld) -> usize {
    world
        .client()
        .expect("wire client")
        .work_points()
        .list()
        .unwrap_or_else(|e| panic!("workPoints.list failed: {e}"))
        .points
        .unwrap_or_default()
        .len()
}

/// Set visibility of a work feature via `workFeatures.setVisible`.
pub(in crate::steps::part) fn set_work_feature_visible(
    world: &BddWorld,
    ref_key: &str,
    visible: bool,
) {
    let reply = world
        .client()
        .expect("wire client")
        .work_features()
        .set_visible(&SetWorkFeatureVisibleArgs {
            ref_: ref_key.to_owned(),
            visible,
        })
        .unwrap_or_else(|e| panic!("workFeatures.setVisible({ref_key:?}) failed: {e}"));
    assert!(reply.ok, "workFeatures.setVisible returned ok=false");
}

/// Return the live work surface count via `workSurfaces.list`.
pub(in crate::steps::part) fn work_surface_count(world: &BddWorld) -> usize {
    world
        .client()
        .expect("wire client")
        .work_surfaces()
        .list()
        .unwrap_or_else(|e| panic!("workSurfaces.list failed: {e}"))
        .surfaces
        .unwrap_or_default()
        .len()
}

/// Crease freeform edges via `freeform.creaseEdges`.
pub(in crate::steps::part) fn crease_freeform_edges(
    world: &BddWorld,
    id: u64,
    edges: Vec<[i64; 2]>,
    sharpness: f64,
) {
    world
        .client()
        .expect("wire client")
        .freeform()
        .crease_edges(&CreaseFreeformEdgesArgs {
            id,
            edges: Some(edges),
            sharpness,
        })
        .unwrap_or_else(|e| panic!("freeform.creaseEdges({id}) failed: {e}"));
}
