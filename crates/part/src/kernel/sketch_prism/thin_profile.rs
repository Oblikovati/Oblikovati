// SPDX-License-Identifier: GPL-2.0-only
//! Exact 2D thin-feature profile construction for Extrude, Revolve, and Sweep (#4361).
use super::{
    thin_profile_emit::{
        collision_err, derived_curve_id, emit_profile, extract_segments, index_curves,
        index_vertices,
    },
    thin_profile_geom::{
        Seg2D, TaggedSeg, ThinCurveRole, dist2d, offset_chain, reverse_chain, signed_area,
    },
};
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
use martensite_tkbo::profile_extrusion::{ProfileCurve, ProfileCurveId, Resolution, SketchProfile};
use std::collections::BTreeMap;

/// Build an exact closed 2D walled profile from an open or closed sketch selection (#4361).
pub(crate) fn build_thin_profile(
    profile: &SketchProfile,
    selection: &SketchPrismSelection,
    thin: ResolvedThinFeature,
    resolution: Resolution,
) -> Result<(SketchProfile, SketchPrismSelection), EvaluationFailure> {
    reject_profile_holes(selection)?;
    let (d_neg, d_pos) = validate_thin_bounds(thin, resolution)?;
    let curves = index_curves(profile);
    if let Some((parent, center, radius)) = single_circle(selection, &curves) {
        return build_thin_circle(profile, parent, center, radius, (d_neg, d_pos), resolution);
    }
    let segs = extract_segments(&selection.outer, &curves, &index_vertices(profile))?;
    if dist2d(segs[0].seg.start(), segs[segs.len() - 1].seg.end()) <= resolution.weld {
        build_closed_thin(profile, &segs, d_neg, d_pos, resolution)
    } else {
        build_open_thin(profile, &segs, d_neg, d_pos, resolution)
    }
}

fn reject_profile_holes(selection: &SketchPrismSelection) -> Result<(), EvaluationFailure> {
    if selection.holes.is_empty() {
        return Ok(());
    }
    Err(Phase::Profile.refused(
        Kind::Unsupported,
        Entity::Body,
        format!(
            "thin feature on closed profile with {} interior hole(s): expected a single outer loop without holes",
            selection.holes.len()
        ),
    ))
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
) -> Option<(ProfileCurveId, [f64; 2], f64)> {
    let [single] = selection.outer.as_slice() else {
        return None;
    };
    let parent = ProfileCurveId(single.curve.0);
    let ProfileCurve::Circle { center, radius, .. } = curves.get(&parent)? else {
        return None;
    };
    Some((parent, *center, *radius))
}

fn build_thin_circle(
    source: &SketchProfile,
    parent: ProfileCurveId,
    center: [f64; 2],
    radius: f64,
    (d_neg, d_pos): (f64, f64),
    resolution: Resolution,
) -> Result<(SketchProfile, SketchPrismSelection), EvaluationFailure> {
    let r_in = checked_circle_inner_radius(radius, d_neg, resolution.weld)?;
    let (out_id, in_id) = thin_circle_ids(parent)?;
    let curves = thin_circle_curves(out_id, in_id, center, radius + d_pos, r_in);
    let thin_profile = SketchProfile {
        plane: source.plane,
        vertices: vec![],
        curves,
    };
    Ok((thin_profile, circle_selection(out_id, in_id)))
}

fn checked_circle_inner_radius(
    radius: f64,
    d_neg: f64,
    weld: f64,
) -> Result<f64, EvaluationFailure> {
    let r_in = radius + d_neg;
    if r_in <= weld {
        let inward = -d_neg;
        return Err(input_err(format!(
            "thin feature inward offset {inward}: exceeds circle radius {radius}"
        )));
    }
    Ok(r_in)
}

fn thin_circle_ids(
    parent: ProfileCurveId,
) -> Result<(ProfileCurveId, ProfileCurveId), EvaluationFailure> {
    let out_id = derived_curve_id(parent, ThinCurveRole::OuterOffset, 0);
    let in_id = derived_curve_id(parent, ThinCurveRole::InnerOffset, 0);
    if out_id == in_id {
        return Err(collision_err("curve", out_id.0));
    }
    Ok((out_id, in_id))
}

fn thin_circle_curves(
    out_id: ProfileCurveId,
    in_id: ProfileCurveId,
    center: [f64; 2],
    r_out: f64,
    r_in: f64,
) -> Vec<ProfileCurve> {
    vec![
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
    ]
}

fn circle_selection(out_id: ProfileCurveId, in_id: ProfileCurveId) -> SketchPrismSelection {
    SketchPrismSelection {
        outer: vec![SketchDirectedCurve {
            curve: SketchEntityId(out_id.0),
            reversed: false,
        }],
        holes: vec![vec![SketchDirectedCurve {
            curve: SketchEntityId(in_id.0),
            reversed: true,
        }]],
    }
}

fn build_closed_thin(
    source: &SketchProfile,
    segs: &[TaggedSeg],
    d_neg: f64,
    d_pos: f64,
    resolution: Resolution,
) -> Result<(SketchProfile, SketchPrismSelection), EvaluationFailure> {
    let min_area = resolution.weld * resolution.weld;
    let ccw = normalize_closed_ccw(segs, min_area)?;
    let out_roles = (ThinCurveRole::OuterOffset, ThinCurveRole::OuterCornerArc);
    let in_roles = (ThinCurveRole::InnerOffset, ThinCurveRole::InnerCornerArc);
    let outer = offset_oriented(&ccw, -d_pos, true, out_roles, resolution)?;
    let inner = offset_oriented(&ccw, -d_neg, false, in_roles, resolution)?;
    validate_annular_areas(&outer, &inner, min_area)?;
    emit_profile(source, &outer, &[inner])
}

fn normalize_closed_ccw(
    segs: &[TaggedSeg],
    min_area: f64,
) -> Result<Vec<TaggedSeg>, EvaluationFailure> {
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
    ccw: &[TaggedSeg],
    signed_dist: f64,
    want_ccw: bool,
    (offset_role, corner_role): (ThinCurveRole, ThinCurveRole),
    resolution: Resolution,
) -> Result<Vec<TaggedSeg>, EvaluationFailure> {
    let shifted = offset_chain(ccw, signed_dist, true, offset_role, corner_role, resolution)
        .map_err(input_err)?;
    Ok(ensure_orientation(shifted, want_ccw))
}

fn validate_annular_areas(
    outer: &[TaggedSeg],
    inner: &[TaggedSeg],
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
    segs: &[TaggedSeg],
    d_neg: f64,
    d_pos: f64,
    resolution: Resolution,
) -> Result<(SketchProfile, SketchPrismSelection), EvaluationFailure> {
    let pos = offset_open_side(segs, d_pos, true, resolution)?;
    let neg = offset_open_side(segs, d_neg, false, resolution)?;
    let ccw = ensure_orientation(close_open_wall(pos, neg), true);
    let min_area = resolution.weld * resolution.weld;
    if signed_area(&ccw) <= min_area {
        return Err(input_err(
            "thin feature open profile: expected non-degenerate walled area".into(),
        ));
    }
    emit_profile(source, &ccw, &[])
}

fn offset_open_side(
    segs: &[TaggedSeg],
    dist: f64,
    positive: bool,
    resolution: Resolution,
) -> Result<Vec<TaggedSeg>, EvaluationFailure> {
    let (offset_role, corner_role) = if positive {
        (
            ThinCurveRole::PositiveOffset,
            ThinCurveRole::PositiveCornerArc,
        )
    } else {
        (
            ThinCurveRole::NegativeOffset,
            ThinCurveRole::NegativeCornerArc,
        )
    };
    offset_chain(segs, dist, false, offset_role, corner_role, resolution).map_err(input_err)
}

fn close_open_wall(pos: Vec<TaggedSeg>, neg: Vec<TaggedSeg>) -> Vec<TaggedSeg> {
    let last_pos = &pos[pos.len() - 1];
    let (p_end, n_end) = (last_pos.seg.end(), neg[neg.len() - 1].seg.end());
    let end_cap = cap_seg(p_end, n_end, last_pos.parent, ThinCurveRole::EndCap);
    let start_cap = cap_seg(
        neg[0].seg.start(),
        pos[0].seg.start(),
        neg[0].parent,
        ThinCurveRole::StartCap,
    );
    let mut loop_segs = Vec::with_capacity(pos.len() + neg.len() + 2);
    loop_segs.extend(pos);
    loop_segs.push(end_cap);
    loop_segs.extend(reverse_chain(&neg));
    loop_segs.push(start_cap);
    loop_segs
}

fn cap_seg(
    start: [f64; 2],
    end: [f64; 2],
    parent: ProfileCurveId,
    role: ThinCurveRole,
) -> TaggedSeg {
    TaggedSeg {
        seg: Seg2D::Line { start, end },
        parent,
        role,
        sub_index: 0,
    }
}

fn ensure_orientation(segs: Vec<TaggedSeg>, want_ccw: bool) -> Vec<TaggedSeg> {
    let is_ccw = signed_area(&segs) >= 0.0;
    if is_ccw == want_ccw {
        segs
    } else {
        reverse_chain(&segs)
    }
}

fn input_err(message: String) -> EvaluationFailure {
    Phase::Input.refused(Kind::InvalidInput, Entity::Body, message)
}

type RevolveRegionsResult = Result<
    (
        Option<std::sync::Arc<super::intersecting::ResolvedRegionList>>,
        SketchPrismSelection,
    ),
    EvaluationFailure,
>;

/// Build canonical-XY regions for a revolve profile (thin or standard) (#4361).
pub(crate) fn resolve_canonical_revolve_regions(
    input: &crate::feature::sketch_revolve::ResolvedSketchRevolve<'_>,
    resolution: crate::kernel::PrismResolution,
) -> RevolveRegionsResult {
    if let Some(thin) = input.thin_feature {
        return resolve_thin_revolve_regions(input, thin, resolution);
    }
    let sketch = crate::history::ResolvedDocumentSketch {
        sketch: input.sketch.sketch,
        plane: crate::sketch::SketchPlane::xy(),
        verification: input.sketch.verification,
    };
    let policy = crate::kernel::PrismResolutionPolicy::Fixed(resolution);
    Ok((
        super::regions::resolved_region_list(sketch, policy)?,
        input.selection.clone(),
    ))
}

fn resolve_thin_revolve_regions(
    input: &crate::feature::sketch_revolve::ResolvedSketchRevolve<'_>,
    thin: ResolvedThinFeature,
    resolution: crate::kernel::PrismResolution,
) -> RevolveRegionsResult {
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

#[cfg(test)]
#[path = "thin_profile_tests.rs"]
mod tests;
