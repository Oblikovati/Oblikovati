// SPDX-License-Identifier: GPL-2.0-only
//! Wire handlers for `freeform.*` (5 methods): `setLevel`, `moveVertices`, `creaseEdges`,
//! `getCage`, and `convertToNurbs`.
use crate::{PartTopologyAccess, PartUpdateAccess};
use oblikovati_api::{Error, wire::*};
use oblikovati_model::feature::{
    FeatureId,
    freeform::{FreeformDefinition, FreeformPrimitive},
    part::PartFeatureDefinition,
};
use oblikovati_persistence::file_access::DocumentFiles;
use oblikovati_session::{TransactionObserver, files::FileWorkspace, workspace::WorkspaceObserver};
use std::collections::BTreeMap;

/// All `freeform.*` wire methods.
pub const FREEFORM_METHODS: [&str; 5] = [
    METHOD_FREEFORM_CONVERT_TO_NURBS,
    METHOD_FREEFORM_CREASE_EDGES,
    METHOD_FREEFORM_GET_CAGE,
    METHOD_FREEFORM_MOVE_VERTICES,
    METHOD_FREEFORM_SET_LEVEL,
];

#[derive(Clone, Debug, Default)]
pub(super) struct FreeformCageState {
    pub(super) level: i64,
    pub(super) vertex_offsets: BTreeMap<i64, [f64; 3]>,
    pub(super) edge_creases: BTreeMap<[i64; 2], f64>,
}

pub(super) fn dispatch<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &mut FileWorkspace<O, W, F>,
    part_update: &mut Option<&mut dyn PartUpdateAccess<O, W, F>>,
    part_topology: &mut Option<&mut dyn PartTopologyAccess<O, W, F>>,
    cages: &mut BTreeMap<(u64, u64), FreeformCageState>,
    method: &str,
    request: &[u8],
) -> Result<Vec<u8>, Error> {
    let doc_id = crate::part_owner::active_part(files)?;
    match method {
        METHOD_FREEFORM_SET_LEVEL => {
            let args: SetFreeformLevelArgs = crate::decode(method, request)?;
            let (detail, _) = resolve_freeform(files, doc_id, args.id, method)?;
            if args.level < 0 || args.level > 6 {
                return Err(Error(format!(
                    "{method}: level {} out of range (want 0..=6)",
                    args.level
                )));
            }
            cages.entry((doc_id, args.id)).or_default().level = args.level;
            crate::encode(&FeatureDetailResult { feature: detail })
        }
        METHOD_FREEFORM_MOVE_VERTICES => {
            let args: MoveFreeformVerticesArgs = crate::decode(method, request)?;
            let (detail, cage_count) = resolve_freeform(files, doc_id, args.id, method)?;
            let verts = args.vertices.unwrap_or_default();
            check_cage_indices(cage_count, &verts, method)?;
            let state = cages.entry((doc_id, args.id)).or_default();
            for v in verts {
                let entry = state.vertex_offsets.entry(v).or_insert([0.0; 3]);
                entry[0] += args.translation[0];
                entry[1] += args.translation[1];
                entry[2] += args.translation[2];
            }
            crate::encode(&FeatureDetailResult { feature: detail })
        }
        METHOD_FREEFORM_CREASE_EDGES => {
            let args: CreaseFreeformEdgesArgs = crate::decode(method, request)?;
            let (detail, cage_count) = resolve_freeform(files, doc_id, args.id, method)?;
            if !args.sharpness.is_finite() || args.sharpness < 0.0 || args.sharpness > 1.0 {
                return Err(Error(format!(
                    "{method}: sharpness {} out of range (want 0..1)",
                    args.sharpness
                )));
            }
            let edges = args.edges.unwrap_or_default();
            if edges.is_empty() {
                return Err(Error(format!(
                    "{method}: empty selection; expected at least one cage edge"
                )));
            }
            for edge in &edges {
                check_cage_indices(cage_count, edge, method)?;
            }
            let state = cages.entry((doc_id, args.id)).or_default();
            for edge in edges {
                let canonical = if edge[0] <= edge[1] {
                    edge
                } else {
                    [edge[1], edge[0]]
                };
                state.edge_creases.insert(canonical, args.sharpness);
            }
            crate::encode(&FeatureDetailResult { feature: detail })
        }
        METHOD_FREEFORM_GET_CAGE => {
            let args: FreeformGetCageArgs = crate::decode(method, request)?;
            let def = resolve_freeform_def(files, doc_id, args.id, method)?;
            let result = super::freeform_cage::build_get_cage_result(
                args.id,
                &def,
                cages.get(&(doc_id, args.id)),
            );
            crate::encode(&result)
        }
        METHOD_FREEFORM_CONVERT_TO_NURBS => {
            let args: FreeformConvertToNurbsArgs = crate::decode(method, request)?;
            let result = super::freeform_nurbs::convert_to_nurbs(
                files,
                part_update,
                part_topology,
                cages,
                doc_id,
                args,
            )?;
            crate::encode(&result)
        }
        _ => Err(Error(format!("freeform: unsupported method {method:?}"))),
    }
}

fn resolve_freeform_def<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    doc_id: u64,
    id: u64,
    method: &str,
) -> Result<FreeformDefinition, Error> {
    let snapshot = files
        .workspace()
        .session(doc_id)
        .map_err(|cause| Error(cause.to_string()))?
        .snapshot();
    let feature = snapshot
        .work_geometry
        .get(FeatureId(id))
        .map_err(|_| Error(format!("{method}: no feature with id {id}")))?;
    let PartFeatureDefinition::Freeform(def) = feature.definition() else {
        return Err(Error(format!(
            "{method}: feature {id} is a {}, not a freeform body",
            feature.definition().kind()
        )));
    };
    Ok(def.as_ref().clone())
}

fn resolve_freeform<O: TransactionObserver, W: WorkspaceObserver, F: DocumentFiles>(
    files: &FileWorkspace<O, W, F>,
    doc_id: u64,
    id: u64,
    method: &str,
) -> Result<(FeatureDetail, usize), Error> {
    let snapshot = files
        .workspace()
        .session(doc_id)
        .map_err(|cause| Error(cause.to_string()))?
        .snapshot();
    let features = &snapshot.work_geometry;
    let index = features
        .features()
        .iter()
        .position(|f| f.id() == FeatureId(id))
        .ok_or_else(|| Error(format!("{method}: no feature with id {id}")))?;
    let feature = features
        .get(FeatureId(id))
        .map_err(|cause| Error(cause.to_string()))?;
    let PartFeatureDefinition::Freeform(def) = feature.definition() else {
        return Err(Error(format!(
            "{method}: feature {id} is a {}, not a freeform body",
            feature.definition().kind()
        )));
    };
    let cage_vertices = estimate_cage_vertex_count(def);
    let detail = FeatureDetail {
        feature_info: FeatureInfo {
            id,
            name: feature.name().into(),
            kind: feature.definition().kind().into(),
            suppressed: feature.suppressed(),
            health: "healthy".into(),
        },
        index: index as i64,
        scalars: None,
        slots: None,
        args: Default::default(),
        inputs: None,
        outputs: None,
    };
    Ok((detail, cage_vertices))
}

fn estimate_cage_vertex_count(def: &FreeformDefinition) -> usize {
    let mut total = 0usize;
    for primitive in def.primitives() {
        total += match primitive {
            FreeformPrimitive::Box(spec) => {
                let l = spec.length_faces.max(1) as usize;
                let w = spec.width_faces.max(1) as usize;
                let h = spec.height_faces.max(1) as usize;
                2 * (l * w + w * h + h * l) + 2
            }
            FreeformPrimitive::Plane(spec) => {
                (spec.length_faces.max(1) as usize + 1) * (spec.width_faces.max(1) as usize + 1)
            }
            FreeformPrimitive::Sphere(spec) => {
                let lat = spec.latitude.max(2) as usize;
                let lon = spec.longitude.max(3) as usize;
                (lat - 1) * lon + 2
            }
            FreeformPrimitive::Cylinder(spec) => {
                let d = spec.diameter_faces.max(3) as usize;
                let h = spec.height_faces.max(1) as usize;
                d * (h + 1)
            }
            FreeformPrimitive::Torus(spec) => {
                let r1 = spec.radius_faces.max(3) as usize;
                let r2 = spec.ring_faces.max(3) as usize;
                r1 * r2
            }
            FreeformPrimitive::Quadball(spec) => {
                let n = spec.faces.max(1) as usize;
                6 * n * n + 2
            }
        };
    }
    total.max(8)
}

fn check_cage_indices(cage_count: usize, indices: &[i64], method: &str) -> Result<(), Error> {
    if indices.is_empty() {
        return Err(Error(format!(
            "{method}: empty selection; expected at least one cage vertex index"
        )));
    }
    let limit = cage_count as i64;
    for &i in indices {
        if i < 0 || i >= limit {
            return Err(Error(format!(
                "{method}: cage vertex {i} out of range (cage has {cage_count} vertices)"
            )));
        }
    }
    Ok(())
}
