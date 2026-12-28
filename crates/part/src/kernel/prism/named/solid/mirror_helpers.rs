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
use martensite_tkbrep::{
    brep::BRepTool,
    topexp::Explorer,
    topods::{self, Shape},
};
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tkmath::gp::{Axis2, Direction3, Point3, Transform3};
use martensite_tktopalgo::{
    brep_builder_api::{BRepBuilderAPIMakeShape, BRepBuilderAPIMakeVertex},
    brep_extrema::BRepExtremaDistShapeShape,
};

const TOPO_MATCH_TOL: f64 = 1e-3;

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
    let planes = ((plane.origin, pn), (orig, pull));
    let faces = collect_mirrored_draft_faces(body, (history, document), draft, planes, refl.1)?;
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

type MirrorDraftPlanes = (([f64; 3], [f64; 3]), ([f64; 3], [f64; 3]));

fn collect_mirrored_draft_faces(
    body: &NamedSolid,
    ctx: (&DocumentEditHistory, DocumentGuid),
    draft: &ResolvedDraft,
    planes: MirrorDraftPlanes,
    reflected_pull: [f64; 3],
) -> Result<Vec<Vec<u8>>, String> {
    let mut all = body.face_reference_keys(ctx.0, ctx.1)?;
    all.sort();
    let mut out = Vec::new();
    for key in &draft.faces {
        if let Some(m) =
            mirrored_draft_face(body, ctx, (draft, &all), key, (planes, reflected_pull))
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
    (((origin, pn), neutral), reflected_pull): (MirrorDraftPlanes, [f64; 3]),
) -> Option<Vec<u8>> {
    let anchors = reflected_neutral_anchors(body, ctx, key, (origin, pn), neutral)?;
    let matches: Vec<&Vec<u8>> = all
        .iter()
        .filter(|k| !is_excluded_draft_face(body, ctx, draft, k, reflected_pull))
        .filter(|k| face_contains_all_points(body, ctx, k, &anchors))
        .collect();
    matches.into_iter().next().cloned()
}

fn reflected_neutral_anchors(
    body: &NamedSolid,
    ctx: (&DocumentEditHistory, DocumentGuid),
    key: &[u8],
    mirror: ([f64; 3], [f64; 3]),
    neutral: ([f64; 3], [f64; 3]),
) -> Option<Vec<[f64; 3]>> {
    let face = body.native_face(ctx.0, ctx.1, key).ok()?;
    let fixed: Vec<[f64; 3]> = face_vertices(face)
        .into_iter()
        .filter(|&v| plane_signed_dist(v, neutral.0, neutral.1).abs() <= TOPO_MATCH_TOL)
        .map(|v| reflect_point(v, mirror.0, mirror.1))
        .collect();
    if !fixed.is_empty() {
        return Some(fixed);
    }
    fallback_neutral_anchor(body, ctx, key, mirror, neutral)
}

fn fallback_neutral_anchor(
    body: &NamedSolid,
    ctx: (&DocumentEditHistory, DocumentGuid),
    key: &[u8],
    (origin, pn): ([f64; 3], [f64; 3]),
    (n_orig, n_pull): ([f64; 3], [f64; 3]),
) -> Option<Vec<[f64; 3]>> {
    let c = body.face_bounds_center(ctx.0, ctx.1, key).ok()?;
    let d = plane_signed_dist(c, n_orig, n_pull);
    let anchor = undrafted_planar_anchor(body, ctx, key, c, d, n_pull).unwrap_or([
        c[0] - d * n_pull[0],
        c[1] - d * n_pull[1],
        c[2] - d * n_pull[2],
    ]);
    let target = reflect_point(anchor, origin, pn);
    (dist3(anchor, target) > 1e-4).then(|| vec![target])
}

/// Recover the point on the un-drafted face at the same height `d` above the neutral plane by
/// intersecting the drafted face plane with the neutral plane and lifting back by `d * n_pull`.
fn undrafted_planar_anchor(
    body: &NamedSolid,
    ctx: (&DocumentEditHistory, DocumentGuid),
    key: &[u8],
    c: [f64; 3],
    d: f64,
    n_pull: [f64; 3],
) -> Option<[f64; 3]> {
    let nf = body.face_plane(ctx.0, ctx.1, key).ok()?.normal();
    let dot = nf[0] * n_pull[0] + nf[1] * n_pull[1] + nf[2] * n_pull[2];
    let u = [
        nf[0] - dot * n_pull[0],
        nf[1] - dot * n_pull[1],
        nf[2] - dot * n_pull[2],
    ];
    let u2 = u[0] * u[0] + u[1] * u[1] + u[2] * u[2];
    if u2 <= crate::tolerances::SINGULARITY_TOL {
        return None;
    }
    let scale = d * dot / u2;
    Some([c[0] + scale * u[0], c[1] + scale * u[1], c[2] + scale * u[2]])
}

fn face_vertices(face: &Shape) -> Vec<[f64; 3]> {
    let Ok(mut exp) = Explorer::new(face, ShapeEnum::Vertex, ShapeEnum::Shape) else {
        return Vec::new();
    };
    let mut pts = Vec::new();
    while exp.more() {
        if let Ok(v) = topods::vertex(exp.current())
            && let Ok(p) = BRepTool::pnt(&v)
        {
            pts.push([p.x(), p.y(), p.z()]);
        }
        if exp.next().is_err() {
            break;
        }
    }
    pts
}

fn face_contains_all_points(
    body: &NamedSolid,
    (h, d): (&DocumentEditHistory, DocumentGuid),
    key: &[u8],
    pts: &[[f64; 3]],
) -> bool {
    let Ok(face) = body.native_face(h, d, key) else {
        return false;
    };
    !pts.is_empty() && pts.iter().all(|&p| point_on_face(face, p, TOPO_MATCH_TOL))
}

fn point_on_face(face: &Shape, p: [f64; 3], tol: f64) -> bool {
    let Ok(mut maker) = BRepBuilderAPIMakeVertex::new(Point3::new(p[0], p[1], p[2])) else {
        return false;
    };
    let Ok(vertex) = maker.shape() else {
        return false;
    };
    BRepExtremaDistShapeShape::with_shapes(vertex, face, Default::default())
        .and_then(|ext| ext.value())
        .is_ok_and(|dist| dist <= tol)
}

fn plane_signed_dist(p: [f64; 3], origin: [f64; 3], normal: [f64; 3]) -> f64 {
    (p[0] - origin[0]) * normal[0] + (p[1] - origin[1]) * normal[1] + (p[2] - origin[2]) * normal[2]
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
    let mut candidates: Vec<Vec<u8>> = body
        .face_reference_keys(ctx.0, ctx.1)?
        .into_iter()
        .filter(|k| hole_face_accepts(body, ctx, k, (target, normal), res))
        .collect();
    candidates.sort();
    Ok(candidates.into_iter().next())
}

fn hole_face_accepts(
    body: &NamedSolid,
    (h, d): (&DocumentEditHistory, DocumentGuid),
    face: &[u8],
    (target, expected_normal): ([f64; 3], [f64; 3]),
    res: PrismResolution,
) -> bool {
    let (Ok(fp), Ok(native)) = (body.face_plane(h, d, face), body.native_face(h, d, face)) else {
        return false;
    };
    let n = fp.normal();
    let dot = n[0] * expected_normal[0] + n[1] * expected_normal[1] + n[2] * expected_normal[2];
    dot > 0.99
        && plane_signed_dist(target, fp.recipe().origin, n).abs() <= TOPO_MATCH_TOL
        && point_on_face(native, target, TOPO_MATCH_TOL)
        && body.hole_axis(h, d, face, Some(target), res).is_ok()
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
