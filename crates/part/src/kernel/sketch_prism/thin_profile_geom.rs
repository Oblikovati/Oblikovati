// SPDX-License-Identifier: GPL-2.0-only
//! Exact 2D analytic segment representation, area, and reversal for thin features (#4361).
pub(super) use super::thin_profile_offset::offset_chain;
use super::thin_profile_spline::{reverse_spline, spline_signed_area};
use martensite_tkbo::profile_extrusion::ProfileCurveId;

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
            Self::Arc { .. } => reverse_arc_seg(self),
            Self::Spline { .. } => reverse_spline_seg(self),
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

fn reverse_arc_seg(seg: &Seg2D) -> Seg2D {
    let Seg2D::Arc {
        start,
        end,
        center,
        ccw,
        radius,
    } = seg
    else {
        unreachable!("reverse_arc_seg requires Seg2D::Arc");
    };
    Seg2D::Arc {
        start: *end,
        end: *start,
        center: *center,
        ccw: !*ccw,
        radius: *radius,
    }
}

fn reverse_spline_seg(seg: &Seg2D) -> Seg2D {
    match seg {
        Seg2D::Spline {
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
        _ => unreachable!("reverse_spline_seg requires Seg2D::Spline"),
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
        } => arc_signed_area(*start, *end, *center, *ccw, *radius),
        Seg2D::Spline {
            degree,
            poles,
            weights,
            knots,
            ..
        } => spline_signed_area(*degree, poles, weights.as_deref(), knots),
    }
}

fn arc_signed_area(
    start: [f64; 2],
    end: [f64; 2],
    center: [f64; 2],
    ccw: bool,
    radius: f64,
) -> f64 {
    let chord = 0.5 * (start[0] * end[1] - end[0] * start[1]);
    let delta = arc_sweep(start, end, center, ccw);
    chord + 0.5 * radius * radius * (delta - delta.sin())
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
