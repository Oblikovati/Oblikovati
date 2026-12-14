// SPDX-License-Identifier: GPL-2.0-only
//! Exact 2D analytic segment offsetting and corner joining for thin features (#4361).
use martensite_tkbo::profile_extrusion::Resolution;

#[derive(Clone, Copy, Debug)]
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
}

impl Seg2D {
    pub(super) fn start(self) -> [f64; 2] {
        match self {
            Self::Line { start, .. } | Self::Arc { start, .. } => start,
        }
    }

    pub(super) fn end(self) -> [f64; 2] {
        match self {
            Self::Line { end, .. } | Self::Arc { end, .. } => end,
        }
    }

    pub(super) fn set_start(&mut self, pt: [f64; 2]) {
        match self {
            Self::Line { start, .. } | Self::Arc { start, .. } => *start = pt,
        }
    }

    pub(super) fn set_end(&mut self, pt: [f64; 2]) {
        match self {
            Self::Line { end, .. } | Self::Arc { end, .. } => *end = pt,
        }
    }

    pub(super) fn reversed(mut self) -> Self {
        let (s, e) = (self.start(), self.end());
        self.set_start(e);
        self.set_end(s);
        if let Self::Arc { ccw, .. } = &mut self {
            *ccw = !*ccw;
        }
        self
    }

    fn arc_circle(self) -> Option<([f64; 2], f64)> {
        match self {
            Self::Arc { center, radius, .. } => Some((center, radius)),
            Self::Line { .. } => None,
        }
    }
}

pub(super) fn dist2d(a: [f64; 2], b: [f64; 2]) -> f64 {
    (a[0] - b[0]).hypot(a[1] - b[1])
}

pub(super) fn reverse_chain(segs: &[Seg2D]) -> Vec<Seg2D> {
    segs.iter().rev().map(|s| s.reversed()).collect()
}

pub(super) fn signed_area(segs: &[Seg2D]) -> f64 {
    segs.iter().copied().map(segment_signed_area).sum()
}

fn segment_signed_area(seg: Seg2D) -> f64 {
    let a = seg.start();
    let b = seg.end();
    let chord = 0.5 * (a[0] * b[1] - b[0] * a[1]);
    let Seg2D::Arc {
        center,
        ccw,
        radius,
        ..
    } = seg
    else {
        return chord;
    };
    let delta = arc_sweep(a, b, center, ccw);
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

pub(super) fn offset_chain(
    segs: &[Seg2D],
    signed_dist: f64,
    closed: bool,
    resolution: Resolution,
) -> Result<Vec<Seg2D>, String> {
    if signed_dist.abs() <= resolution.weld {
        return Ok(segs.to_vec());
    }
    let mut shifted = Vec::with_capacity(segs.len());
    for &seg in segs {
        shifted.push(offset_segment(seg, signed_dist, resolution)?);
    }
    join_offset_segments(segs, shifted, signed_dist, closed, resolution)
}

fn offset_segment(seg: Seg2D, d: f64, resolution: Resolution) -> Result<Seg2D, String> {
    match seg {
        Seg2D::Line { start, end } => offset_line(start, end, d, resolution),
        Seg2D::Arc {
            start,
            end,
            center,
            ccw,
            radius,
        } => offset_arc(start, end, center, ccw, radius, d, resolution),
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
        return Err("thin profile contains a degenerate zero-length line segment".into());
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
    orig: &[Seg2D],
    mut shifted: Vec<Seg2D>,
    d: f64,
    closed: bool,
    resolution: Resolution,
) -> Result<Vec<Seg2D>, String> {
    let n = shifted.len();
    let pairs = if closed { n } else { n.saturating_sub(1) };
    let mut connectors: Vec<Option<Seg2D>> = vec![None; n];
    for i in 0..pairs {
        let j = (i + 1) % n;
        let (prev, next, filler) = join_pair(shifted[i], shifted[j], orig[i].end(), d, resolution)?;
        shifted[i] = prev;
        shifted[j] = next;
        connectors[i] = filler;
    }
    Ok(interleave_connectors(shifted, connectors))
}

fn interleave_connectors(shifted: Vec<Seg2D>, connectors: Vec<Option<Seg2D>>) -> Vec<Seg2D> {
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
    d: f64,
    resolution: Resolution,
) -> Result<(Seg2D, Seg2D, Option<Seg2D>), String> {
    if dist2d(prev.end(), next.start()) <= resolution.weld {
        let mid = [
            0.5 * (prev.end()[0] + next.start()[0]),
            0.5 * (prev.end()[1] + next.start()[1]),
        ];
        prev.set_end(mid);
        next.set_start(mid);
        return Ok((prev, next, None));
    }
    if let Some(pt) = intersect_pair(prev, next, corner, resolution) {
        prev.set_end(pt);
        next.set_start(pt);
        return Ok((prev, next, None));
    }
    let filler = Seg2D::Arc {
        start: prev.end(),
        end: next.start(),
        center: corner,
        ccw: d < 0.0,
        radius: d.abs(),
    };
    Ok((prev, next, Some(filler)))
}

fn intersect_pair(a: Seg2D, b: Seg2D, corner: [f64; 2], res: Resolution) -> Option<[f64; 2]> {
    match (a.arc_circle(), b.arc_circle()) {
        (None, None) => intersect_lines(a.start(), a.end(), b.start(), b.end(), res),
        (None, Some((c, r))) => intersect_line_circle(a.start(), a.end(), c, r, corner, res),
        (Some((c, r)), None) => intersect_line_circle(b.start(), b.end(), c, r, corner, res),
        (Some((c1, r1)), Some((c2, r2))) => intersect_circles(c1, r1, c2, r2, corner, res),
    }
}

fn intersect_lines(
    a0: [f64; 2],
    a1: [f64; 2],
    b0: [f64; 2],
    b1: [f64; 2],
    res: Resolution,
) -> Option<[f64; 2]> {
    let ua = [a1[0] - a0[0], a1[1] - a0[1]];
    let ub = [b1[0] - b0[0], b1[1] - b0[1]];
    let la = ua[0].hypot(ua[1]);
    let lb = ub[0].hypot(ub[1]);
    let det = ua[0] * ub[1] - ua[1] * ub[0];
    if la <= res.weld || lb <= res.weld || det.abs() <= res.angular * la * lb {
        return None;
    }
    let dp = [b0[0] - a0[0], b0[1] - a0[1]];
    let t = (dp[0] * ub[1] - dp[1] * ub[0]) / det;
    Some([a0[0] + t * ua[0], a0[1] + t * ua[1]])
}

fn intersect_line_circle(
    a0: [f64; 2],
    a1: [f64; 2],
    center: [f64; 2],
    radius: f64,
    corner: [f64; 2],
    res: Resolution,
) -> Option<[f64; 2]> {
    let dx = a1[0] - a0[0];
    let dy = a1[1] - a0[1];
    let len = dx.hypot(dy);
    if len <= res.weld {
        return None;
    }
    let ux = dx / len;
    let uy = dy / len;
    let fx = a0[0] - center[0];
    let fy = a0[1] - center[1];
    let b = fx * ux + fy * uy;
    let c = fx * fx + fy * fy - radius * radius;
    let disc = b * b - c;
    if disc < 0.0 {
        return None;
    }
    let s = disc.sqrt();
    let p1 = [a0[0] + (-b - s) * ux, a0[1] + (-b - s) * uy];
    let p2 = [a0[0] + (-b + s) * ux, a0[1] + (-b + s) * uy];
    Some(closest_point(p1, p2, corner))
}

fn intersect_circles(
    c1: [f64; 2],
    r1: f64,
    c2: [f64; 2],
    r2: f64,
    corner: [f64; 2],
    res: Resolution,
) -> Option<[f64; 2]> {
    let d = dist2d(c1, c2);
    if d <= res.weld || d > r1 + r2 + res.weld || d < (r1 - r2).abs() - res.weld {
        return None;
    }
    let a = (r1 * r1 - r2 * r2 + d * d) / (2.0 * d);
    let h = (r1 * r1 - a * a).max(0.0).sqrt();
    let mx = c1[0] + a * (c2[0] - c1[0]) / d;
    let my = c1[1] + a * (c2[1] - c1[1]) / d;
    let rx = -(c2[1] - c1[1]) * (h / d);
    let ry = (c2[0] - c1[0]) * (h / d);
    Some(closest_point(
        [mx + rx, my + ry],
        [mx - rx, my - ry],
        corner,
    ))
}

fn closest_point(p1: [f64; 2], p2: [f64; 2], target: [f64; 2]) -> [f64; 2] {
    if dist2d(p1, target) <= dist2d(p2, target) {
        p1
    } else {
        p2
    }
}
