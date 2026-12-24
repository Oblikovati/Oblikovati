// SPDX-License-Identifier: GPL-2.0-only
//! Real reference keys for the faces and the edges that the assembly scenarios name in words.
//!
//! The reader activates the document of the component, because only an active part gives its
//! reference keys, and activates the assembly again after that.

use super::helpers::{activate_document_id, list_occurrences, record_wire};
use crate::world::BddWorld;
use oblikovati_api::{
    types::BrepSurfaceDef,
    wire::{BodyEdgeGeometryArgs, BodyFaceGeometryArgs, ConstraintGeomRef, OccurrenceInfo},
};

/// The planar side that looks at the other component.
pub(super) const FACING_SIDE: &str = "facing side";
pub(super) const CURVED_FACE: &str = "curved face";
pub(super) const OPENING_EDGE: &str = "opening edge";
/// A straight edge in the direction of the local Y axis.
pub(super) const Y_EDGE: &str = "Y edge";

/// Refer to `entity` of `occurrence`; one of the names above becomes a reference key.
pub(super) fn geometry_ref(
    world: &mut BddWorld,
    [occurrence, other]: [u64; 2],
    entity: &str,
) -> ConstraintGeomRef {
    let described = [FACING_SIDE, CURVED_FACE, OPENING_EDGE, Y_EDGE].contains(&entity);
    let entity = match described {
        true => described_key(world, [occurrence, other], entity),
        false => entity.to_owned(),
    };
    ConstraintGeomRef { occurrence, entity }
}

fn described_key(world: &mut BddWorld, [occurrence, other]: [u64; 2], entity: &str) -> String {
    let assembly = world.shell.active_document_id.expect("an active assembly");
    let occurrences = list_occurrences(world);
    let placed = |id| occurrences.iter().find(|placed| placed.id == id);
    let own = placed(occurrence).unwrap_or_else(|| panic!("occurrence {occurrence}: not found"));
    let toward = placed(other).map_or([1.0, 0.0, 0.0], |other| local_direction(own, other));
    let part = component_document(world, own);
    activate_document_id(world, part);
    let key = match entity {
        FACING_SIDE => facing_face(world, toward),
        CURVED_FACE => face_of(world, |surface| surface.kind == "cylinder"),
        OPENING_EDGE => edge_of(world, |[_, _, closed]| closed == 1.0),
        _ => edge_of(world, |[x, y, closed]| closed == 0.0 && y > x),
    };
    activate_document_id(world, assembly);
    key.unwrap_or_else(|| panic!("{entity} of {:?}: expected one, found none", own.name))
}

/// The direction from `own` to `other` in the axes of `own`.
fn local_direction(own: &OccurrenceInfo, other: &OccurrenceInfo) -> [f64; 3] {
    let cells = own.transform.cells;
    let delta = [3, 7, 11].map(|cell| other.transform.cells[cell] - cells[cell]);
    [0, 1, 2].map(|axis| (0..3).map(|row| cells[4 * row + axis] * delta[row]).sum())
}

/// The open document of the component. The API does not tell it, but an assembly loads its parts in
/// the order of their first occurrence; more occurrences than parts share the last part.
fn component_document(world: &BddWorld, occurrence: &OccurrenceInfo) -> u64 {
    let placed = list_occurrences(world);
    let index = placed.iter().position(|placed| placed.id == occurrence.id);
    let client = world.client().expect("wire client");
    let listed = client.documents().list();
    let open = listed.expect("documents.list should succeed").documents;
    let parts: Vec<_> = open.into_iter().flatten().filter(is_part).collect();
    let index = index.unwrap_or_default().min(parts.len().saturating_sub(1));
    let part = parts.get(index);
    part.unwrap_or_else(|| panic!("{:?}: expected an open part, got none", occurrence.name))
        .id
}

fn is_part(document: &oblikovati_api::wire::DocumentInfo) -> bool {
    document.type_ == "part"
}

fn face_keys(world: &mut BddWorld) -> Vec<String> {
    topology_keys(world, |body| body.faces.unwrap_or_default())
}

fn topology_keys(
    world: &mut BddWorld,
    select: fn(oblikovati_api::wire::BodyTopology) -> Vec<oblikovati_api::wire::TopologyRef>,
) -> Vec<String> {
    record_wire(world, "model.referenceKeys");
    let client = world.client().expect("wire client");
    let found = client.model().reference_keys();
    let bodies = found.expect("model.referenceKeys should succeed").bodies;
    let bodies = bodies.unwrap_or_default().into_iter();
    bodies.flat_map(select).map(|entity| entity.key).collect()
}

fn surface(world: &BddWorld, face_key: &str) -> BrepSurfaceDef {
    let client = world.client().expect("wire client");
    let read = client.body().face_geometry(&BodyFaceGeometryArgs {
        face_key: face_key.to_owned(),
        ..Default::default()
    });
    read.unwrap_or_else(|e| panic!("body.faceGeometry {face_key:?}: {e}"))
        .surface
}

fn face_of(world: &mut BddWorld, accepts: fn(&BrepSurfaceDef) -> bool) -> Option<String> {
    let mut keys = face_keys(world).into_iter();
    keys.find(|key| accepts(&surface(world, key)))
}

/// The plane square to `toward` that lies the farthest in that direction.
fn facing_face(world: &mut BddWorld, toward: [f64; 3]) -> Option<String> {
    let mut axes = [0, 1, 2];
    axes.sort_by(|a, b| toward[*b].abs().total_cmp(&toward[*a].abs()));
    let axis = axes[0];
    let mut best: Option<(f64, String)> = None;
    for key in face_keys(world) {
        let plane = surface(world, &key);
        let part = |values: &Option<Vec<f64>>| values.as_ref().map_or(0.0, |v| v[axis]);
        let is_square = plane.kind == "plane" && part(&plane.normal).abs() > 0.9;
        let reach = part(&plane.origin) * toward[axis].signum();
        if is_square && best.as_ref().is_none_or(|(farthest, _)| reach > *farthest) {
            best = Some((reach, key));
        }
    }
    best.map(|(_, key)| key)
}

/// The first edge that `accepts` takes: its reach in X, its reach in Y, and 1 for a circle.
fn edge_of(world: &mut BddWorld, accepts: fn([f64; 3]) -> bool) -> Option<String> {
    let mut keys = topology_keys(world, |body| body.edges.unwrap_or_default()).into_iter();
    keys.find(|key| accepts(edge_shape(world, key)))
}

fn edge_shape(world: &BddWorld, edge_key: &str) -> [f64; 3] {
    let client = world.client().expect("wire client");
    let read = client.body().edge_geometry(&BodyEdgeGeometryArgs {
        edge_key: edge_key.to_owned(),
        ..Default::default()
    });
    let read = read.unwrap_or_else(|e| panic!("body.edgeGeometry {edge_key:?}: {e}"));
    let turns = read.curve.sweep_angle.abs() / std::f64::consts::TAU;
    let ends = read.curve.points.unwrap_or_default();
    let reach = |axis: usize| match ends.len() {
        6 => (ends[3 + axis] - ends[axis]).abs(),
        _ => 0.0,
    };
    [reach(0), reach(1), f64::from(u8::from(turns > 0.99))]
}
