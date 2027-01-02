// SPDX-License-Identifier: GPL-2.0-only
//! Wire handler for canonical F11 ASCII STL mesh placement (`mesh`) deserializing
//! `oblikovati_api::wire::featureargs::Mesh` (#4258, #4261).

use crate::{
    document::PartDocument,
    eval::PartEvaluationService,
    feature::{
        part::PartFeatureDefinition,
        surfacing_feature::{
            MeshFeatureOptions, SurfacingInputRefs, SurfacingMeshKind, SurfacingOperation,
        },
    },
    features::{wire_helpers::wire_err, wire_surfacing_refs::finalize_with_mesh_options},
    surfacing::mesh::TriangleMesh,
};
use oblikovati_api::wire::featureargs::{KIND_MESH, Mesh};
use oblikovati_foundation::DomainError;
use serde_json::Value;

/// Parse `features.add` for canonical `mesh` using `featureargs::Mesh`.
pub(crate) fn wire_add_mesh(
    doc: &mut PartDocument,
    _eval: &mut PartEvaluationService,
    p: &Value,
) -> Result<(String, PartFeatureDefinition), DomainError> {
    let args: Mesh = serde_json::from_value(p.clone()).map_err(|e| wire_err(KIND_MESH, e))?;
    let mesh = parse_ascii_stl_mesh(&load_ascii_stl(&args.path)?)?;
    let (op, opts) = placed_mesh_op(mesh, args.solid);
    finalize_with_mesh_options(doc, KIND_MESH, op, SurfacingInputRefs::default(), opts)
}

fn placed_mesh_op(mesh: TriangleMesh, solid: bool) -> (SurfacingOperation, MeshFeatureOptions) {
    let op = SurfacingOperation::MeshSurface {
        kind: SurfacingMeshKind::NurbsToMesh,
        mesh,
        iterations: 0,
        factor: 0.0,
        inputs: Default::default(),
    };
    let opts = MeshFeatureOptions {
        solid,
        target_spans: None,
    };
    (op, opts)
}

fn load_ascii_stl(raw_path: &str) -> Result<String, DomainError> {
    let trimmed = raw_path.trim();
    if trimmed.is_empty() {
        return Err(wire_err("mesh.path", "non-empty ASCII STL file path"));
    }
    if trimmed.starts_with("solid ") || trimmed.starts_with("solid\n") {
        return Ok(trimmed.to_owned());
    }
    std::fs::read_to_string(trimmed).map_err(|e| {
        wire_err(
            "mesh.path",
            format!("readable ASCII STL at {trimmed:?}: {e}"),
        )
    })
}

fn parse_ascii_stl_mesh(text: &str) -> Result<TriangleMesh, DomainError> {
    let mut vertices = Vec::new();
    let mut triangles = Vec::new();
    let mut facet = Vec::with_capacity(3);
    for line in text.lines() {
        if let Some(pt) = parse_stl_vertex_line(line)? {
            push_stl_vertex(pt, &mut vertices, &mut facet, &mut triangles);
        }
    }
    if triangles.is_empty() {
        return Err(wire_err(KIND_MESH, "ASCII STL with at least one triangle"));
    }
    TriangleMesh::new(vertices, triangles).map_err(|e| wire_err(KIND_MESH, e))
}

fn push_stl_vertex(
    pt: [f64; 3],
    vertices: &mut Vec<[f64; 3]>,
    facet: &mut Vec<usize>,
    triangles: &mut Vec<[usize; 3]>,
) {
    let idx = vertices.len();
    vertices.push(pt);
    facet.push(idx);
    if facet.len() == 3 {
        triangles.push([facet[0], facet[1], facet[2]]);
        facet.clear();
    }
}

fn parse_stl_vertex_line(line: &str) -> Result<Option<[f64; 3]>, DomainError> {
    let Some(rest) = line.trim_ascii_start().strip_prefix("vertex ") else {
        return Ok(None);
    };
    // A large mesh has millions of these lines, thus the text is ASCII and the list has its size.
    let mut coords: Vec<f64> = Vec::with_capacity(3);
    for token in rest.split_ascii_whitespace() {
        coords.push(token.parse().map_err(|cause| {
            wire_err(KIND_MESH, format!("valid STL vertex coordinates: {cause}"))
        })?);
    }
    if coords.len() != 3 || coords.iter().any(|v| !v.is_finite()) {
        return Err(wire_err(
            KIND_MESH,
            format!("3 finite vertex coordinates, got {coords:?}"),
        ));
    }
    Ok(Some([coords[0], coords[1], coords[2]]))
}
