// SPDX-License-Identifier: GPL-2.0-only
//! G2 Smooth constraint resolution and residual evaluation for splines with splines, lines, or arcs.
use super::{
    Sketch2D, SketchEntityId, SketchError, SketchSplineKind,
    line_residual::unit_direction,
    residual::{PlanarEquation, point},
};
use control_end::ControlEnd;
use fit_end::FitEnd;
use oblikovati_api::types::{SPLINE_FIT_SMOOTH, SPLINE_FIT_SWEET};
use oblikovati_solve::{
    ad::{DualNumber, DualVector},
    residual::ResidualError,
};

mod approach;
mod control_end;
mod fit_end;
mod outward;

pub(super) use outward::outward_shape;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SmoothSplineSpacing {
    Chord,
    Centripetal,
    Uniform,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum SmoothCurveKind {
    Line {
        at_end: bool,
    },
    Arc {
        at_end: bool,
        counter_clockwise: bool,
    },
    Fit(FitEnd),
    Control(ControlEnd),
}

impl SmoothCurveKind {
    pub(super) fn width(self) -> usize {
        match self {
            Self::Line { .. } => 4,
            Self::Arc { .. } | Self::Control(_) => 6,
            Self::Fit(end) => end.width(),
        }
    }
}

/// Resolved junction endpoints `[end_of_first, end_of_second]` and whether each is at curve end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct SmoothJunction {
    pub endpoints: [SketchEntityId; 2],
    pub at_end: [bool; 2],
}

impl Sketch2D {
    /// Solve a newly added Smooth constraint while keeping the anchor curve (or spline outer ends + junction) stable.
    /// Example: `geometry.solve_preserving_smooth(&parameters, &anchors, curves, options)?`.
    pub fn solve_preserving_smooth(
        &self,
        parameters: &crate::parameter::ParameterCollection<u64>,
        anchors: &[super::SketchPoint2D],
        curves: [SketchEntityId; 2],
        options: oblikovati_solve::nonlinear::SolveOptions,
    ) -> Result<Option<Self>, SketchError> {
        let Some(junction) = self.smooth_junction(curves) else {
            return Ok(None);
        };
        let curve = self.smooth_anchor_ids(junction, curves);
        let solve = |ids: &[_]| {
            let held = self.merge_smooth_anchors(anchors, ids);
            self.solve_near_smooth(parameters, &held, curves, options)
        };
        // When one curve cannot stay, only the join stays, so that both can adapt without a drift.
        let kept = solve(&curve)?;
        kept.map_or_else(|| solve(&junction.endpoints), |found| Ok(Some(found)))
    }

    /// The solution near the drawn shape while the points `held` stay.
    fn solve_near_smooth(
        &self,
        parameters: &crate::parameter::ParameterCollection<u64>,
        held: &[super::SketchPoint2D],
        curves: [SketchEntityId; 2],
        options: oblikovati_solve::nonlinear::SolveOptions,
    ) -> Result<Option<Self>, SketchError> {
        let near = self.approach_smooth(parameters, held, curves, options)?;
        near.try_solve_anchored(parameters, held, options)
    }

    fn smooth_anchor_ids(
        &self,
        junction: SmoothJunction,
        curves: [SketchEntityId; 2],
    ) -> Vec<SketchEntityId> {
        let mut temp_ids = junction.endpoints.to_vec();
        if let Some(curve_ids) = self
            .dominant_curve_point_ids(curves[0])
            .or_else(|| self.dominant_curve_point_ids(curves[1]))
            .or_else(|| self.dominant_spline_point_ids(curves))
        {
            temp_ids.extend(curve_ids);
        }
        temp_ids
    }

    fn dominant_spline_point_ids(
        &self,
        curves: [SketchEntityId; 2],
    ) -> Option<Vec<SketchEntityId>> {
        let (Ok(sa), Ok(sb)) = (self.spline(curves[0]), self.spline(curves[1])) else {
            return None;
        };
        let anchor = if spline_chord_length(self, sa) >= spline_chord_length(self, sb) {
            sa
        } else {
            sb
        };
        Some(anchor.points().to_vec())
    }

    fn dominant_curve_point_ids(&self, id: SketchEntityId) -> Option<Vec<SketchEntityId>> {
        if let Ok(line) = self.line(id) {
            return Some(line.endpoints.to_vec());
        }
        if let Ok(arc) = self.arc(id) {
            return Some(vec![arc.center, arc.start, arc.end]);
        }
        None
    }

    fn merge_smooth_anchors(
        &self,
        base: &[super::SketchPoint2D],
        ids: &[SketchEntityId],
    ) -> Vec<super::SketchPoint2D> {
        let mut combined = base.to_vec();
        for &id in ids {
            if !combined.iter().any(|p| p.id == id)
                && let Ok(pt) = self.point(id)
            {
                combined.push(*pt);
            }
        }
        combined
    }

    fn try_solve_anchored(
        &self,
        parameters: &crate::parameter::ParameterCollection<u64>,
        anchors: &[super::SketchPoint2D],
        options: oblikovati_solve::nonlinear::SolveOptions,
    ) -> Result<Option<Self>, SketchError> {
        let outcome = self.solve_with_grounded_points(parameters, anchors, options, || false)?;
        let converged = outcome.numerical().termination
            == oblikovati_solve::nonlinear::SolveTermination::Converged;
        Ok(converged.then(|| outcome.into_candidate()))
    }

    /// Resolve the shared or coincident endpoint junction between two Smooth-eligible curves.
    /// Example: `let junction = sketch.smooth_junction([spline_a, spline_b]);`.
    pub fn smooth_junction(&self, curves: [SketchEntityId; 2]) -> Option<SmoothJunction> {
        if curves[0] == curves[1]
            || (self.spline(curves[0]).is_err() && self.spline(curves[1]).is_err())
        {
            return None;
        }
        let ends_a = curve_endpoints(self, curves[0])?;
        let ends_b = curve_endpoints(self, curves[1])?;
        find_coincident_junction(self, ends_a, ends_b)
    }
}

fn find_coincident_junction(
    sketch: &Sketch2D,
    ends_a: [SketchEntityId; 2],
    ends_b: [SketchEntityId; 2],
) -> Option<SmoothJunction> {
    for (i, &ea) in ends_a.iter().enumerate() {
        for (j, &eb) in ends_b.iter().enumerate() {
            if ea == eb || points_coincident(sketch, ea, eb) {
                return Some(SmoothJunction {
                    endpoints: [ea, eb],
                    at_end: [i == 1, j == 1],
                });
            }
        }
    }
    None
}

fn spline_chord_length(sketch: &Sketch2D, spline: &super::SketchSpline2D) -> f64 {
    spline
        .points()
        .windows(2)
        .filter_map(|pair| {
            let a = sketch.point(pair[0]).ok()?.position;
            let b = sketch.point(pair[1]).ok()?.position;
            Some((b[0] - a[0]).hypot(b[1] - a[1]))
        })
        .sum()
}

pub(super) fn curve_endpoints(
    sketch: &Sketch2D,
    id: SketchEntityId,
) -> Option<[SketchEntityId; 2]> {
    if let Ok(line) = sketch.line(id) {
        return Some(line.endpoints);
    }
    if let Ok(arc) = sketch.arc(id) {
        return Some([arc.start, arc.end]);
    }
    if let Ok(spline) = sketch.spline(id)
        && !spline.closed()
        && spline.points().len() >= 3
    {
        let pts = spline.points();
        return Some([pts[0], pts[pts.len() - 1]]);
    }
    None
}

fn points_coincident(sketch: &Sketch2D, a: SketchEntityId, b: SketchEntityId) -> bool {
    if sketch.points_coincident(a, b).unwrap_or(false) {
        return true;
    }
    let (Ok(pa), Ok(pb)) = (sketch.point(a), sketch.point(b)) else {
        return false;
    };
    (pa.position[0] - pb.position[0]).hypot(pa.position[1] - pb.position[1])
        <= crate::tolerances::GEOMETRIC_COINCIDENCE_TOL
}

pub(super) fn smooth_points(
    sketch: &Sketch2D,
    curves: [SketchEntityId; 2],
) -> Result<Vec<SketchEntityId>, SketchError> {
    let junction = sketch.smooth_junction(curves).ok_or_else(|| {
        SketchError::Definition(format!(
            "smooth curves {curves:?}: expected two distinct adjacent curves including an open spline"
        ))
    })?;
    let mut points = curve_points(sketch, curves[0], junction.at_end[0])?;
    points.extend(curve_points(sketch, curves[1], junction.at_end[1])?);
    Ok(points)
}

fn curve_points(
    sketch: &Sketch2D,
    id: SketchEntityId,
    at_end: bool,
) -> Result<Vec<SketchEntityId>, SketchError> {
    if let Ok(line) = sketch.line(id) {
        return Ok(line.endpoints.to_vec());
    }
    if let Ok(arc) = sketch.arc(id) {
        return Ok(vec![arc.center, arc.start, arc.end]);
    }
    spline_end_points(sketch, id, at_end)
}

fn spline_end_points(
    sketch: &Sketch2D,
    id: SketchEntityId,
    at_end: bool,
) -> Result<Vec<SketchEntityId>, SketchError> {
    let spline = sketch.spline(id)?;
    let pts = spline.points();
    if spline.closed() || pts.len() < 3 {
        return Err(SketchError::Definition(format!(
            "smooth spline {id:?}: expected an open spline with at least 3 fit points"
        )));
    }
    // Each fit point changes the end of its curve; a control vertex changes only the near spans.
    let shown = match (spline.kind(), at_end) {
        (SketchSplineKind::Fit { .. }, _) => pts,
        (SketchSplineKind::Control, true) => &pts[pts.len() - 3..],
        (SketchSplineKind::Control, false) => &pts[..3],
    };
    Ok(shown.to_vec())
}

pub(super) fn equation_for(
    sketch: &Sketch2D,
    curves: [SketchEntityId; 2],
) -> Result<PlanarEquation, SketchError> {
    let junction = sketch.smooth_junction(curves).ok_or_else(|| {
        SketchError::Definition(format!(
            "smooth curves {curves:?}: expected two distinct adjacent curves including an open spline"
        ))
    })?;
    let kinds = [
        curve_kind(sketch, curves[0], junction.at_end[0])?,
        curve_kind(sketch, curves[1], junction.at_end[1])?,
    ];
    Ok(PlanarEquation::Smooth {
        kinds,
        include_curvature: !is_line_with_three_point_spline(sketch, curves),
        gap: [0.0; 2],
    })
}

fn is_line_with_three_point_spline(sketch: &Sketch2D, curves: [SketchEntityId; 2]) -> bool {
    let is_3pt = |id| sketch.spline(id).is_ok_and(|s| s.points().len() == 3);
    (sketch.line(curves[0]).is_ok() && is_3pt(curves[1]))
        || (sketch.line(curves[1]).is_ok() && is_3pt(curves[0]))
}

fn curve_kind(
    sketch: &Sketch2D,
    id: SketchEntityId,
    at_end: bool,
) -> Result<SmoothCurveKind, SketchError> {
    if sketch.line(id).is_ok() {
        return Ok(SmoothCurveKind::Line { at_end });
    }
    if let Ok(arc) = sketch.arc(id) {
        return Ok(SmoothCurveKind::Arc {
            at_end,
            counter_clockwise: arc.counter_clockwise,
        });
    }
    Ok(spline_end_kind(sketch.spline(id)?, at_end))
}

fn spline_end_kind(spline: &super::SketchSpline2D, at_end: bool) -> SmoothCurveKind {
    if spline.kind() == SketchSplineKind::Control {
        return SmoothCurveKind::Control(ControlEnd::of_polygon(spline.points().len(), at_end));
    }
    SmoothCurveKind::Fit(FitEnd {
        at_end,
        points: spline.points().len(),
        spacing: spline_spacing(spline.kind()),
    })
}

fn spline_spacing(kind: SketchSplineKind) -> SmoothSplineSpacing {
    match kind {
        SketchSplineKind::Fit {
            method: SPLINE_FIT_SMOOTH,
        } => SmoothSplineSpacing::Centripetal,
        SketchSplineKind::Fit {
            method: SPLINE_FIT_SWEET,
        } => SmoothSplineSpacing::Uniform,
        SketchSplineKind::Control | SketchSplineKind::Fit { .. } => SmoothSplineSpacing::Chord,
    }
}

pub(super) fn smooth_residual(
    variables: &[DualNumber],
    kinds: [SmoothCurveKind; 2],
    include_curvature: bool,
    gap: [f64; 2],
) -> Result<Vec<DualNumber>, ResidualError> {
    let split = kinds[0].width();
    let (t0, k0) = curve_kinematics(&variables[..split], kinds[0], true)?;
    let (t1, k1) = curve_kinematics(&variables[split..], kinds[1], false)?;
    let angle = t0.cross(&t1)?.atan2(&t0.dot(&t1)?)?.shifted(-gap[0])?;
    if !include_curvature {
        return Ok(vec![angle]);
    }
    let curvature_diff = k0.minus(&k1)?.shifted(-gap[1])?;
    Ok(vec![angle, curvature_diff])
}

fn curve_kinematics(
    vars: &[DualNumber],
    kind: SmoothCurveKind,
    arriving: bool,
) -> Result<(DualVector<2>, DualNumber), ResidualError> {
    match kind {
        SmoothCurveKind::Line { at_end } => line_kinematics(vars, at_end, arriving),
        SmoothCurveKind::Arc {
            at_end,
            counter_clockwise,
        } => arc_kinematics(vars, at_end, counter_clockwise, arriving),
        SmoothCurveKind::Fit(end) => end.kinematics(vars, arriving),
        SmoothCurveKind::Control(end) => end.kinematics(vars, arriving),
    }
}

fn line_kinematics(
    vars: &[DualNumber],
    at_end: bool,
    arriving: bool,
) -> Result<(DualVector<2>, DualNumber), ResidualError> {
    let p0 = point(vars, 0)?;
    let p1 = point(vars, 2)?;
    let dir = if at_end == arriving {
        p1.minus(&p0)?
    } else {
        p0.minus(&p1)?
    };
    Ok((unit_direction(&dir)?, DualNumber::constant(0.0)?))
}

fn arc_kinematics(
    vars: &[DualNumber],
    at_end: bool,
    counter_clockwise: bool,
    arriving: bool,
) -> Result<(DualVector<2>, DualNumber), ResidualError> {
    let radial = point(vars, if at_end { 4 } else { 2 })?.minus(&point(vars, 0)?)?;
    let radius = radial.length()?;
    let ur = unit_direction(&radial)?;
    let [ux, uy] = ur.components();
    let (tx, ty, sign) = if counter_clockwise {
        (uy.negated()?, ux.clone(), 1.0)
    } else {
        (uy.clone(), ux.negated()?, -1.0)
    };
    let k_nat = DualNumber::constant(sign)?.quotient(&radius)?;
    orient_kinematics(DualVector::new([tx, ty])?, k_nat, at_end == arriving)
}

fn orient_kinematics(
    t_nat: DualVector<2>,
    k_nat: DualNumber,
    aligned: bool,
) -> Result<(DualVector<2>, DualNumber), ResidualError> {
    if aligned {
        Ok((t_nat, k_nat))
    } else {
        Ok((t_nat.scaled(-1.0)?, k_nat.negated()?))
    }
}

#[cfg(test)]
#[path = "smooth_tests.rs"]
mod tests;
