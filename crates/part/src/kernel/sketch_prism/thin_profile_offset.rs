// SPDX-License-Identifier: GPL-2.0-only
//! Segment offsetting and corner-join assembly for 2D thin-feature profiles (#4361).
use super::{
    thin_profile_geom::{Seg2D, TaggedSeg, ThinCurveRole, dist2d},
    thin_profile_intersect::{corner_turn, intersect_pair},
    thin_profile_spline::offset_spline_segments,
};
use martensite_tkbo::profile_extrusion::Resolution;

pub(super) fn offset_chain(
    segs: &[TaggedSeg],
    signed_dist: f64,
    closed: bool,
    offset_role: ThinCurveRole,
    corner_role: ThinCurveRole,
    res: Resolution,
) -> Result<Vec<TaggedSeg>, String> {
    if signed_dist.abs() <= res.weld && !has_spline(segs) {
        return Ok(retag_chain(segs, offset_role));
    }
    let (expanded, shifted) = offset_all_segments(segs, signed_dist, offset_role, res)?;
    let cfg = JoinConfig {
        signed_dist,
        closed,
        corner_role,
        res,
    };
    Ok(join_offset_segments(&expanded, shifted, cfg))
}

fn has_spline(segs: &[TaggedSeg]) -> bool {
    segs.iter().any(|t| matches!(t.seg, Seg2D::Spline { .. }))
}

#[derive(Clone, Copy)]
struct JoinConfig {
    signed_dist: f64,
    closed: bool,
    corner_role: ThinCurveRole,
    res: Resolution,
}

fn offset_all_segments(
    segs: &[TaggedSeg],
    signed_dist: f64,
    offset_role: ThinCurveRole,
    res: Resolution,
) -> Result<(Vec<TaggedSeg>, Vec<TaggedSeg>), String> {
    let (mut shifted, mut expanded) = (
        Vec::with_capacity(segs.len()),
        Vec::with_capacity(segs.len()),
    );
    for item in segs {
        let pieces = offset_tagged_segment(item, signed_dist, offset_role, res)?;
        expanded.extend(std::iter::repeat_n(item.clone(), pieces.len()));
        shifted.extend(pieces);
    }
    Ok((expanded, shifted))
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
    res: Resolution,
) -> Result<Vec<TaggedSeg>, String> {
    if matches!(item.seg, Seg2D::Spline { .. }) {
        return offset_spline_item(item, d, role, res);
    }
    let seg = offset_non_spline(&item.seg, d, res)?;
    Ok(vec![TaggedSeg {
        seg,
        parent: item.parent,
        role,
        sub_index: item.sub_index,
    }])
}

fn offset_non_spline(seg: &Seg2D, d: f64, res: Resolution) -> Result<Seg2D, String> {
    if d.abs() <= res.weld {
        Ok(seg.clone())
    } else {
        offset_analytic_segment(seg, d, res)
    }
}

fn offset_spline_item(
    item: &TaggedSeg,
    d: f64,
    role: ThinCurveRole,
    res: Resolution,
) -> Result<Vec<TaggedSeg>, String> {
    let (degree, poles, weights, knots) = spline_parts(&item.seg);
    offset_spline_segments((item.parent, role), degree, poles, weights, knots, d, res)
}

type SplineParts<'a> = (u32, &'a [[f64; 2]], Option<&'a [f64]>, &'a [f64]);

fn spline_parts(seg: &Seg2D) -> SplineParts<'_> {
    match seg {
        Seg2D::Spline {
            degree,
            poles,
            weights,
            knots,
            ..
        } => (*degree, poles, weights.as_deref(), knots),
        _ => unreachable!("spline_parts requires Seg2D::Spline"),
    }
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
        } => offset_arc([*start, *end], *center, (*ccw, *radius), d, resolution),
        Seg2D::Spline { .. } => Err("thin feature: unexpected spline in analytic offset".into()),
    }
}

fn offset_line(
    start: [f64; 2],
    end: [f64; 2],
    d: f64,
    resolution: Resolution,
) -> Result<Seg2D, String> {
    let (dx, dy) = (end[0] - start[0], end[1] - start[1]);
    let len = dx.hypot(dy);
    if len <= resolution.weld {
        let weld = resolution.weld;
        return Err(format!("thin profile line length {len}: expected > {weld}"));
    }
    let (nx, ny) = (-dy / len, dx / len);
    Ok(Seg2D::Line {
        start: [start[0] + d * nx, start[1] + d * ny],
        end: [end[0] + d * nx, end[1] + d * ny],
    })
}

fn offset_arc(
    [start, end]: [[f64; 2]; 2],
    center: [f64; 2],
    (ccw, radius): (bool, f64),
    d: f64,
    resolution: Resolution,
) -> Result<Seg2D, String> {
    let r_new = checked_offset_arc_radius(radius, d, ccw, resolution.weld)?;
    let scale = r_new / radius;
    let start = scale_about(start, center, scale);
    let end = scale_about(end, center, scale);
    Ok(Seg2D::Arc {
        start,
        end,
        center,
        ccw,
        radius: r_new,
    })
}

fn checked_offset_arc_radius(radius: f64, d: f64, ccw: bool, weld: f64) -> Result<f64, String> {
    let r_new = if ccw { radius - d } else { radius + d };
    if r_new <= weld {
        return Err(format!(
            "thin feature offset {d:?}: collapses arc of radius {radius:?}"
        ));
    }
    Ok(r_new)
}

fn scale_about(pt: [f64; 2], center: [f64; 2], scale: f64) -> [f64; 2] {
    [
        center[0] + (pt[0] - center[0]) * scale,
        center[1] + (pt[1] - center[1]) * scale,
    ]
}

fn join_offset_segments(
    orig: &[TaggedSeg],
    mut shifted: Vec<TaggedSeg>,
    cfg: JoinConfig,
) -> Vec<TaggedSeg> {
    let n = shifted.len();
    let pairs = if cfg.closed { n } else { n.saturating_sub(1) };
    let mut connectors: Vec<Option<TaggedSeg>> = vec![None; n];
    for (i, slot) in connectors.iter_mut().enumerate().take(pairs) {
        let j = (i + 1) % n;
        *slot = join_corner_at(orig, &mut shifted, (i, j), cfg);
    }
    interleave_connectors(shifted, connectors)
}

fn join_corner_at(
    orig: &[TaggedSeg],
    shifted: &mut [TaggedSeg],
    (i, j): (usize, usize),
    cfg: JoinConfig,
) -> Option<TaggedSeg> {
    let turn = corner_turn(&orig[i].seg, &orig[j].seg, cfg.res.weld);
    let (prev, next, filler) = join_pair(
        shifted[i].seg.clone(),
        shifted[j].seg.clone(),
        orig[i].seg.end(),
        turn,
        cfg.signed_dist,
        cfg.res,
    );
    shifted[i].seg = prev;
    shifted[j].seg = next;
    filler.map(|seg| corner_connector(&orig[i], seg, cfg.corner_role))
}

fn corner_connector(orig: &TaggedSeg, seg: Seg2D, role: ThinCurveRole) -> TaggedSeg {
    TaggedSeg {
        seg,
        parent: orig.parent,
        role,
        sub_index: orig.sub_index,
    }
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
    if let Some(pt) = direct_or_miter_point(&prev, &next, orig_turn, resolution) {
        prev.set_end(pt);
        next.set_start(pt);
        return (prev, next, None);
    }
    let filler = corner_arc_filler(prev.end(), next.start(), corner, d);
    (prev, next, Some(filler))
}

fn corner_arc_filler(start: [f64; 2], end: [f64; 2], center: [f64; 2], d: f64) -> Seg2D {
    Seg2D::Arc {
        start,
        end,
        center,
        ccw: d < 0.0,
        radius: d.abs(),
    }
}

fn direct_or_miter_point(
    prev: &Seg2D,
    next: &Seg2D,
    orig_turn: Option<f64>,
    resolution: Resolution,
) -> Option<[f64; 2]> {
    if dist2d(prev.end(), next.start()) <= resolution.weld {
        return Some(midpoint(prev.end(), next.start()));
    }
    intersect_pair(prev, next, orig_turn, resolution)
}

fn midpoint(a: [f64; 2], b: [f64; 2]) -> [f64; 2] {
    [0.5 * (a[0] + b[0]), 0.5 * (a[1] + b[1])]
}
