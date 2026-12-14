// SPDX-License-Identifier: GPL-2.0-only
//! Exact 2D thin-feature profile construction for Extrude and Revolve (#4361).
use super::thin_profile_geom::{Seg2D, dist2d, offset_chain, reverse_chain, signed_area};
use crate::{
    feature::{
        sketch_prism::{SketchDirectedCurve, SketchPrismSelection},
        thin_feature::ResolvedThinFeature,
    },
    kernel::{
        EvaluationEntity as Entity, EvaluationFailure, EvaluationFailureKind as Kind,
        EvaluationPhase as Phase,
    },
    sketch::SketchEntityId,
};
use martensite_tkbo::profile_extrusion::{
    ArcSense, ProfileCurve, ProfileCurveId, ProfileVertex, ProfileVertexId, Resolution,
    SketchProfile,
};
use std::collections::BTreeMap;

/// Build an exact closed 2D walled profile from an open or closed sketch selection (#4361).
pub(crate) fn build_thin_profile(
    profile: &SketchProfile,
    selection: &SketchPrismSelection,
    thin: ResolvedThinFeature,
    resolution: Resolution,
) -> Result<(SketchProfile, SketchPrismSelection), EvaluationFailure> {
    let (d_neg, d_pos) = validate_thin_bounds(thin, resolution)?;
    let curves = index_curves(profile);
    if let Some((center, radius)) = single_circle(selection, &curves) {
        return build_thin_circle(profile, center, radius, d_neg, d_pos, resolution);
    }
    let vertices = index_vertices(profile);
    let segs = extract_segments(&selection.outer, &curves, &vertices)?;
    if dist2d(segs[0].start(), segs[segs.len() - 1].end()) <= resolution.weld {
        build_closed_thin(profile, &segs, d_neg, d_pos, resolution)
    } else {
        build_open_thin(profile, &segs, d_neg, d_pos, resolution)
    }
}

fn validate_thin_bounds(
    thin: ResolvedThinFeature,
    resolution: Resolution,
) -> Result<(f64, f64), EvaluationFailure> {
    let (d_neg, d_pos) = thin.signed_bounds().map_err(input_err)?;
    if d_pos - d_neg <= resolution.weld {
        return Err(input_err(format!(
            "thin feature wall width {}: expected positive thickness",
            d_pos - d_neg
        )));
    }
    Ok((d_neg, d_pos))
}

fn single_circle(
    selection: &SketchPrismSelection,
    curves: &BTreeMap<ProfileCurveId, &ProfileCurve>,
) -> Option<([f64; 2], f64)> {
    let [single] = selection.outer.as_slice() else {
        return None;
    };
    let ProfileCurve::Circle { center, radius, .. } =
        curves.get(&ProfileCurveId(single.curve.0))?
    else {
        return None;
    };
    Some((*center, *radius))
}

fn build_thin_circle(
    source: &SketchProfile,
    center: [f64; 2],
    radius: f64,
    d_neg: f64,
    d_pos: f64,
    resolution: Resolution,
) -> Result<(SketchProfile, SketchPrismSelection), EvaluationFailure> {
    let r_out = radius + d_pos;
    let r_in = radius + d_neg;
    if r_in <= resolution.weld {
        return Err(input_err(format!(
            "thin feature inward offset {}: exceeds circle radius {radius}",
            -d_neg
        )));
    }
    let out_id = ProfileCurveId(1);
    let in_id = ProfileCurveId(2);
    let thin_profile = SketchProfile {
        plane: source.plane,
        vertices: Vec::new(),
        curves: vec![
            ProfileCurve::Circle {
                id: out_id,
                center,
                radius: r_out,
            },
            ProfileCurve::Circle {
                id: in_id,
                center,
                radius: r_in,
            },
        ],
    };
    let sel = SketchPrismSelection {
        outer: vec![SketchDirectedCurve {
            curve: SketchEntityId(out_id.0),
            reversed: false,
        }],
        holes: vec![vec![SketchDirectedCurve {
            curve: SketchEntityId(in_id.0),
            reversed: true,
        }]],
    };
    Ok((thin_profile, sel))
}

fn build_closed_thin(
    source: &SketchProfile,
    segs: &[Seg2D],
    d_neg: f64,
    d_pos: f64,
    resolution: Resolution,
) -> Result<(SketchProfile, SketchPrismSelection), EvaluationFailure> {
    let min_area = resolution.weld * resolution.weld;
    let ccw = normalize_closed_ccw(segs, min_area)?;
    let outer = offset_oriented(&ccw, -d_pos, true, resolution)?;
    let inner = offset_oriented(&ccw, -d_neg, false, resolution)?;
    validate_annular_areas(&outer, &inner, min_area)?;
    Ok(emit_profile(source, &outer, &[inner]))
}

fn normalize_closed_ccw(segs: &[Seg2D], min_area: f64) -> Result<Vec<Seg2D>, EvaluationFailure> {
    let area = signed_area(segs);
    if area.abs() <= min_area {
        return Err(input_err(
            "thin feature closed profile: expected non-degenerate area".into(),
        ));
    }
    Ok(if area < 0.0 {
        reverse_chain(segs)
    } else {
        segs.to_vec()
    })
}

fn offset_oriented(
    ccw: &[Seg2D],
    signed_dist: f64,
    want_ccw: bool,
    resolution: Resolution,
) -> Result<Vec<Seg2D>, EvaluationFailure> {
    let shifted = offset_chain(ccw, signed_dist, true, resolution).map_err(input_err)?;
    Ok(ensure_orientation(shifted, want_ccw))
}

fn validate_annular_areas(
    outer: &[Seg2D],
    inner: &[Seg2D],
    min_area: f64,
) -> Result<(), EvaluationFailure> {
    let outer_area = signed_area(outer);
    let inner_area = -signed_area(inner);
    if outer_area <= min_area || inner_area <= min_area || outer_area <= inner_area + min_area {
        return Err(input_err(format!(
            "thin feature offset collapsed profile (outer area {outer_area:.6}, inner area {inner_area:.6})"
        )));
    }
    Ok(())
}

fn build_open_thin(
    source: &SketchProfile,
    segs: &[Seg2D],
    d_neg: f64,
    d_pos: f64,
    resolution: Resolution,
) -> Result<(SketchProfile, SketchPrismSelection), EvaluationFailure> {
    let pos = offset_chain(segs, d_pos, false, resolution).map_err(input_err)?;
    let neg = offset_chain(segs, d_neg, false, resolution).map_err(input_err)?;
    let ccw = ensure_orientation(close_open_wall(pos, neg), true);
    let min_area = resolution.weld * resolution.weld;
    if signed_area(&ccw) <= min_area {
        return Err(input_err(
            "thin feature open profile: expected non-degenerate walled area".into(),
        ));
    }
    Ok(emit_profile(source, &ccw, &[]))
}

fn close_open_wall(pos: Vec<Seg2D>, neg: Vec<Seg2D>) -> Vec<Seg2D> {
    let end_cap = Seg2D::Line {
        start: pos[pos.len() - 1].end(),
        end: neg[neg.len() - 1].end(),
    };
    let start_cap = Seg2D::Line {
        start: neg[0].start(),
        end: pos[0].start(),
    };
    let mut loop_segs = Vec::with_capacity(pos.len() + neg.len() + 2);
    loop_segs.extend(pos);
    loop_segs.push(end_cap);
    loop_segs.extend(reverse_chain(&neg));
    loop_segs.push(start_cap);
    loop_segs
}

fn ensure_orientation(segs: Vec<Seg2D>, want_ccw: bool) -> Vec<Seg2D> {
    let is_ccw = signed_area(&segs) >= 0.0;
    if is_ccw == want_ccw {
        segs
    } else {
        reverse_chain(&segs)
    }
}

struct ProfileEmitter {
    next_vid: u64,
    next_cid: u64,
    vertices: Vec<ProfileVertex>,
    curves: Vec<ProfileCurve>,
}

impl ProfileEmitter {
    fn new() -> Self {
        Self {
            next_vid: 1,
            next_cid: 1,
            vertices: Vec::new(),
            curves: Vec::new(),
        }
    }

    fn push_loop_vertices(&mut self, segs: &[Seg2D]) -> u64 {
        let base_vid = self.next_vid;
        for seg in segs {
            let id = ProfileVertexId(self.next_vid);
            self.next_vid += 1;
            self.vertices.push(ProfileVertex {
                id,
                point: seg.start(),
            });
        }
        base_vid
    }

    fn emit_loop(&mut self, segs: &[Seg2D]) -> Vec<SketchDirectedCurve> {
        let base_vid = self.push_loop_vertices(segs);
        let n = segs.len();
        segs.iter()
            .enumerate()
            .map(|(i, &seg)| {
                let cid = ProfileCurveId(self.next_cid);
                self.next_cid += 1;
                let start = ProfileVertexId(base_vid + i as u64);
                let end = ProfileVertexId(base_vid + ((i + 1) % n) as u64);
                self.curves.push(seg_to_curve(seg, cid, start, end));
                SketchDirectedCurve {
                    curve: SketchEntityId(cid.0),
                    reversed: false,
                }
            })
            .collect()
    }
}

fn emit_profile(
    source: &SketchProfile,
    outer: &[Seg2D],
    holes: &[Vec<Seg2D>],
) -> (SketchProfile, SketchPrismSelection) {
    let mut emitter = ProfileEmitter::new();
    let outer_sel = emitter.emit_loop(outer);
    let hole_sels = holes.iter().map(|h| emitter.emit_loop(h)).collect();
    let thin_profile = SketchProfile {
        plane: source.plane,
        vertices: emitter.vertices,
        curves: emitter.curves,
    };
    let selection = SketchPrismSelection {
        outer: outer_sel,
        holes: hole_sels,
    };
    (thin_profile, selection)
}

fn seg_to_curve(
    seg: Seg2D,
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
            center,
            sense: if ccw {
                ArcSense::CounterClockwise
            } else {
                ArcSense::Clockwise
            },
        },
    }
}

fn extract_segments(
    directed: &[SketchDirectedCurve],
    curves: &BTreeMap<ProfileCurveId, &ProfileCurve>,
    vertices: &BTreeMap<ProfileVertexId, [f64; 2]>,
) -> Result<Vec<Seg2D>, EvaluationFailure> {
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

fn extract_one_segment(
    item: SketchDirectedCurve,
    curves: &BTreeMap<ProfileCurveId, &ProfileCurve>,
    vertices: &BTreeMap<ProfileVertexId, [f64; 2]>,
) -> Result<Seg2D, EvaluationFailure> {
    let curve = curves.get(&ProfileCurveId(item.curve.0)).ok_or_else(|| {
        input_err(format!(
            "thin profile curve {:?}: not found in sketch",
            item.curve
        ))
    })?;
    let seg = match curve {
        ProfileCurve::Line { start, end, .. } => Seg2D::Line {
            start: lookup_vertex(vertices, *start)?,
            end: lookup_vertex(vertices, *end)?,
        },
        ProfileCurve::Arc {
            start,
            end,
            center,
            sense,
            ..
        } => {
            let p0 = lookup_vertex(vertices, *start)?;
            let p1 = lookup_vertex(vertices, *end)?;
            Seg2D::Arc {
                start: p0,
                end: p1,
                center: *center,
                ccw: *sense == ArcSense::CounterClockwise,
                radius: dist2d(p0, *center),
            }
        }
        other => {
            return Err(input_err(format!(
                "thin feature curve {other:?}: expected line, arc, or circle"
            )));
        }
    };
    Ok(if item.reversed { seg.reversed() } else { seg })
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

fn index_curves(profile: &SketchProfile) -> BTreeMap<ProfileCurveId, &ProfileCurve> {
    profile.curves.iter().map(|c| (curve_id(c), c)).collect()
}

fn index_vertices(profile: &SketchProfile) -> BTreeMap<ProfileVertexId, [f64; 2]> {
    profile.vertices.iter().map(|v| (v.id, v.point)).collect()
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

/// Build canonical-XY regions for a revolve profile (thin or standard) (#4361).
pub(crate) fn resolve_canonical_revolve_regions(
    input: &crate::feature::sketch_revolve::ResolvedSketchRevolve<'_>,
    resolution: crate::kernel::PrismResolution,
) -> Result<
    (
        Option<std::sync::Arc<super::intersecting::ResolvedRegionList>>,
        SketchPrismSelection,
    ),
    EvaluationFailure,
> {
    if let Some(thin) = input.thin_feature {
        return resolve_thin_revolve_regions(input, thin, resolution);
    }
    let sketch = crate::history::ResolvedDocumentSketch {
        sketch: input.sketch.sketch,
        plane: crate::sketch::SketchPlane::xy(),
        verification: input.sketch.verification,
    };
    let regions = super::regions::resolved_region_list(
        sketch,
        crate::kernel::PrismResolutionPolicy::Fixed(resolution),
    )?;
    Ok((regions, input.selection.clone()))
}

fn resolve_thin_revolve_regions(
    input: &crate::feature::sketch_revolve::ResolvedSketchRevolve<'_>,
    thin: ResolvedThinFeature,
    resolution: crate::kernel::PrismResolution,
) -> Result<
    (
        Option<std::sync::Arc<super::intersecting::ResolvedRegionList>>,
        SketchPrismSelection,
    ),
    EvaluationFailure,
> {
    let (profile, _) = super::regions::input::profile(
        input.sketch.sketch.geometry(),
        crate::sketch::SketchPlane::xy(),
    )?;
    let (thin_profile, thin_sel) =
        build_thin_profile(&profile, input.selection, thin, resolution.kernel())?;
    let regions =
        super::intersecting::ResolvedRegionList::build(&thin_profile, resolution.kernel())?;
    Ok((Some(regions), thin_sel))
}
