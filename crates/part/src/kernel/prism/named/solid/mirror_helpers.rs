// SPDX-License-Identifier: GPL-2.0-only
//! Geometry and lineage helpers for Part Pattern Mirror B-rep evaluation (#3918).
use super::super::{
    dressup_pattern::{BlendSource, find_moved_blend_edges},
    *,
};
use crate::feature::{
    FeatureId,
    draft::{DraftMode, DraftPartingTool, ResolvedDraft},
    hole::ResolvedHole,
    mirror::ResolvedMirrorPlane,
    rigid_point::reflected_point,
};
use martensite_tkmath::gp::{Axis2, Direction3, Point3, Transform3};

pub(super) fn mirror_failure(
    feature: FeatureId,
    cause: String,
) -> PartFeatureFailure<EvaluationFailure> {
    PartFeatureFailure::Kernel(
        Phase::Prism
            .refused(Kind::InvalidResult, Entity::Body, cause)
            .for_feature(feature),
    )
}

pub(super) fn mirror_transform(plane: ResolvedMirrorPlane) -> Result<Transform3, String> {
    let [nx, ny, nz] = plane.normal;
    let len = (nx * nx + ny * ny + nz * nz).sqrt();
    if !len.is_finite() || len <= crate::tolerances::SINGULARITY_TOL {
        return Err(format!(
            "mirror plane normal {:?}: expected nonzero normal",
            plane.normal
        ));
    }
    let dir = Direction3::new(nx / len, ny / len, nz / len).map_err(|e| e.to_string())?;
    let axis = Axis2::new(
        Point3::new(plane.origin[0], plane.origin[1], plane.origin[2]),
        dir,
    )
    .map_err(|e| e.to_string())?;
    Ok(Transform3::mirror_plane(axis))
}

/// Locate live unblended edges opposite a source Chamfer/Fillet feature's generated faces.
pub(super) fn find_reflected_blend_edges(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    source: FeatureId,
    plane: ResolvedMirrorPlane,
    blend_size: f64,
) -> Result<Vec<Vec<u8>>, String> {
    if crate::vec3::norm(plane.normal) <= crate::tolerances::SINGULARITY_TOL {
        return Ok(Vec::new());
    }
    let source = BlendSource {
        feature: source,
        size: blend_size,
        edges: 0,
    };
    let place = |point| reflected_point(point, plane.origin, plane.normal);
    find_moved_blend_edges(body, history, document, source, &place)
}

/// Build a reflected `ResolvedDraft` targeting the mirrored faces of a source Draft feature.
pub(super) fn build_reflected_draft(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    source: FeatureId,
    draft: &ResolvedDraft,
    plane: ResolvedMirrorPlane,
) -> Result<Option<ResolvedDraft>, String> {
    let Some(pn) = normalized_plane_normal(plane.normal) else {
        return Ok(None);
    };
    let (orig, pull) = draft_neutral_frame(body, (history, document), draft)?;
    let refl = (
        reflect_point(orig, plane.origin, pn),
        reflect_vector(pull, pn),
    );
    let faces =
        collect_mirrored_draft_faces(body, (history, document), draft, (plane.origin, pn), refl.1)?;
    Ok((!faces.is_empty()).then(|| assembled_reflected_draft(source, draft, refl, faces)))
}

fn normalized_plane_normal(normal: [f64; 3]) -> Option<[f64; 3]> {
    let nlen = (normal[0].powi(2) + normal[1].powi(2) + normal[2].powi(2)).sqrt();
    (nlen > crate::tolerances::SINGULARITY_TOL).then(|| normal.map(|c| c / nlen))
}

fn reflect_point(p: [f64; 3], origin: [f64; 3], pn: [f64; 3]) -> [f64; 3] {
    let d = (p[0] - origin[0]) * pn[0] + (p[1] - origin[1]) * pn[1] + (p[2] - origin[2]) * pn[2];
    [
        p[0] - 2.0 * d * pn[0],
        p[1] - 2.0 * d * pn[1],
        p[2] - 2.0 * d * pn[2],
    ]
}

fn reflect_vector(v: [f64; 3], pn: [f64; 3]) -> [f64; 3] {
    let d = v[0] * pn[0] + v[1] * pn[1] + v[2] * pn[2];
    [
        v[0] - 2.0 * d * pn[0],
        v[1] - 2.0 * d * pn[1],
        v[2] - 2.0 * d * pn[2],
    ]
}

fn draft_neutral_frame(
    body: &NamedSolid,
    (h, d): (&DocumentEditHistory, DocumentGuid),
    draft: &ResolvedDraft,
) -> Result<([f64; 3], [f64; 3]), String> {
    let parting = draft_parting_frame(body, h, d, draft)?;
    let (origin, mut pull) = if !draft.pull_direction.is_empty() {
        let f = body.face_plane(h, d, &draft.pull_direction)?;
        (parting.map_or(f.recipe().origin, |(o, _)| o), f.normal())
    } else {
        parting.ok_or("mirror draft: missing pull direction or neutral plane")?
    };
    if draft.direction_flipped {
        pull = pull.map(|c| -c);
    }
    Ok((origin, pull))
}

type PartingPlaneFrame = ([f64; 3], [f64; 3]);

fn draft_parting_frame(
    body: &NamedSolid,
    history: &DocumentEditHistory,
    document: DocumentGuid,
    draft: &ResolvedDraft,
) -> Result<Option<PartingPlaneFrame>, String> {
    match &draft.parting_tool {
        None => Ok(None),
        Some(DraftPartingTool::OriginPlane(op)) => Ok(Some(op.frame())),
        Some(DraftPartingTool::Face(face_key)) => {
            let frame = body.face_plane(history, document, face_key)?;
            Ok(Some((frame.recipe().origin, frame.normal())))
        }
        Some(DraftPartingTool::WorkPlane(_)) => Ok(draft.parting_work_plane),
    }
}

fn collect_mirrored_draft_faces(
    body: &NamedSolid,
    ctx: (&DocumentEditHistory, DocumentGuid),
    draft: &ResolvedDraft,
    (origin, pn): ([f64; 3], [f64; 3]),
    pull: [f64; 3],
) -> Result<Vec<Vec<u8>>, String> {
    let all = body.face_reference_keys(ctx.0, ctx.1)?;
    let mut out = Vec::new();
    for key in &draft.faces {
        if let Some(m) = mirrored_draft_face(body, ctx, (draft, &all), key, ((origin, pn), pull))
            && !out.contains(&m)
        {
            out.push(m);
        }
    }
    Ok(out)
}

fn mirrored_draft_face(
    body: &NamedSolid,
    ctx: (&DocumentEditHistory, DocumentGuid),
    (draft, all): (&ResolvedDraft, &[Vec<u8>]),
    key: &[u8],
    ((origin, pn), pull): (([f64; 3], [f64; 3]), [f64; 3]),
) -> Option<Vec<u8>> {
    let c = body.face_bounds_center(ctx.0, ctx.1, key).ok()?;
    let target = reflect_point(c, origin, pn);
    (dist3(c, target) > 1e-4)
        .then(|| nearest_mirrored_draft_face(body, ctx, (draft, all), (target, pull)))?
}

fn nearest_mirrored_draft_face(
    body: &NamedSolid,
    ctx: (&DocumentEditHistory, DocumentGuid),
    (draft, all): (&ResolvedDraft, &[Vec<u8>]),
    (target, pull): ([f64; 3], [f64; 3]),
) -> Option<Vec<u8>> {
    all.iter()
        .filter(|k| !is_excluded_draft_face(body, ctx, draft, k, pull))
        .filter_map(|k| {
            Some((
                dist3(body.face_bounds_center(ctx.0, ctx.1, k).ok()?, target),
                k,
            ))
        })
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, k)| k.clone())
}

fn is_excluded_draft_face(
    body: &NamedSolid,
    (history, document): (&DocumentEditHistory, DocumentGuid),
    draft: &ResolvedDraft,
    fkey: &Vec<u8>,
    reflected_pull: [f64; 3],
) -> bool {
    if draft.faces.contains(fkey)
        || (!draft.pull_direction.is_empty() && fkey == &draft.pull_direction)
    {
        return true;
    }
    body.face_plane(history, document, fkey).is_ok_and(|fp| {
        let n = fp.normal();
        (n[0] * reflected_pull[0] + n[1] * reflected_pull[1] + n[2] * reflected_pull[2]).abs()
            > 0.99
    })
}

fn assembled_reflected_draft(
    source: FeatureId,
    draft: &ResolvedDraft,
    reflected_plane: ([f64; 3], [f64; 3]),
    faces: Vec<Vec<u8>>,
) -> ResolvedDraft {
    ResolvedDraft {
        mode: DraftMode::FixedPlane,
        pull_direction: Vec::new(),
        parting_tool: Some(DraftPartingTool::WorkPlane(source)),
        parting_work_plane: Some(reflected_plane),
        faces,
        angle_deg: draft.angle_deg,
        angle_mode: draft.angle_mode,
        direction_flipped: false,
        tangent_propagation: draft.tangent_propagation,
        has_shell_feature: false,
    }
}

/// Build a reflected `(face_key, ResolvedHole)` for mirroring a Hole feature across `plane`.
pub(super) fn build_reflected_hole(
    body: &NamedSolid,
    ctx: (&DocumentEditHistory, DocumentGuid),
    face: &[u8],
    hole: &ResolvedHole,
    plane: ResolvedMirrorPlane,
) -> Result<Option<(Vec<u8>, ResolvedHole)>, String> {
    let Some(pn) = normalized_plane_normal(plane.normal) else {
        return Ok(None);
    };
    let res = hole_resolution(body)?;
    let center = resolve_hole_source_center(body, ctx, face, hole)?;
    let target = reflect_point(center, plane.origin, pn);
    if dist3(center, target) <= 1e-4 {
        return Ok(None);
    }
    let normal = reflect_vector(body.face_plane(ctx.0, ctx.1, face)?.normal(), pn);
    let found = find_mirrored_hole_face(body, ctx, face, (target, normal), res)?;
    Ok(found.map(|f| (f, assembled_reflected_hole(hole, target, plane.origin, pn))))
}

fn hole_resolution(body: &NamedSolid) -> Result<PrismResolution, String> {
    super::hole_evaluation::solid_resolution(body)
        .ok_or_else(|| "mirror hole: expected the source body's certified resolution".into())
}

fn resolve_hole_source_center(
    body: &NamedSolid,
    (h, d): (&DocumentEditHistory, DocumentGuid),
    face: &[u8],
    hole: &ResolvedHole,
) -> Result<[f64; 3], String> {
    match hole.position {
        Some(point) => Ok(point),
        None => body.face_bounds_center(h, d, face),
    }
}

fn find_mirrored_hole_face(
    body: &NamedSolid,
    ctx: (&DocumentEditHistory, DocumentGuid),
    source_face: &[u8],
    (target, normal): ([f64; 3], [f64; 3]),
    res: PrismResolution,
) -> Result<Option<Vec<u8>>, String> {
    if hole_face_accepts(body, ctx, source_face, (target, normal), res) {
        return Ok(Some(source_face.to_vec()));
    }
    let all = body.face_reference_keys(ctx.0, ctx.1)?;
    Ok(all
        .into_iter()
        .find(|k| hole_face_accepts(body, ctx, k, (target, normal), res)))
}

fn hole_face_accepts(
    body: &NamedSolid,
    (h, d): (&DocumentEditHistory, DocumentGuid),
    face: &[u8],
    (target, expected_normal): ([f64; 3], [f64; 3]),
    res: PrismResolution,
) -> bool {
    let Ok(fp) = body.face_plane(h, d, face) else {
        return false;
    };
    let n = fp.normal();
    let dot = n[0] * expected_normal[0] + n[1] * expected_normal[1] + n[2] * expected_normal[2];
    dot > 0.99 && body.hole_axis(h, d, face, Some(target), res).is_ok()
}

fn assembled_reflected_hole(
    hole: &ResolvedHole,
    target: [f64; 3],
    origin: [f64; 3],
    pn: [f64; 3],
) -> ResolvedHole {
    let wp = hole
        .termination_work_plane
        .map(|(wo, wn)| (reflect_point(wo, origin, pn), reflect_vector(wn, pn)));
    ResolvedHole {
        position: Some(target),
        termination_work_plane: wp,
        ..hole.clone()
    }
}

use crate::vec3::dist as dist3;
