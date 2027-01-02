// SPDX-License-Identifier: GPL-2.0-only
//! The mesh tools that make curves: the borders of a mesh, and the lines in which two meshes cross.
//! The curves have degree 1 and no link to the meshes (#4405).
use crate::{
    feature::surfacing_feature::mesh_of_body,
    features::{
        panel_input::{PanelInput, PanelRequest},
        spec::prelude::*,
        wire_surfacing_refs::{live_snapshot, surface_reference_in},
    },
    surfacing::mesh::{TriangleMesh, border_loops, mesh_intersection, weld_duplicate_vertices},
    tolerances::GEOMETRIC_COINCIDENCE_TOL,
};
use oblikovati_api::wire::featureargs::{KIND_CV_CURVE, SurfacingEntityRef};
use serde_json::json;

/// One closed curve for each border of the selected mesh.
pub(super) fn boundary_curves(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    input.single_pick("surfaces")?;
    let mesh = picked_meshes(input)?.remove(0);
    let loops = border_loops(&mesh).map_err(|cause| input.refuse("surfaces", cause))?;
    let closed = loops.into_iter().map(|border| {
        let border = border.iter().chain(border.first());
        border.map(|at| mesh.vertices[*at]).collect()
    });
    curves(input, closed.collect(), "a mesh with a border")
}

/// One curve for each line in which the two selected meshes or surfaces cross.
pub(super) fn crossing_curves(input: &mut PanelInput<'_>) -> Result<PanelRequest, DomainError> {
    let meshes = picked_meshes(input)?;
    let [one, other] = &meshes[..] else {
        return Err(input.refuse("surfaces", "two meshes or surfaces"));
    };
    // Each triangle of a mesh is a face, thus two picks can be on one mesh (#4405).
    if one == other {
        return Err(input.refuse("surfaces", "two different meshes or surfaces"));
    }
    let found = mesh_intersection(one, other);
    curves(input, found, "objects that cross: there is no intersection")
}

fn curves(
    input: &PanelInput<'_>,
    paths: Vec<Vec<[f64; 3]>>,
    expected: &str,
) -> Result<PanelRequest, DomainError> {
    let curve =
        |points| PanelRequest::feature(KIND_CV_CURVE, json!({ "points": points, "degree": 1 }));
    let mut curves = paths.into_iter().map(curve);
    let first = curves.next();
    let first = first.ok_or_else(|| input.refuse("surfaces", expected))?;
    Ok(first.and(curves.collect()))
}

/// The selected meshes, each with one vertex for each place.
fn picked_meshes(input: &mut PanelInput<'_>) -> Result<Vec<TriangleMesh>, DomainError> {
    let keys = input.surfaces("surfaces")?.into_iter();
    let keys: Vec<String> = keys.collect();
    keys.into_iter()
        .map(|key| mesh_of_pick(input, key))
        .collect()
}

fn mesh_of_pick(input: &PanelInput<'_>, key: String) -> Result<TriangleMesh, DomainError> {
    let mesh = mesh_of_key(input, key)?;
    weld_duplicate_vertices(&mesh, GEOMETRIC_COINCIDENCE_TOL)
        .map_err(|cause| input.refuse("surfaces", cause))
}

/// The mesh with its own vertices, as the operations of the API read it.
pub(super) fn mesh_of_key(
    input: &PanelInput<'_>,
    reference_key: String,
) -> Result<TriangleMesh, DomainError> {
    let selector = SurfacingEntityRef {
        reference_key,
        ..Default::default()
    };
    let surface = surface_reference_in((input.doc, input.part), &selector, "surfaces")?;
    let sources = live_snapshot(input.doc, input.part, [&surface]);
    let mesh = mesh_of_body(&sources, &surface, input.doc.first_rolled_back());
    mesh.map_err(|cause| input.refuse("surfaces", cause))
}
