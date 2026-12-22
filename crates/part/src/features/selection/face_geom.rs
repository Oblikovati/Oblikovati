// SPDX-License-Identifier: GPL-2.0-only
//! Find a face by its centroid and its outward normal, in centimeters (`GeomFaceSel`, #4218).
use super::parse_opt_unit_vec;
use crate::{
    eval::EvaluatedPart,
    features::wire_helpers::{vec3_from, wire_err},
    kernel::NamedSolid,
    tolerances::{
        DRAFT_CENTER_MATCH_TOL_CM as CENTER_TOL_CM, DRAFT_NORMAL_ALIGN_DOT_MIN as NORMAL_DOT_MIN,
        DRAFT_RAY_OFFSET_CM as RAY_OFFSET_CM, PICK_HIT_TOL_CM as HIT_TOL_CM,
    },
    vec3::dot,
};
use oblikovati_api::wire::featureargs;
use oblikovati_foundation::DomainError;
use std::collections::BTreeSet;

type BodyFaceKey = (Vec<u8>, Vec<u8>);

#[derive(Clone, Copy)]
struct FaceQuery<'a> {
    pt: Option<[f64; 3]>,
    norm: Option<[f64; 3]>,
    label: &'a str,
}

/// Find the only face that agrees with `sel`; `label` names the argument in an error.
pub(crate) fn face_at(
    ev: &EvaluatedPart,
    sel: &featureargs::GeomFaceSel,
    label: &str,
) -> Result<Vec<u8>, DomainError> {
    let mut matches = collect_geom_matches(ev, parse_face_query(sel, label)?)?;
    if matches.len() != 1 {
        let (at, along) = (&sel.centroid, &sel.normal);
        let subject = format!("{label} centroid {at:?} cm, normal {along:?}");
        let expected = format!("1 matching face, found {}", matches.len());
        return Err(wire_err(subject, expected));
    }
    Ok(matches.remove(0).1)
}

fn parse_face_query<'a>(
    sel: &featureargs::GeomFaceSel,
    label: &'a str,
) -> Result<FaceQuery<'a>, DomainError> {
    let pt = sel
        .centroid
        .as_deref()
        .filter(|v| !v.is_empty())
        .map(|v| vec3_from(Some(v), [0.0; 3]).map_err(|_| wire_err(label, "3 finite coords")))
        .transpose()?;
    let norm = parse_opt_unit_vec(sel.normal.as_deref(), label)?;
    if pt.is_none() && norm.is_none() {
        return Err(wire_err(label, "centroid and/or normal"));
    }
    Ok(FaceQuery { pt, norm, label })
}

fn collect_geom_matches(
    ev: &EvaluatedPart,
    q: FaceQuery<'_>,
) -> Result<Vec<BodyFaceKey>, DomainError> {
    let (scope, guid) = (ev.scope(), ev.document_guid());
    let (mut out, mut seen) = (Vec::new(), BTreeSet::new());
    for body in ev.evaluation().ordered_bodies() {
        let bk = body
            .body_reference_key(scope, guid)
            .map(<[u8]>::to_vec)
            .map_err(|e| wire_err(q.label, e))?;
        for face in match_body_faces(ev, body, q)? {
            if seen.insert((bk.clone(), face.clone())) {
                out.push((bk.clone(), face));
            }
        }
    }
    Ok(out)
}

fn match_body_faces(
    ev: &EvaluatedPart,
    body: &NamedSolid,
    q: FaceQuery<'_>,
) -> Result<Vec<Vec<u8>>, DomainError> {
    if let Some(p) = q.pt {
        let hits = ray_probe_faces(ev, body, p, q)?;
        if !hits.is_empty() {
            return Ok(hits);
        }
    }
    let keys = body
        .face_reference_keys(ev.scope(), ev.document_guid())
        .map_err(|e| wire_err(q.label, e))?;
    Ok(keys
        .into_iter()
        .filter(|k| face_matches_criteria(ev, body, k, q))
        .collect())
}

fn ray_probe_faces(
    ev: &EvaluatedPart,
    body: &NamedSolid,
    pt: [f64; 3],
    q: FaceQuery<'_>,
) -> Result<Vec<Vec<u8>>, DomainError> {
    const AXES: &[[f64; 3]] = &[[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];
    let (mut out, mut seen) = (Vec::new(), BTreeSet::new());
    for &dir in q.norm.as_ref().map_or(AXES, std::slice::from_ref) {
        let orig = std::array::from_fn(|i| pt[i] - dir[i] * RAY_OFFSET_CM);
        let hits = body
            .face_hits_on_line(ev.scope(), ev.document_guid(), [orig, dir])
            .map_err(|e| wire_err(q.label, e))?;
        let valid = hits
            .into_iter()
            .filter(|(k, d)| is_ray_hit_ok(ev, body, k, *d, q.norm));
        out.extend(valid.filter_map(|(k, _)| seen.insert(k.clone()).then_some(k)));
    }
    Ok(out)
}

fn face_matches_criteria(
    ev: &EvaluatedPart,
    body: &NamedSolid,
    key: &[u8],
    q: FaceQuery<'_>,
) -> bool {
    let (scope, guid) = (ev.scope(), ev.document_guid());
    let norm_match = q.norm.is_none_or(|n| {
        body.face_plane(scope, guid, key)
            .is_ok_and(|p| dot(p.normal(), n) >= NORMAL_DOT_MIN)
    });
    let pt_match = q.pt.is_none_or(|c| {
        body.face_bounds_center(scope, guid, key).is_ok_and(|b| {
            crate::vec3::norm([b[0] - c[0], b[1] - c[1], b[2] - c[2]]) <= CENTER_TOL_CM
        })
    });
    norm_match && pt_match
}

fn is_ray_hit_ok(
    ev: &EvaluatedPart,
    body: &NamedSolid,
    key: &[u8],
    dist: f64,
    req: Option<[f64; 3]>,
) -> bool {
    (dist - RAY_OFFSET_CM).abs() <= HIT_TOL_CM
        && req.is_none_or(|n| {
            body.face_plane(ev.scope(), ev.document_guid(), key)
                .map_or(true, |p| dot(p.normal(), n) >= NORMAL_DOT_MIN)
        })
}
