// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box wire RPC, native OS input, and AccessKit assertion helpers
//! for Solid-Model / Part Cucumber step groups (#4305).

use crate::{steps::part::shared::add_feature_wire, world::BddWorld};
use oblikovati_api::{
    json::EmptyObject,
    types::WORK_PLANE_LINE_PLANE_ANGLE,
    wire::{
        BodyFaceGeometryArgs, BodyPhysicalPropertiesArgs, BodySetVisibleArgs, BodyTopology,
        CreaseFreeformEdgesArgs, CreateWorkAxisArgs, CreateWorkPlaneArgs, CreateWorkPointArgs,
        ModelTreeResult, SelectArgs, SetWorkFeatureVisibleArgs, ValidateBodyArgs, featureargs,
    },
};
use serde_json::json;

/// Allowed deviation of the normal of a level face from Z.
const LEVEL_FACE_TOL: f64 = 1.0e-9; // tol:unit_normal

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

/// The wire index of the sketch `name`: a number could also be the saved identifier of another sketch.
pub(in crate::steps::part) fn sketch_index_named(world: &BddWorld, name: &str) -> i64 {
    let client = world.client().expect("wire client");
    let listed = client.sketch().list().expect("sketch.list");
    let sketches = listed.sketches.unwrap_or_default();
    let found = sketches.iter().find(|sketch| sketch.name == name);
    let known = || sketches.iter().map(|sketch| &sketch.name);
    found
        .unwrap_or_else(|| panic!("no sketch {name:?} in {:?}", known().collect::<Vec<_>>()))
        .index
}

/// The identifiers of the features of the live part, in history order.
pub(in crate::steps::part) fn feature_ids(world: &BddWorld) -> Vec<i64> {
    let features = model_tree(world).features.unwrap_or_default();
    let ids = features.into_iter().map(|feature| feature.id);
    ids.map(|id| i64::try_from(id).expect("feature id"))
        .collect()
}

/// A planar face of the first body: its key, surface normal, and plane offset (cm).
#[derive(Debug)]
pub(in crate::steps::part) struct PlanarFace {
    pub key: String,
    pub normal: [f64; 3],
    pub offset: f64,
    /// The number of edges of each boundary loop.
    pub loop_edges: Vec<usize>,
}

impl PlanarFace {
    /// Whether this face is on the side of the origin that `side` gives and normal to it.
    pub(in crate::steps::part) fn points_to(&self, side: [f64; 3]) -> bool {
        let along: f64 = self.normal.iter().zip(side).map(|(a, b)| a * b).sum();
        along.abs() > 0.999 && along * self.offset > 0.0 // tol:pick
    }

    /// Whether this face lies on the plane with `normal` and `offset`. The surface normal can
    /// point into the body, thus both directions of the same plane agree.
    pub(in crate::steps::part) fn matches(&self, normal: [f64; 3], offset: f64, tol: f64) -> bool {
        [1.0, -1.0].iter().any(|sign| {
            let mut pairs = self.normal.iter().zip(normal);
            pairs.all(|(a, b)| (a - sign * b).abs() < tol)
                && (self.offset - sign * offset).abs() < tol
        })
    }
}

/// The faces of a body that lie on a plane, in the order of the reference keys.
pub(in crate::steps::part) fn planar_faces(world: &BddWorld, body: usize) -> Vec<PlanarFace> {
    let keys = face_keys(world, body).into_iter();
    keys.filter_map(|key| planar_face(world, body, key))
        .collect()
}

/// The planar face of a body that is highest along Z.
pub(in crate::steps::part) fn top_planar_face(world: &BddWorld, body: usize) -> PlanarFace {
    let height = |face: &PlanarFace| face.offset * face.normal[2];
    let faces = planar_faces(world, body).into_iter();
    let level = faces.filter(|face| face.normal[2].abs() > 1.0 - LEVEL_FACE_TOL);
    level
        .max_by(|a, b| height(a).total_cmp(&height(b)))
        .unwrap_or_else(|| panic!("body {body}: expected a planar face that is normal to Z"))
}

/// The flat end of a cylinder: a planar face with one closed edge as its only boundary.
pub(in crate::steps::part) fn circular_end_face(world: &BddWorld) -> PlanarFace {
    let bodies = 0..body_count(world);
    let mut faces = bodies.flat_map(|body| planar_faces(world, body));
    faces
        .find(|face| face.loop_edges == [1])
        .expect("a planar face with one circular edge")
}

pub(in crate::steps::part) fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a.iter().zip(b).map(|(a, b)| a * b).sum()
}

pub(in crate::steps::part) fn face_keys(world: &BddWorld, body: usize) -> Vec<String> {
    let faces = body_keys(world, body).faces.unwrap_or_default();
    faces.into_iter().map(|face| face.key).collect()
}

pub(in crate::steps::part) fn edge_keys(world: &BddWorld, body: usize) -> Vec<String> {
    let edges = body_keys(world, body).edges.unwrap_or_default();
    edges.into_iter().map(|edge| edge.key).collect()
}

fn body_keys(world: &BddWorld, body: usize) -> BodyTopology {
    let client = world.client().expect("wire client");
    let keys = client.model().reference_keys();
    let mut bodies = keys
        .expect("model.referenceKeys")
        .bodies
        .unwrap_or_default();
    let count = bodies.len();
    assert!(body < count, "body {body}: expected one of {count} bodies");
    bodies.swap_remove(body)
}

fn planar_face(world: &BddWorld, body: usize, key: String) -> Option<PlanarFace> {
    let args = BodyFaceGeometryArgs {
        body_index: i64::try_from(body).expect("body index"),
        face_key: key.clone(),
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let geometry = client.body().face_geometry(&args);
    let geometry = geometry.unwrap_or_else(|e| panic!("body.faceGeometry({args:?}): {e}"));
    let surface = geometry.surface;
    if surface.kind != "plane" {
        return None;
    }
    let (origin, normal) = (vector3(surface.origin), vector3(surface.normal));
    let offset = dot(origin, normal);
    let loops = geometry.loops.unwrap_or_default().into_iter();
    let loop_edges = loops.map(|edges| edges.uses.map_or(0, |uses| uses.len()));
    Some(PlanarFace {
        key,
        normal,
        offset,
        loop_edges: loop_edges.collect(),
    })
}

fn vector3(raw: Option<Vec<f64>>) -> [f64; 3] {
    let raw = raw.unwrap_or_default();
    raw.try_into()
        .unwrap_or_else(|raw| panic!("face plane {raw:?}: expected three numbers"))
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

pub(in crate::steps::part) fn body_count(world: &BddWorld) -> usize {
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
/// The solid bodies of the part; `body.list` also gives the surface bodies.
pub(in crate::steps::part) fn assert_solids(world: &BddWorld, expected: usize) {
    let solids = body_count(world) - work_surface_count(world);
    assert_eq!(solids, expected, "solid bodies");
}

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

/// Create a work plane through the line `refs[0]`, at `angle` to the plane `refs[1]`; return its index.
pub(in crate::steps::part) fn create_angled_work_plane(
    world: &BddWorld,
    refs: &[&str],
    angle: &str,
) -> i64 {
    let args = CreateWorkPlaneArgs {
        kind: WORK_PLANE_LINE_PLANE_ANGLE.0.to_string(),
        refs: Some(refs.iter().map(|s| (*s).to_owned()).collect()),
        angle: angle.to_owned(),
        ..Default::default()
    };
    add_work_plane(world, &args)
}

/// Make a work plane; the result is its position in the list of the work planes.
pub(in crate::steps::part) fn add_work_plane(world: &BddWorld, args: &CreateWorkPlaneArgs) -> i64 {
    let client = world.client().expect("wire client");
    let created = client.work_planes().create(args);
    created
        .unwrap_or_else(|e| panic!("workPlanes.create({args:?}) failed: {e}"))
        .index
}

/// Thicken or offset the face `key`; `operation` is `"join"`, `"newSolid"`, or `"surface"`.
pub(in crate::steps::part) fn thicken_face(
    world: &mut BddWorld,
    key: &str,
    thickness: &str,
    operation: &str,
) {
    let args = json!({ "faceRefs": [key], "thickness": thickness, "operation": operation });
    add_feature_wire(world, featureargs::KIND_THICKEN, args);
}

/// Make a surface body from each of the first `count` planar faces of the first body.
pub(in crate::steps::part) fn copy_planar_faces(world: &mut BddWorld, count: usize) {
    let faces = planar_faces(world, 0);
    let found = faces.len();
    assert!(found >= count, "expected {count} planar faces, got {found}");
    for face in faces.into_iter().take(count) {
        thicken_face(world, &face.key, "0 mm", "surface");
    }
}

/// Create a work plane via `workPlanes.create`.
pub(in crate::steps::part) fn create_work_plane(
    world: &BddWorld,
    kind: &str,
    refs: &[&str],
    offset: &str,
) {
    let args = CreateWorkPlaneArgs {
        kind: kind.to_owned(),
        refs: Some(refs.iter().map(|s| (*s).to_owned()).collect()),
        offset: offset.to_owned(),
        ..Default::default()
    };
    add_work_plane(world, &args);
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

#[cfg(test)]
mod tests {
    use super::PlanarFace;

    #[test]
    fn a_planar_face_matches_its_plane_in_both_directions_and_no_other_plane() {
        let face = PlanarFace {
            key: "face".into(),
            normal: [-1.0, 0.0, 0.0],
            offset: -3.0,
            loop_edges: vec![4],
        };
        assert!(face.matches([-1.0, 0.0, 0.0], -3.0, 1.0e-6));
        assert!(face.matches([1.0, 0.0, 0.0], 3.0, 1.0e-6));
        assert!(!face.matches([1.0, 0.0, 0.0], -3.0, 1.0e-6));
        assert!(!face.matches([0.0, 1.0, 0.0], 3.0, 1.0e-6));
    }
}
