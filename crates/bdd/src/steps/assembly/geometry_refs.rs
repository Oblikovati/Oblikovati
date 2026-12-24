// SPDX-License-Identifier: GPL-2.0-only
//! Real reference keys for the faces and the edges that the assembly scenarios name in words.
//!
//! The reader activates the document of the component, because only an active part gives its
//! reference keys, and activates the assembly again after that.

use super::helpers::{list_occurrences, record_wire, show_document, wait_for_widget};
use crate::world::BddWorld;
use oblikovati_api::{
    types::{BrepSurfaceDef, WORK_PLANE_OFFSET, WORK_REF_YZ_PLANE},
    wire::{
        BodyEdgeGeometryArgs, BodyFaceGeometryArgs, BodyTopology, ConstraintGeomRef,
        CreateWorkPlaneArgs, OccurrenceInfo, TopologyRef,
    },
};

/// The planar side that looks at the other component.
pub(super) const FACING_SIDE: &str = "facing side";
pub(super) const CURVED_FACE: &str = "curved face";
pub(super) const OPENING_EDGE: &str = "opening edge";
/// A straight edge in the direction of the local Y axis.
pub(super) const Y_EDGE: &str = "Y edge";

/// The name of each work plane starts so.
const WORK_PLANE: &str = "Work Plane";

/// Create a work plane of the open assembly for each offset from YZ; returns the names.
pub(super) fn add_offset_planes(world: &mut BddWorld, offsets: &[&str]) -> Vec<String> {
    record_wire(world, "workPlanes.create");
    let add = |offset: &&str| {
        let made =
            world
                .client()
                .expect("wire client")
                .work_planes()
                .create(&CreateWorkPlaneArgs {
                    kind: WORK_PLANE_OFFSET.0.into_owned(),
                    refs: Some(vec![WORK_REF_YZ_PLANE.to_owned()]),
                    offset: (*offset).to_owned(),
                    ..Default::default()
                });
        made.unwrap_or_else(|e| panic!("workPlanes.create at {offset:?}: {e}"))
            .name
    };
    let names: Vec<String> = offsets.iter().map(add).collect();
    for name in &names {
        wait_for_widget(world, name);
    }
    names
}

fn work_plane_ref(world: &BddWorld, name: &str) -> String {
    let listed = world.client().expect("wire client").work_planes().list();
    let planes = listed.expect("workPlanes.list should succeed").planes;
    let mut planes = planes.unwrap_or_default().into_iter();
    let plane = planes.find(|plane| plane.name == name);
    plane
        .unwrap_or_else(|| panic!("{name:?}: expected a work plane of the assembly"))
        .ref_
}

/// Refer to `entity` of `occurrence`; one of the names above becomes a reference key.
pub(super) fn geometry_ref(
    world: &mut BddWorld,
    [occurrence, other]: [u64; 2],
    entity: &str,
) -> ConstraintGeomRef {
    if entity.starts_with(WORK_PLANE) {
        return ConstraintGeomRef {
            occurrence,
            entity: work_plane_ref(world, entity),
        };
    }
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
    show_document(world, part);
    let key = match entity {
        FACING_SIDE => facing_face(world, toward),
        CURVED_FACE => face_of(world, |surface| surface.kind == "cylinder"),
        OPENING_EDGE => edge_of(world, |[_, _, closed]| closed == 1.0),
        _ => edge_of(world, |[x, y, closed]| closed == 0.0 && y > x),
    };
    show_document(world, assembly);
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

/// An entity of the active part. A key without the number of its body is not enough: the API reads
/// a face or an edge from one body, and a part can have more of them (#4433).
struct BodyEntity {
    body_index: i64,
    key: String,
}

fn faces(world: &mut BddWorld) -> Vec<BodyEntity> {
    topology(world, |body| body.faces.unwrap_or_default())
}

fn topology(world: &mut BddWorld, select: fn(BodyTopology) -> Vec<TopologyRef>) -> Vec<BodyEntity> {
    record_wire(world, "model.referenceKeys");
    let client = world.client().expect("wire client");
    let found = client.model().reference_keys();
    let found = found.expect("model.referenceKeys should succeed");
    entities(found.bodies.unwrap_or_default(), select)
}

fn entities(
    bodies: Vec<BodyTopology>,
    select: fn(BodyTopology) -> Vec<TopologyRef>,
) -> Vec<BodyEntity> {
    let of_body = |(body_index, body)| {
        let found = select(body).into_iter();
        found.map(move |entity| BodyEntity {
            body_index,
            key: entity.key,
        })
    };
    (0..).zip(bodies).flat_map(of_body).collect()
}

fn surface(world: &BddWorld, face: &BodyEntity) -> BrepSurfaceDef {
    let client = world.client().expect("wire client");
    let read = client.body().face_geometry(&BodyFaceGeometryArgs {
        body_index: face.body_index,
        face_key: face.key.clone(),
        ..Default::default()
    });
    read.unwrap_or_else(|e| panic!("body.faceGeometry {:?}: {e}", face.key))
        .surface
}

fn face_of(world: &mut BddWorld, accepts: fn(&BrepSurfaceDef) -> bool) -> Option<String> {
    let mut found = faces(world).into_iter();
    let face = found.find(|face| accepts(&surface(world, face)));
    face.map(|face| face.key)
}

/// The plane square to `toward` that lies the farthest in that direction.
fn facing_face(world: &mut BddWorld, toward: [f64; 3]) -> Option<String> {
    let mut axes = [0, 1, 2];
    axes.sort_by(|a, b| toward[*b].abs().total_cmp(&toward[*a].abs()));
    let axis = axes[0];
    let mut best: Option<(f64, String)> = None;
    for face in faces(world) {
        let plane = surface(world, &face);
        let part = |values: &Option<Vec<f64>>| values.as_ref().map_or(0.0, |v| v[axis]);
        let is_square = plane.kind == "plane" && part(&plane.normal).abs() > 0.9;
        let reach = part(&plane.origin) * toward[axis].signum();
        if is_square && best.as_ref().is_none_or(|(farthest, _)| reach > *farthest) {
            best = Some((reach, face.key));
        }
    }
    best.map(|(_, key)| key)
}

/// The first edge that `accepts` takes: its reach in X, its reach in Y, and 1 for a circle.
fn edge_of(world: &mut BddWorld, accepts: fn([f64; 3]) -> bool) -> Option<String> {
    let mut edges = topology(world, |body| body.edges.unwrap_or_default()).into_iter();
    let edge = edges.find(|edge| accepts(edge_shape(world, edge)));
    edge.map(|edge| edge.key)
}

fn edge_shape(world: &BddWorld, edge: &BodyEntity) -> [f64; 3] {
    let client = world.client().expect("wire client");
    let read = client.body().edge_geometry(&BodyEdgeGeometryArgs {
        body_index: edge.body_index,
        edge_key: edge.key.clone(),
        ..Default::default()
    });
    let read = read.unwrap_or_else(|e| panic!("body.edgeGeometry {:?}: {e}", edge.key));
    let turns = read.curve.sweep_angle.abs() / std::f64::consts::TAU;
    let ends = read.curve.points.unwrap_or_default();
    let reach = |axis: usize| match ends.len() {
        6 => (ends[3 + axis] - ends[axis]).abs(),
        _ => 0.0,
    };
    [reach(0), reach(1), f64::from(u8::from(turns > 0.99))]
}

#[cfg(test)]
#[path = "geometry_refs_tests.rs"]
mod tests;
