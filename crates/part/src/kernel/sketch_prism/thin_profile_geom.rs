// SPDX-License-Identifier: GPL-2.0-only
//! Exact 2D analytic segment offsetting and corner joining for thin features (#4361).
use super::{
    thin_profile_intersect::{corner_turn, intersect_pair},
    thin_profile_spline::{offset_spline_segments, reverse_spline, spline_signed_area},
};
use martensite_tkbo::profile_extrusion::{ProfileCurveId, Resolution};

/// Deterministic provenance role of each generated curve in a thin-feature profile.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum ThinCurveRole {
    OuterOffset,
    InnerOffset,
    PositiveOffset,
    NegativeOffset,
    OuterCornerArc,
    InnerCornerArc,
    PositiveCornerArc,
    NegativeCornerArc,
    StartCap,
    EndCap,
}

#[derive(Clone, Debug)]
pub(super) struct TaggedSeg {
    pub(super) seg: Seg2D,
    pub(super) parent: ProfileCurveId,
    pub(super) role: ThinCurveRole,
    pub(super) sub_index: u32,
}

impl TaggedSeg {
    pub(super) fn reversed(&self) -> Self {
        Self {
            seg: self.seg.reversed(),
            parent: self.parent,
            role: self.role,
            sub_index: self.sub_index,
        }
    }
}

#[derive(Clone, Debug)]
pub(super) enum Seg2D {
    Line {
        start: [f64; 2],
        end: [f64; 2],
    },
    Arc {
        start: [f64; 2],
        end: [f64; 2],
        center: [f64; 2],
        ccw: bool,
        radius: f64,
    },
    Spline {
        start: [f64; 2],
        end: [f64; 2],
        degree: u32,
        poles: Vec<[f64; 2]>,
        weights: Option<Vec<f64>>,
        knots: Vec<f64>,
    },
}

impl Seg2D {
    pub(super) fn start(&self) -> [f64; 2] {
        match self {
            Self::Line { start, .. } | Self::Arc { start, .. } | Self::Spline { start, .. } => {
                *start
            }
        }
    }

    pub(super) fn end(&self) -> [f64; 2] {
        match self {
            Self::Line { end, .. } | Self::Arc { end, .. } | Self::Spline { end, .. } => *end,
        }
    }

    pub(super) fn set_start(&mut self, pt: [f64; 2]) {
        match self {
            Self::Line { start, .. } | Self::Arc { start, .. } | Self::Spline { start, .. } => {
                *start = pt;
            }
        }
    }

    pub(super) fn set_end(&mut self, pt: [f64; 2]) {
        match self {
            Self::Line { end, .. } | Self::Arc { end, .. } | Self::Spline { end, .. } => *end = pt,
        }
    }

    pub(super) fn reversed(&self) -> Self {
        match self {
            Self::Line { start, end } => Self::Line {
                start: *end,
                end: *start,
            },
            Self::Arc {
                start,
                end,
                center,
                ccw,
                radius,
            } => Self::Arc {
                start: *end,
                end: *start,
                center: *center,
                ccw: !*ccw,
                radius: *radius,
            },
            Self::Spline {
                start,
                end,
                degree,
                poles,
                weights,
                knots,
            } => reverse_spline(
                *start,
                *end,
                *degree,
                poles.clone(),
                weights.clone(),
                knots.clone(),
            ),
        }
    }

    pub(super) fn tangent_at(&self, pt: [f64; 2], weld: f64) -> Option<[f64; 2]> {
        match self {
            Self::Line { start, end } => unit_vec([end[0] - start[0], end[1] - start[1]], weld),
            Self::Arc {
                center,
                ccw,
                radius,
                ..
            } => arc_tangent_at(pt, *center, *ccw, *radius, weld),
            Self::Spline { .. } => None,
        }
    }

    pub(super) fn end_tangent(&self, weld: f64) -> Option<[f64; 2]> {
        self.tangent_at(self.end(), weld)
    }

    pub(super) fn start_tangent(&self, weld: f64) -> Option<[f64; 2]> {
        self.tangent_at(self.start(), weld)
    }
}

pub(super) fn dist2d(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

pub(super) fn reverse_chain(segs: &[TaggedSeg]) -> Vec<TaggedSeg> {
    segs.iter().rev().map(TaggedSeg::reversed).collect()
}

pub(super) fn signed_area(segs: &[TaggedSeg]) -> f64 {
    segs.iter().map(|t| segment_signed_area(&t.seg)).sum()
}

fn segment_signed_area(seg: &Seg2D) -> f64 {
    match seg {
        Seg2D::Line { start, end } => 0.5 * (start[0] * end[1] - end[0] * start[1]),
        Seg2D::Arc {
            start,
            end,
            center,
            ccw,
            radius,
        } => {
            let chord = 0.5 * (start[0] * end[1] - end[0] * start[1]);
            let delta = arc_sweep(*start, *end, *center, *ccw);
            chord + 0.5 * radius * radius * (delta - delta.sin())
        }
        Seg2D::Spline {
            degree,
            poles,
            weights,
            knots,
            ..
        } => spline_signed_area(*degree, poles, weights.as_deref(), knots),
    }
}

fn arc_sweep(start: [f64; 2], end: [f64; 2], center: [f64; 2], ccw: bool) -> f64 {
    let a0 = (start[1] - center[1]).atan2(start[0] - center[0]);
    let a1 = (end[1] - center[1]).atan2(end[0] - center[0]);
    let mut delta = a1 - a0;
    if ccw {
        while delta <= 0.0 {
            delta += std::f64::consts::TAU;
        }
    } else {
        while delta >= 0.0 {
            delta -= std::f64::consts::TAU;
        }
    }
    delta
}

pub(super) fn offset_chain(
    segs: &[TaggedSeg],
    signed_dist: f64,
    closed: bool,
    offset_role: ThinCurveRole,
    corner_role: ThinCurveRole,
    resolution: Resolution,
) -> Result<Vec<TaggedSeg>, String> {
    let has_spline = segs.iter().any(|t| matches!(t.seg, Seg2D::Spline { .. }));
    if signed_dist.abs() <= resolution.weld && !has_spline {
        return Ok(retag_chain(segs, offset_role));
    }
    let mut shifted = Vec::with_capacity(segs.len());
    let mut expanded = Vec::with_capacity(segs.len());
    for item in segs {
        let pieces = offset_tagged_segment(item, signed_dist, offset_role, resolution)?;
        expanded.extend(std::iter::repeat_n(item.clone(), pieces.len()));
        shifted.extend(pieces);
    }
    Ok(join_offset_segments(
        &expanded,
        shifted,
        signed_dist,
        closed,
        corner_role,
        resolution,
    ))
}

fn retag_chain(segs: &[TaggedSeg], role: ThinCurveRole) -> Vec<TaggedSeg> {
    segs.iter()
        .map(|item| TaggedSeg {
            seg: item.seg.clone(),
            parent: item.parent,
            role,
            sub_index: item.sub_index,
        })
        .collect()
}

fn offset_tagged_segment(
    item: &TaggedSeg,
    d: f64,
    role: ThinCurveRole,
    resolution: Resolution,
) -> Result<Vec<TaggedSeg>, String> {
    if let Seg2D::Spline {
        degree,
        poles,
        weights,
        knots,
        ..
    } = &item.seg
    {
        return offset_spline_segments(
            item.parent,
            role,
            *degree,
            poles,
            weights.as_deref(),
            knots,
            d,
            resolution,
        );
    }
    let seg = if d.abs() <= resolution.weld {
        item.seg.clone()
    } else {
        offset_analytic_segment(&item.seg, d, resolution)?
    };
    Ok(vec![TaggedSeg {
        seg,
        parent: item.parent,
        role,
        sub_index: item.sub_index,
    }])
}

fn offset_analytic_segment(seg: &Seg2D, d: f64, resolution: Resolution) -> Result<Seg2D, String> {
    match seg {
        Seg2D::Line { start, end } => offset_line(*start, *end, d, resolution),
        Seg2D::Arc {
            start,
            end,
            center,
            ccw,
            radius,
        } => offset_arc(*start, *end, *center, *ccw, *radius, d, resolution),
        Seg2D::Spline { .. } => Err("thin feature: unexpected spline in analytic offset".into()),
    }
}

fn offset_line(
    start: [f64; 2],
    end: [f64; 2],
    d: f64,
    resolution: Resolution,
) -> Result<Seg2D, String> {
    let dx = end[0] - start[0];
    let dy = end[1] - start[1];
    let len = dx.hypot(dy);
    if len <= resolution.weld {
        return Err(format!(
            "thin profile line length {len}: expected > {}",
            resolution.weld
        ));
    }
    let nx = -dy / len;
    let ny = dx / len;
    Ok(Seg2D::Line {
        start: [start[0] + d * nx, start[1] + d * ny],
        end: [end[0] + d * nx, end[1] + d * ny],
    })
}

fn offset_arc(
    start: [f64; 2],
    end: [f64; 2],
    center: [f64; 2],
    ccw: bool,
    radius: f64,
    d: f64,
    resolution: Resolution,
) -> Result<Seg2D, String> {
    let r_new = if ccw { radius - d } else { radius + d };
    if r_new <= resolution.weld {
        return Err(format!(
            "thin feature offset {d:?}: collapses arc of radius {radius:?}"
        ));
    }
    let scale = r_new / radius;
    Ok(Seg2D::Arc {
        start: [
            center[0] + (start[0] - center[0]) * scale,
            center[1] + (start[1] - center[1]) * scale,
        ],
        end: [
            center[0] + (end[0] - center[0]) * scale,
            center[1] + (end[1] - center[1]) * scale,
        ],
        center,
        ccw,
        radius: r_new,
    })
}

fn join_offset_segments(
    orig: &[TaggedSeg],
    mut shifted: Vec<TaggedSeg>,
    d: f64,
    closed: bool,
    corner_role: ThinCurveRole,
    resolution: Resolution,
) -> Vec<TaggedSeg> {
    let n = shifted.len();
    let pairs = if closed { n } else { n.saturating_sub(1) };
    let mut connectors: Vec<Option<TaggedSeg>> = vec![None; n];
    for i in 0..pairs {
        let j = (i + 1) % n;
        let orig_turn = corner_turn(&orig[i].seg, &orig[j].seg, resolution.weld);
        let (prev, next, filler) = join_pair(
            shifted[i].seg.clone(),
            shifted[j].seg.clone(),
            orig[i].seg.end(),
            orig_turn,
            d,
            resolution,
        );
        shifted[i].seg = prev;
        shifted[j].seg = next;
        connectors[i] = filler.map(|seg| TaggedSeg {
            seg,
            parent: orig[i].parent,
            role: corner_role,
            sub_index: orig[i].sub_index,
        });
    }
    interleave_connectors(shifted, connectors)
}

fn interleave_connectors(
    shifted: Vec<TaggedSeg>,
    connectors: Vec<Option<TaggedSeg>>,
) -> Vec<TaggedSeg> {
    let mut out = Vec::with_capacity(shifted.len() * 2);
    for (seg, filler) in shifted.into_iter().zip(connectors) {
        out.push(seg);
        if let Some(fill) = filler {
            out.push(fill);
        }
    }
    out
}

fn join_pair(
    mut prev: Seg2D,
    mut next: Seg2D,
    corner: [f64; 2],
    orig_turn: Option<f64>,
    d: f64,
    resolution: Resolution,
) -> (Seg2D, Seg2D, Option<Seg2D>) {
    if dist2d(prev.end(), next.start()) <= resolution.weld {
        let mid = midpoint(prev.end(), next.start());
        prev.set_end(mid);
        next.set_start(mid);
        return (prev, next, None);
    }
    if let Some(pt) = intersect_pair(&prev, &next, orig_turn, resolution) {
        prev.set_end(pt);
        next.set_start(pt);
        return (prev, next, None);
    }
    let filler = Seg2D::Arc {
        start: prev.end(),
        end: next.start(),
        center: corner,
        ccw: d < 0.0,
        radius: d.abs(),
    };
    (prev, next, Some(filler))
}

fn midpoint(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])]
}

fn arc_tangent_at(
    pt: [f64; 2],
    center: [f64; 2],
    ccw: bool,
    radius: f64,
    weld: f64,
) -> Option<[f64; 2]> {
    if radius <= weld {
        return None;
    }
    let rx = (pt[0] - center[0]) / radius;
    let ry = (pt[1] - center[1]) / radius;
    Some(if ccw { [-ry, rx] } else { [ry, -rx] })
}

fn unit_vec(v: [f64; 2], weld: f64) -> Option<[f64; 2]> {
    let len = v[0].hypot(v[1]);
    (len > weld).then(|| [v[0] / len, v[1] / len])
}
