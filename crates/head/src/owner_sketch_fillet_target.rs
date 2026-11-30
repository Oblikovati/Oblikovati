// SPDX-License-Identifier: GPL-2.0-only
//! Target classification for 2D Sketch Fillet (line corners, T-junctions, and arc-line junctions).
use oblikovati_model::sketch::{Sketch2D, SketchEntityId, SketchLineEnd};

pub(super) enum FilletTarget {
    LineCorner {
        lines: [SketchEntityId; 2],
        ends: [SketchLineEnd; 2],
    },
    TJunction {
        through_line: SketchEntityId,
        stem_line: SketchEntityId,
        stem_end: SketchLineEnd,
        side_point: [f64; 2],
    },
    ArcLine {
        arc: SketchEntityId,
        arc_end: SketchLineEnd,
        line: SketchEntityId,
        line_end: SketchLineEnd,
    },
}

pub(super) fn resolve_fillet_target(
    geometry: &Sketch2D,
    first: (SketchEntityId, [f64; 2]),
    second: (SketchEntityId, [f64; 2]),
) -> Result<FilletTarget, String> {
    let (e1, p1) = first;
    let (e2, p2) = second;
    let is_line_1 = geometry.line(e1).is_ok();
    let is_line_2 = geometry.line(e2).is_ok();
    if is_line_1 && is_line_2 {
        if let Some(ends) = matching_line_ends(geometry, [e1, e2])? {
            return Ok(FilletTarget::LineCorner {
                lines: [e1, e2],
                ends,
            });
        }
        if let Some((stem_end, _)) = line_endpoint_on_interior(geometry, e2, e1)? {
            return Ok(FilletTarget::TJunction {
                through_line: e1,
                stem_line: e2,
                stem_end,
                side_point: p1,
            });
        }
        if let Some((stem_end, _)) = line_endpoint_on_interior(geometry, e1, e2)? {
            return Ok(FilletTarget::TJunction {
                through_line: e2,
                stem_line: e1,
                stem_end,
                side_point: p2,
            });
        }
        return Err("Selected lines must meet at a corner or T-junction".into());
    }
    if geometry.arc(e1).is_ok() && is_line_2 {
        let (arc_end, line_end) = matching_arc_line_ends(geometry, e1, e2)?;
        return Ok(FilletTarget::ArcLine {
            arc: e1,
            arc_end,
            line: e2,
            line_end,
        });
    }
    if is_line_1 && geometry.arc(e2).is_ok() {
        let (arc_end, line_end) = matching_arc_line_ends(geometry, e2, e1)?;
        return Ok(FilletTarget::ArcLine {
            arc: e2,
            arc_end,
            line: e1,
            line_end,
        });
    }
    Err("Fillet requires two lines or an arc and a line".into())
}

pub(super) fn matching_line_ends(
    geometry: &Sketch2D,
    lines: [SketchEntityId; 2],
) -> Result<Option<[SketchLineEnd; 2]>, String> {
    if lines[0] == lines[1] {
        return Err("Select two distinct lines".into());
    }
    let a = geometry
        .line(lines[0])
        .map_err(|cause| cause.to_string())?
        .endpoints;
    let b = geometry
        .line(lines[1])
        .map_err(|cause| cause.to_string())?
        .endpoints;
    for (i, pa) in a.into_iter().enumerate() {
        for (j, pb) in b.into_iter().enumerate() {
            if geometry
                .points_coincident(pa, pb)
                .map_err(|cause| cause.to_string())?
            {
                return Ok(Some([
                    if i == 0 {
                        SketchLineEnd::First
                    } else {
                        SketchLineEnd::Last
                    },
                    if j == 0 {
                        SketchLineEnd::First
                    } else {
                        SketchLineEnd::Last
                    },
                ]));
            }
        }
    }
    Ok(None)
}

fn line_endpoint_on_interior(
    geometry: &Sketch2D,
    stem_id: SketchEntityId,
    through_id: SketchEntityId,
) -> Result<Option<(SketchLineEnd, [f64; 2])>, String> {
    let stem = geometry.line(stem_id).map_err(|cause| cause.to_string())?;
    let through = geometry
        .line(through_id)
        .map_err(|cause| cause.to_string())?;
    let a = geometry
        .point(through.endpoints[0])
        .map_err(|cause| cause.to_string())?
        .position;
    let b = geometry
        .point(through.endpoints[1])
        .map_err(|cause| cause.to_string())?
        .position;
    let ab = [b[0] - a[0], b[1] - a[1]];
    let len_sq = ab[0] * ab[0] + ab[1] * ab[1];
    if len_sq <= 1e-12 {
        return Ok(None);
    }
    let len = len_sq.sqrt();
    for (idx, ep) in stem.endpoints.into_iter().enumerate() {
        let p = geometry
            .point(ep)
            .map_err(|cause| cause.to_string())?
            .position;
        let ap = [p[0] - a[0], p[1] - a[1]];
        let t = (ap[0] * ab[0] + ap[1] * ab[1]) / len_sq;
        let perp = (ap[0] * ab[1] - ap[1] * ab[0]).abs() / len;
        if perp <= 1e-4 && t > 1e-4 && t < 1.0 - 1e-4 {
            let end = if idx == 0 {
                SketchLineEnd::First
            } else {
                SketchLineEnd::Last
            };
            return Ok(Some((end, p)));
        }
    }
    Ok(None)
}

fn matching_arc_line_ends(
    geometry: &Sketch2D,
    arc_id: SketchEntityId,
    line_id: SketchEntityId,
) -> Result<(SketchLineEnd, SketchLineEnd), String> {
    let arc = geometry.arc(arc_id).map_err(|cause| cause.to_string())?;
    let line = geometry.line(line_id).map_err(|cause| cause.to_string())?;
    let arc_eps = [arc.start, arc.end];
    for (i, pa) in arc_eps.into_iter().enumerate() {
        for (j, pb) in line.endpoints.into_iter().enumerate() {
            if geometry
                .points_coincident(pa, pb)
                .map_err(|cause| cause.to_string())?
            {
                return Ok((
                    if i == 0 {
                        SketchLineEnd::First
                    } else {
                        SketchLineEnd::Last
                    },
                    if j == 0 {
                        SketchLineEnd::First
                    } else {
                        SketchLineEnd::Last
                    },
                ));
            }
        }
    }
    Err("Selected arc and line must meet at a shared endpoint".into())
}
