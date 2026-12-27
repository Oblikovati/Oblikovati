// SPDX-License-Identifier: GPL-2.0-only
use super::{
    result_names::require_unique,
    section_body::{SectionBodyTarget, bind_named_faces_and_edges_section_body, incident_names},
    *,
};
use crate::identity::SemanticReferenceName;
use crate::kernel::revolve::{RevolveCandidate, RevolveFaceRole, SurfaceRevolveCandidate};
use martensite_tkbrep::{
    brep_adaptor::{BRepAdaptorCurve, BRepAdaptorSurface},
    topexp::Explorer,
    topods,
};
use martensite_tkg3d::adaptor3d::{Adaptor3dCurve, Adaptor3dSurface};
use martensite_tkmath::geom_abs::{CurveType, SurfaceType};

impl BlendNamedTopology {
    pub(in crate::kernel::prism::named) fn from_revolve(
        history: &DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
        sketch_id: u64,
        cand: RevolveCandidate,
    ) -> Result<Self, String> {
        let achieved = Some(cand.achieved_tolerance());
        let body = revolve_body_key(document, feature, "revolve", sketch_id)?;
        let faces = name_revolve_faces(document, feature, sketch_id, "revolve", cand.faces)?;
        require_unique(&faces)?;
        let edges = revolve_edges(document, feature, sketch_id, &cand.shape, &faces)?;
        let ctx = (history, document, feature);
        let target = SectionBodyTarget::new(ctx, body, cand.shape, cand.resolution, achieved);
        bind_named_faces_and_edges_section_body(target, faces, edges)
    }

    pub(in crate::kernel::prism::named) fn from_surface_revolve(
        history: &DocumentEditHistory,
        document: DocumentGuid,
        feature: FeatureId,
        sketch_id: u64,
        cand: SurfaceRevolveCandidate,
    ) -> Result<Self, String> {
        let achieved = Some(cand.achieved_tolerance());
        let body = revolve_body_key(document, feature, "surface-revolve", sketch_id)?;
        let faces =
            name_revolve_faces(document, feature, sketch_id, "surface-revolve", cand.faces)?;
        require_unique(&faces)?;
        let trims = (cand.start_trim.as_ref(), cand.end_trim.as_ref());
        let ids = (document, feature, sketch_id);
        let edges = name_surface_revolve_edges(ids, &cand.shell, &faces, trims)?;
        let ctx = (history, document, feature);
        let target = SectionBodyTarget::new(ctx, body, cand.shell, cand.resolution, achieved);
        bind_named_faces_and_edges_section_body(target, faces, edges)
    }
}

fn revolve_body_key(
    document: DocumentGuid,
    feature: FeatureId,
    namespace: &str,
    sketch_id: u64,
) -> Result<Vec<u8>, String> {
    SemanticReferenceName::new(document, feature.0, 4, namespace, "body", &[sketch_id])?.encode()
}

fn revolve_edges(
    document: DocumentGuid,
    feature: FeatureId,
    sketch_id: u64,
    shape: &Shape,
    faces: &[(Vec<u8>, Shape)],
) -> Result<NamedShapeList, String> {
    if let Some(seams) = name_periodic_torus_seams(document, feature, sketch_id, shape, faces)? {
        return Ok(seams);
    }
    incident_names(document, feature, shape, ShapeEnum::Edge, 2, faces)
}

fn name_revolve_faces(
    document: DocumentGuid,
    feature: FeatureId,
    sketch_id: u64,
    namespace: &str,
    source_faces: Vec<(RevolveFaceRole, Shape)>,
) -> Result<Vec<(Vec<u8>, Shape)>, String> {
    source_faces
        .into_iter()
        .map(|(role, shape)| {
            Ok((
                revolve_face_key(document, feature, sketch_id, namespace, role)?,
                shape,
            ))
        })
        .collect()
}

fn revolve_face_key(
    document: DocumentGuid,
    feature: FeatureId,
    sketch_id: u64,
    namespace: &str,
    role: RevolveFaceRole,
) -> Result<Vec<u8>, String> {
    let (tag, ids): (&str, Vec<u64>) = match role {
        RevolveFaceRole::Start => ("start", vec![sketch_id]),
        RevolveFaceRole::End => ("end", vec![sketch_id]),
        RevolveFaceRole::ProfileEdge(c) => ("side", vec![sketch_id, c]),
    };
    SemanticReferenceName::new(document, feature.0, 1, namespace, tag, &ids)?.encode()
}

fn name_surface_revolve_edges(
    ctx: (DocumentGuid, FeatureId, u64),
    shell: &Shape,
    faces: &[(Vec<u8>, Shape)],
    (start_trim, end_trim): (Option<&Shape>, Option<&Shape>),
) -> Result<Vec<(Vec<u8>, Shape)>, String> {
    let trims = (wire_edges(start_trim)?, wire_edges(end_trim)?);
    let mut unique = IndexedMapOfShape::default();
    topexp::map_shapes_of_type(shell, ShapeEnum::Edge, &mut unique)
        .map_err(|c| format!("surface revolve edges: {c}"))?;
    let named: Vec<_> = (1..=unique.extent())
        .map(|i| name_indexed_revolve_edge(ctx, faces, &trims, &unique, i))
        .collect::<Result<_, _>>()?;
    require_unique(&named)?;
    Ok(named)
}

fn name_indexed_revolve_edge(
    ctx: (DocumentGuid, FeatureId, u64),
    faces: &[(Vec<u8>, Shape)],
    trims: &(Vec<Shape>, Vec<Shape>),
    unique: &IndexedMapOfShape,
    index: usize,
) -> Result<(Vec<u8>, Shape), String> {
    let edge = unique
        .find_key(index)
        .map_err(|c| format!("surface revolve edge {index}: {c}"))?
        .clone();
    name_one_surface_revolve_edge(ctx, faces, trims, edge)
}

fn name_one_surface_revolve_edge(
    (doc, feature, sketch_id): (DocumentGuid, FeatureId, u64),
    faces: &[(Vec<u8>, Shape)],
    (start_edges, end_edges): &(Vec<Shape>, Vec<Shape>),
    edge: Shape,
) -> Result<(Vec<u8>, Shape), String> {
    let parents = incident_face_keys(faces, &edge)?;
    let role = surface_revolve_edge_role(&edge, start_edges, end_edges, parents.len());
    let ids = edge_sources(sketch_id, &parents);
    let key =
        SemanticReferenceName::new(doc, feature.0, 2, "surface-revolve", role, &ids)?.encode()?;
    Ok((key, edge))
}

fn incident_face_keys<'a>(
    faces: &'a [(Vec<u8>, Shape)],
    edge: &Shape,
) -> Result<Vec<&'a [u8]>, String> {
    let mut parents: Vec<&[u8]> = faces
        .iter()
        .filter(|(_, f)| face_contains_edge(f, edge))
        .map(|(k, _)| k.as_slice())
        .collect();
    parents.sort_unstable();
    if parents.is_empty() {
        return Err("surface revolve edge has no named incident face".into());
    }
    Ok(parents)
}

fn surface_revolve_edge_role(
    edge: &Shape,
    start_edges: &[Shape],
    end_edges: &[Shape],
    parent_count: usize,
) -> &'static str {
    if start_edges.iter().any(|item| item.is_same(edge)) {
        "start-trim"
    } else if end_edges.iter().any(|item| item.is_same(edge)) {
        "end-trim"
    } else if parent_count == 1 {
        "seam"
    } else {
        "shared"
    }
}

fn edge_sources(sketch_id: u64, parents: &[&[u8]]) -> Vec<u64> {
    let mut ids = Vec::with_capacity(1 + parents.len());
    ids.push(sketch_id);
    for parent in parents {
        let mut hash = 14695981039346656037_u64;
        for byte in *parent {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(1099511628211);
        }
        ids.push(hash);
    }
    ids
}

fn wire_edges(wire: Option<&Shape>) -> Result<Vec<Shape>, String> {
    let Some(wire) = wire else {
        return Ok(Vec::new());
    };
    Explorer::new(wire, ShapeEnum::Edge, ShapeEnum::Shape)
        .map(|iter| iter.collect())
        .map_err(|cause| format!("surface revolve trim edges: {cause}"))
}

fn face_contains_edge(face: &Shape, edge: &Shape) -> bool {
    Explorer::new(face, ShapeEnum::Edge, ShapeEnum::Shape)
        .ok()
        .is_some_and(|mut iter| iter.any(|candidate| candidate.is_same(edge)))
}

type NamedShapeList = Vec<(Vec<u8>, Shape)>;

/// Name the two periodic seam circles of a full 360-degree torus solid by their geometric
/// orientation relative to the torus revolution axis (parallel vs meridian seam).
fn name_periodic_torus_seams(
    document: DocumentGuid,
    feature: FeatureId,
    sketch_id: u64,
    solid: &Shape,
    faces: &[(Vec<u8>, Shape)],
) -> Result<Option<NamedShapeList>, String> {
    let Some(axis) = torus_axis_of_single_face(faces)? else {
        return Ok(None);
    };
    let all_edges = shapes(solid, ShapeEnum::Edge)?;
    if all_edges.len() != 2 {
        return Ok(None);
    }
    let Some(named) = name_torus_seam_edges(document, feature, sketch_id, all_edges, axis)? else {
        return Ok(None);
    };
    require_unique(&named)?;
    Ok(Some(named))
}

fn name_torus_seam_edges(
    document: DocumentGuid,
    feature: FeatureId,
    sketch_id: u64,
    edges: Vec<Shape>,
    axis: [f64; 3],
) -> Result<Option<NamedShapeList>, String> {
    let mut named = Vec::with_capacity(edges.len());
    for edge in edges {
        let Some(role) = torus_seam_role(&edge, axis)? else {
            return Ok(None);
        };
        let key =
            SemanticReferenceName::new(document, feature.0, 2, "revolve", role, &[sketch_id])?
                .encode()?;
        named.push((key, edge));
    }
    Ok(Some(named))
}

fn torus_axis_of_single_face(faces: &[(Vec<u8>, Shape)]) -> Result<Option<[f64; 3]>, String> {
    let [(_, face)] = faces else {
        return Ok(None);
    };
    let native_face = topods::face(face).map_err(|c| c.to_string())?;
    let surf = BRepAdaptorSurface::with_face(&native_face, false).map_err(|c| c.to_string())?;
    if surf.get_type().map_err(|c| c.to_string())? != SurfaceType::Torus {
        return Ok(None);
    }
    let torus = surf.torus().map_err(|c| c.to_string())?;
    Ok(Some(*torus.position().direction().coordinates()))
}

fn torus_seam_role(edge: &Shape, axis: [f64; 3]) -> Result<Option<&'static str>, String> {
    let native_edge = topods::edge(edge).map_err(|c| c.to_string())?;
    let curve = BRepAdaptorCurve::with_edge(&native_edge).map_err(|c| c.to_string())?;
    if curve.get_type().map_err(|c| c.to_string())? != CurveType::Circle {
        return Ok(None);
    }
    let normal = *curve
        .circle()
        .map_err(|c| c.to_string())?
        .position()
        .direction()
        .coordinates();
    let alignment = (normal[0] * axis[0] + normal[1] * axis[1] + normal[2] * axis[2]).abs();
    Ok(Some(if alignment > 0.5 {
        "seam-parallel"
    } else {
        "seam-meridian"
    }))
}
