// SPDX-License-Identifier: GPL-2.0-only
//! Live mirrored face-mesh overlays for active Part `symmetry.set` state (#4423).

use crate::workspace_face_mesh::WorkspaceFaceMesh;
use oblikovati_api::wire::SymmetryState;
use oblikovati_foundation::DatumFeatureId;
use oblikovati_part::{EvaluatedPart, PartDocument};
use std::ops::Range;

/// Append live mirrored overlay meshes for bodies targeted by active `symmetry.set` state.
pub(crate) fn append_symmetry_mirrors(
    part: &PartDocument,
    evaluated: &EvaluatedPart,
    body_ranges: &[(Option<String>, Range<usize>)],
    out: &mut Vec<WorkspaceFaceMesh>,
) {
    let sym = part.symmetry_state();
    let Some((origin, normal)) = sym
        .enabled
        .then(|| resolve_plane(part, evaluated, &sym.work_plane_ref))
        .flatten()
    else {
        return;
    };
    let mirrors = collect_mirrors(part, &sym, body_ranges, out, (origin, normal));
    out.extend(mirrors);
}

fn collect_mirrors(
    part: &PartDocument,
    sym: &SymmetryState,
    body_ranges: &[(Option<String>, Range<usize>)],
    faces: &[WorkspaceFaceMesh],
    (origin, normal): ([f64; 3], [f64; 3]),
) -> Vec<WorkspaceFaceMesh> {
    body_ranges
        .iter()
        .filter(|(hex, _)| matches_target(part, sym, hex.as_deref()))
        .flat_map(|(_, range)| &faces[range.clone()])
        .filter(|face| !face.is_overlay)
        .map(|face| mirror_face(face, origin, normal))
        .collect()
}

fn resolve_plane(
    part: &PartDocument,
    evaluated: &EvaluatedPart,
    plane_ref: &str,
) -> Option<([f64; 3], [f64; 3])> {
    let trimmed = plane_ref.trim();
    if let Some(origin) = resolve_origin_plane(trimmed) {
        return Some(origin);
    }
    if let Ok(index) = trimmed.parse::<i64>() {
        let canonical = part.work_plane_reference(index).ok()?;
        return resolve_plane(part, evaluated, &canonical);
    }
    let id = resolve_work_plane_id(part, trimmed)?;
    let plane = evaluated.datum_plane(id).ok()?;
    Some((plane.recipe().origin, plane.normal()))
}

fn resolve_origin_plane(trimmed: &str) -> Option<([f64; 3], [f64; 3])> {
    match trimmed.to_ascii_lowercase().as_str() {
        "origin/plane/xy" | "xy" | "xy plane" => Some(([0.0, 0.0, 0.0], [0.0, 0.0, 1.0])),
        "origin/plane/xz" | "xz" | "xz plane" => Some(([0.0, 0.0, 0.0], [0.0, 1.0, 0.0])),
        "origin/plane/yz" | "yz" | "yz plane" => Some(([0.0, 0.0, 0.0], [1.0, 0.0, 0.0])),
        _ => None,
    }
}

fn resolve_work_plane_id(part: &PartDocument, trimmed: &str) -> Option<DatumFeatureId> {
    let lower = trimmed.to_ascii_lowercase();
    let prefixes = ["workplane/", "workplane:", "plane/", "plane:"];
    if let Some(id) = prefixes
        .iter()
        .find_map(|prefix| lower.strip_prefix(prefix))
        .and_then(|raw| raw.parse::<u64>().ok())
    {
        return Some(DatumFeatureId(id));
    }
    part.features()
        .features()
        .iter()
        .find(|f| f.definition().kind() == "work-plane" && f.name().eq_ignore_ascii_case(trimmed))
        .map(|f| f.id())
}

fn matches_target(part: &PartDocument, sym: &SymmetryState, body_hex: Option<&str>) -> bool {
    if let Some(keys) = sym.target_body_keys.as_deref().filter(|k| !k.is_empty()) {
        return body_hex.is_some_and(|hex| keys.iter().any(|k| k.eq_ignore_ascii_case(hex)));
    }
    if !sym.collection_id.is_empty() {
        return body_hex.is_some_and(|hex| body_in_collection(part, &sym.collection_id, hex));
    }
    true
}

fn body_in_collection(part: &PartDocument, collection_id: &str, body_hex: &str) -> bool {
    part.collections()
        .iter()
        .find(|c| c.id == collection_id)
        .and_then(|c| c.body_keys.as_deref())
        .is_some_and(|keys| keys.iter().any(|k| k.eq_ignore_ascii_case(body_hex)))
}

fn mirror_face(face: &WorkspaceFaceMesh, origin: [f64; 3], normal: [f64; 3]) -> WorkspaceFaceMesh {
    let triangles = face
        .triangles
        .iter()
        .map(|tri| reflect_tri(*tri, origin, normal))
        .collect();
    let normals = face
        .normals
        .iter()
        .map(|tri| reflect_normals(*tri, normal))
        .collect();
    WorkspaceFaceMesh {
        feature_id: face.feature_id,
        color: face.color,
        is_overlay: true,
        face_key: Vec::new(),
        triangles,
        normals,
    }
}

fn reflect_tri([a, b, c]: [[f64; 3]; 3], origin: [f64; 3], normal: [f64; 3]) -> [[f64; 3]; 3] {
    [
        reflect_point(a, origin, normal),
        reflect_point(c, origin, normal),
        reflect_point(b, origin, normal),
    ]
}

fn reflect_normals([a, b, c]: [[f64; 3]; 3], normal: [f64; 3]) -> [[f64; 3]; 3] {
    [
        reflect_vector(a, normal),
        reflect_vector(c, normal),
        reflect_vector(b, normal),
    ]
}

fn reflect_point(p: [f64; 3], origin: [f64; 3], normal: [f64; 3]) -> [f64; 3] {
    let dx = p[0] - origin[0];
    let dy = p[1] - origin[1];
    let dz = p[2] - origin[2];
    let d = 2.0 * (dx * normal[0] + dy * normal[1] + dz * normal[2]);
    [
        p[0] - d * normal[0],
        p[1] - d * normal[1],
        p[2] - d * normal[2],
    ]
}

fn reflect_vector(v: [f64; 3], normal: [f64; 3]) -> [f64; 3] {
    let d = 2.0 * (v[0] * normal[0] + v[1] * normal[1] + v[2] * normal[2]);
    [
        v[0] - d * normal[0],
        v[1] - d * normal[1],
        v[2] - d * normal[2],
    ]
}
