// SPDX-License-Identifier: GPL-2.0-only
//! Procedural parent-derived ID emission and segment extraction for thin profiles (#4361).
use super::thin_profile_geom::{Seg2D, TaggedSeg, ThinCurveRole, dist2d};
use crate::{
    feature::sketch_prism::{SketchDirectedCurve, SketchPrismSelection},
    kernel::{
        EvaluationEntity as Entity, EvaluationFailure, EvaluationFailureKind as Kind,
        EvaluationPhase as Phase,
    },
    sketch::SketchEntityId,
};
use martensite_tkbo::profile_extrusion::{
    ArcSense, ProfileCurve, ProfileCurveId, ProfileVertex, ProfileVertexId, SketchProfile,
};
use std::collections::{BTreeMap, BTreeSet};

const FNV_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
const FNV_PRIME: u64 = 0x0100_0000_01b3;

pub(super) fn emit_profile(
    source: &SketchProfile,
    outer: &[TaggedSeg],
    holes: &[Vec<TaggedSeg>],
) -> Result<(SketchProfile, SketchPrismSelection), EvaluationFailure> {
    let mut emitter = ProfileEmitter::new();
    let outer = emitter.emit_loop(outer)?;
    let holes = holes
        .iter()
        .map(|h| emitter.emit_loop(h))
        .collect::<Result<Vec<_>, _>>()?;
    let profile = SketchProfile {
        plane: source.plane,
        vertices: emitter.vertices,
        curves: emitter.curves,
    };
    Ok((profile, SketchPrismSelection { outer, holes }))
}

pub(super) fn derived_curve_id(
    parent: ProfileCurveId,
    role: ThinCurveRole,
    sub_index: u32,
) -> ProfileCurveId {
    ProfileCurveId(fnv1a_derived(
        b"thin-curve-v1",
        parent.0,
        role as u8,
        sub_index,
    ))
}

pub(super) fn derived_vertex_id(
    parent: ProfileCurveId,
    role: ThinCurveRole,
    sub_index: u32,
) -> ProfileVertexId {
    ProfileVertexId(fnv1a_derived(
        b"thin-vertex-v1",
        parent.0,
        role as u8,
        sub_index,
    ))
}

pub(super) fn collision_err(kind: &str, id: u64) -> EvaluationFailure {
    Phase::History.refused(
        Kind::InvalidResult,
        Entity::Body,
        format!("thin feature derived {kind} id {id}: collision detected"),
    )
}

pub(super) fn extract_segments(
    directed: &[SketchDirectedCurve],
    curves: &BTreeMap<ProfileCurveId, &ProfileCurve>,
    vertices: &BTreeMap<ProfileVertexId, [f64; 2]>,
) -> Result<Vec<TaggedSeg>, EvaluationFailure> {
    if directed.is_empty() {
        return Err(input_err(
            "thin feature profile: expected at least one curve".into(),
        ));
    }
    directed
        .iter()
        .map(|item| extract_one_segment(*item, curves, vertices))
        .collect()
}

pub(super) fn index_curves(profile: &SketchProfile) -> BTreeMap<ProfileCurveId, &ProfileCurve> {
    profile.curves.iter().map(|c| (curve_id(c), c)).collect()
}

pub(super) fn index_vertices(profile: &SketchProfile) -> BTreeMap<ProfileVertexId, [f64; 2]> {
    profile.vertices.iter().map(|v| (v.id, v.point)).collect()
}

struct ProfileEmitter {
    seen_vertices: BTreeSet<ProfileVertexId>,
    seen_curves: BTreeSet<ProfileCurveId>,
    vertices: Vec<ProfileVertex>,
    curves: Vec<ProfileCurve>,
}

impl ProfileEmitter {
    fn new() -> Self {
        Self {
            seen_vertices: BTreeSet::new(),
            seen_curves: BTreeSet::new(),
            vertices: Vec::new(),
            curves: Vec::new(),
        }
    }

    fn push_loop_vertices(
        &mut self,
        segs: &[TaggedSeg],
    ) -> Result<Vec<ProfileVertexId>, EvaluationFailure> {
        let mut vids = Vec::with_capacity(segs.len());
        for item in segs {
            let id = derived_vertex_id(item.parent, item.role, item.sub_index);
            if !self.seen_vertices.insert(id) {
                return Err(collision_err("vertex", id.0));
            }
            self.vertices.push(ProfileVertex {
                id,
                point: item.seg.start(),
            });
            vids.push(id);
        }
        Ok(vids)
    }

    fn emit_loop(
        &mut self,
        segs: &[TaggedSeg],
    ) -> Result<Vec<SketchDirectedCurve>, EvaluationFailure> {
        let vids = self.push_loop_vertices(segs)?;
        let n = segs.len();
        segs.iter()
            .enumerate()
            .map(|(i, item)| self.emit_segment(item, vids[i], vids[(i + 1) % n]))
            .collect()
    }

    fn emit_segment(
        &mut self,
        item: &TaggedSeg,
        start: ProfileVertexId,
        end: ProfileVertexId,
    ) -> Result<SketchDirectedCurve, EvaluationFailure> {
        let cid = derived_curve_id(item.parent, item.role, item.sub_index);
        if !self.seen_curves.insert(cid) {
            return Err(collision_err("curve", cid.0));
        }
        self.curves.push(seg_to_curve(&item.seg, cid, start, end));
        Ok(SketchDirectedCurve {
            curve: SketchEntityId(cid.0),
            reversed: false,
        })
    }
}

fn fnv1a_derived(domain: &[u8], parent: u64, role: u8, sub_index: u32) -> u64 {
    let mut hash = FNV_OFFSET_BASIS;
    for &byte in domain {
        hash = (hash ^ u64::from(byte)).wrapping_mul(FNV_PRIME);
    }
    for byte in parent.to_le_bytes() {
        hash = (hash ^ u64::from(byte)).wrapping_mul(FNV_PRIME);
    }
    hash = (hash ^ u64::from(role)).wrapping_mul(FNV_PRIME);
    for byte in sub_index.to_le_bytes() {
        hash = (hash ^ u64::from(byte)).wrapping_mul(FNV_PRIME);
    }
    if hash == 0 { 1 } else { hash }
}

fn seg_to_curve(
    seg: &Seg2D,
    id: ProfileCurveId,
    start: ProfileVertexId,
    end: ProfileVertexId,
) -> ProfileCurve {
    match seg {
        Seg2D::Line { .. } => ProfileCurve::Line { id, start, end },
        Seg2D::Arc { center, ccw, .. } => ProfileCurve::Arc {
            id,
            start,
            end,
            center: *center,
            sense: arc_sense(*ccw),
        },
        Seg2D::Spline { .. } => spline_seg_to_curve(seg, id, start, end),
    }
}

fn spline_seg_to_curve(
    seg: &Seg2D,
    id: ProfileCurveId,
    start: ProfileVertexId,
    end: ProfileVertexId,
) -> ProfileCurve {
    match seg {
        Seg2D::Spline {
            degree,
            poles,
            weights,
            knots,
            ..
        } => clone_spline_curve(id, [start, end], *degree, poles, weights.as_deref(), knots),
        _ => unreachable!("spline_seg_to_curve requires Seg2D::Spline"),
    }
}

fn clone_spline_curve(
    id: ProfileCurveId,
    [start, end]: [ProfileVertexId; 2],
    degree: u32,
    poles: &[[f64; 2]],
    weights: Option<&[f64]>,
    knots: &[f64],
) -> ProfileCurve {
    ProfileCurve::Spline {
        id,
        start,
        end,
        degree,
        poles: poles.to_vec(),
        weights: weights.map(<[f64]>::to_vec),
        knots: knots.to_vec(),
    }
}

fn arc_sense(ccw: bool) -> ArcSense {
    if ccw {
        ArcSense::CounterClockwise
    } else {
        ArcSense::Clockwise
    }
}

fn extract_one_segment(
    item: SketchDirectedCurve,
    curves: &BTreeMap<ProfileCurveId, &ProfileCurve>,
    vertices: &BTreeMap<ProfileVertexId, [f64; 2]>,
) -> Result<TaggedSeg, EvaluationFailure> {
    let parent = ProfileCurveId(item.curve.0);
    let curve = curves.get(&parent).ok_or_else(|| {
        input_err(format!(
            "thin profile curve {:?}: not found in sketch",
            item.curve
        ))
    })?;
    let seg = curve_to_seg(curve, vertices)?;
    Ok(TaggedSeg {
        seg: if item.reversed { seg.reversed() } else { seg },
        parent,
        role: ThinCurveRole::OuterOffset,
        sub_index: 0,
    })
}

fn curve_to_seg(
    curve: &ProfileCurve,
    vertices: &BTreeMap<ProfileVertexId, [f64; 2]>,
) -> Result<Seg2D, EvaluationFailure> {
    match curve {
        ProfileCurve::Line { start, end, .. } => line_curve_to_seg(*start, *end, vertices),
        ProfileCurve::Arc {
            start,
            end,
            center,
            sense,
            ..
        } => arc_curve_to_seg(*start, *end, *center, *sense, vertices),
        ProfileCurve::Spline { .. } => spline_curve_to_seg(curve, vertices),
        other => Err(input_err(format!(
            "thin feature curve {other:?}: expected line, arc, circle, or spline"
        ))),
    }
}

fn line_curve_to_seg(
    start: ProfileVertexId,
    end: ProfileVertexId,
    vertices: &BTreeMap<ProfileVertexId, [f64; 2]>,
) -> Result<Seg2D, EvaluationFailure> {
    Ok(Seg2D::Line {
        start: lookup_vertex(vertices, start)?,
        end: lookup_vertex(vertices, end)?,
    })
}

fn spline_curve_to_seg(
    curve: &ProfileCurve,
    vertices: &BTreeMap<ProfileVertexId, [f64; 2]>,
) -> Result<Seg2D, EvaluationFailure> {
    let (ends, degree, data) = profile_spline_parts(curve);
    build_spline_seg(ends, degree, data, vertices)
}

type ProfileSplineParts<'a> = (
    (ProfileVertexId, ProfileVertexId),
    u32,
    (&'a [[f64; 2]], Option<&'a [f64]>, &'a [f64]),
);

fn profile_spline_parts(curve: &ProfileCurve) -> ProfileSplineParts<'_> {
    match curve {
        ProfileCurve::Spline {
            start,
            end,
            degree,
            poles,
            weights,
            knots,
            ..
        } => ((*start, *end), *degree, (poles, weights.as_deref(), knots)),
        _ => unreachable!("profile_spline_parts requires ProfileCurve::Spline"),
    }
}

fn build_spline_seg(
    (start, end): (ProfileVertexId, ProfileVertexId),
    degree: u32,
    (poles, weights, knots): (&[[f64; 2]], Option<&[f64]>, &[f64]),
    vertices: &BTreeMap<ProfileVertexId, [f64; 2]>,
) -> Result<Seg2D, EvaluationFailure> {
    Ok(Seg2D::Spline {
        start: lookup_vertex(vertices, start)?,
        end: lookup_vertex(vertices, end)?,
        degree,
        poles: poles.to_vec(),
        weights: weights.map(<[f64]>::to_vec),
        knots: knots.to_vec(),
    })
}

fn arc_curve_to_seg(
    start: ProfileVertexId,
    end: ProfileVertexId,
    center: [f64; 2],
    sense: ArcSense,
    vertices: &BTreeMap<ProfileVertexId, [f64; 2]>,
) -> Result<Seg2D, EvaluationFailure> {
    let p0 = lookup_vertex(vertices, start)?;
    let p1 = lookup_vertex(vertices, end)?;
    Ok(Seg2D::Arc {
        start: p0,
        end: p1,
        center,
        ccw: sense == ArcSense::CounterClockwise,
        radius: dist2d(p0, center),
    })
}

fn lookup_vertex(
    vertices: &BTreeMap<ProfileVertexId, [f64; 2]>,
    id: ProfileVertexId,
) -> Result<[f64; 2], EvaluationFailure> {
    vertices
        .get(&id)
        .copied()
        .ok_or_else(|| input_err(format!("thin profile vertex {id:?}: not found")))
}

fn curve_id(curve: &ProfileCurve) -> ProfileCurveId {
    match curve {
        ProfileCurve::Line { id, .. }
        | ProfileCurve::Circle { id, .. }
        | ProfileCurve::Arc { id, .. }
        | ProfileCurve::Ellipse { id, .. }
        | ProfileCurve::EllipticArc { id, .. }
        | ProfileCurve::Spline { id, .. } => *id,
    }
}

fn input_err(message: String) -> EvaluationFailure {
    Phase::Input.refused(Kind::InvalidInput, Entity::Body, message)
}
