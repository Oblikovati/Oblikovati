// SPDX-License-Identifier: GPL-2.0-only
use super::{ResolvedSketchCurve, SketchCurveFailure, shape};
use crate::kernel::planar_curve::{
    PlanarCurveDefinition, PlanarGeometry, PlanarSplineDefinition, construct,
};
use crate::sketch::{
    OwnedSketchGeometry, SketchEntityId, SketchEquationCurve2D, SketchOffsetSpline2D,
    SketchReadIndex, SketchSpline2D, SketchSplineHandle2D, SketchSplineHandleMode,
    SketchSplineKind,
};
use martensite_tkgeomalgo::sketch_spline::{
    SketchFitSpacing, SketchHandleOptionsV1, SketchSplineHandle, SketchSplineIntent,
    SketchSplineOptionsV1, SketchSplineReport, build_handled_spline, build_unhandled_spline,
};
use martensite_tkmath::gp::Point2;
/// Measured checks and policy for one owned parent construction.
/// Example: inspect `curve.spline_construction.as_ref()?.fit_residual` after resolution.
#[derive(Clone, Debug, PartialEq)]
pub struct SketchSplineConstructionReport {
    /// The authored parent, also when the resolved entity is a derived offset.
    pub source: SketchEntityId,
    /// Native interpolation parameters in authored point order.
    pub stations: Vec<f64>,
    /// Measured maximum fit error; absent for a control spline.
    pub fit_residual: Option<f64>,
    /// Measured seam position and derivative errors; absent for an open spline.
    pub seam_residuals: Option<[f64; 3]>,
    /// Minimum accepted collocation pivot in the constructor's own units.
    pub minimum_pivot: f64,
    /// Maximum accepted fit error, separate from display deflection.
    pub maximum_fit_residual: f64,
    /// Maximum accepted closed-seam position and derivative errors.
    pub maximum_seam_residuals: [f64; 3],
}
pub(super) fn resolve(
    index: &SketchReadIndex<'_>,
    spline: &SketchSpline2D,
    limit: f64,
) -> Result<ResolvedSketchCurve, SketchCurveFailure> {
    let entity = spline.id();
    let (definition, report) = native_definition(index, spline)?;
    let mut result = resolved_report(entity, definition, report)?;
    if spline.tension() > 0 {
        let points = effective_points(spline, &native_points(index, spline)?);
        apply_tension(&mut result.definition, &points, spline.tension());
    }
    if let Some(ends) = authored_ends(spline) {
        let positions = [shape::point(index, ends[0])?, shape::point(index, ends[1])?];
        result.endpoint_residuals = Some(shape::endpoints::measure(
            &result,
            [0., 1.],
            positions,
            limit,
        )?);
    }
    Ok(result)
}
fn native_definition(
    index: &SketchReadIndex<'_>,
    spline: &SketchSpline2D,
) -> Result<
    (
        martensite_tkgeomalgo::sketch_spline::SketchSplineDefinition,
        SketchSplineReport,
    ),
    SketchCurveFailure,
> {
    let raw_points = native_points(index, spline)?;
    let points = effective_points(spline, &raw_points);
    let handles = native_handles(index, spline, &points)?;
    if handles.is_empty() {
        return natural_definition(spline, &points);
    }
    let entity = spline.id();
    let report = build_handled_spline(
        &points,
        fit_spacing(spline)?,
        spline.closed(),
        &handles,
        SketchHandleOptionsV1::default(),
    )
    .map_err(|cause| SketchCurveFailure::curve(entity, cause.into()))?;
    Ok((report.definition, report.natural))
}
fn effective_points(spline: &SketchSpline2D, points: &[Point2]) -> Vec<Point2> {
    if spline.closed() && points.len() >= 3 {
        let first = points[0];
        let last = points[points.len() - 1];
        if (first.x() - last.x()).hypot(first.y() - last.y()) <= crate::tolerances::DIRECTION_TOL {
            return points[..points.len() - 1].to_vec();
        }
    }
    points.to_vec()
}
fn apply_tension(definition: &mut PlanarCurveDefinition, points: &[Point2], tension: u8) {
    let PlanarGeometry::Spline(ref mut spline_def) = definition.geometry else {
        return;
    };
    let pole_count = spline_def.poles.len();
    if pole_count < 3 || points.len() < 2 {
        return;
    }
    let alpha = (f64::from(tension.min(100)) / 100.0) * 0.65;
    let centroid = [
        points.iter().map(Point2::x).sum::<f64>() / points.len() as f64,
        points.iter().map(Point2::y).sum::<f64>() / points.len() as f64,
    ];
    // Preserve poles that determine the curve endpoints/seam so endpoint residuals stay zero.
    let degree = usize::try_from(spline_def.degree).unwrap_or(0);
    let clamped_start = spline_def.multiplicities.first().copied().unwrap_or(0) > spline_def.degree;
    let clamped_end = spline_def.multiplicities.last().copied().unwrap_or(0) > spline_def.degree;
    let start = if clamped_start { 1 } else { degree };
    let end = if clamped_end {
        pole_count.saturating_sub(1)
    } else {
        pole_count.saturating_sub(degree)
    };
    let interior = end.saturating_sub(start);
    for pole in spline_def.poles.iter_mut().skip(start).take(interior) {
        // Pull interior poles inward toward the chord polygon centroid proportionally to tension.
        *pole = [
            pole[0] + (centroid[0] - pole[0]) * alpha,
            pole[1] + (centroid[1] - pole[1]) * alpha,
        ];
    }
}
fn natural_definition(
    spline: &SketchSpline2D,
    points: &[Point2],
) -> Result<
    (
        martensite_tkgeomalgo::sketch_spline::SketchSplineDefinition,
        SketchSplineReport,
    ),
    SketchCurveFailure,
> {
    let entity = spline.id();
    let report = build_unhandled_spline(
        points,
        intent(spline)?,
        spline.closed(),
        SketchSplineOptionsV1::default(),
    )
    .map_err(|cause| SketchCurveFailure::curve(entity, cause.into()))?;
    Ok((report.definition.clone(), report))
}
fn native_handles(
    index: &SketchReadIndex<'_>,
    spline: &SketchSpline2D,
    points: &[Point2],
) -> Result<Vec<SketchSplineHandle>, SketchCurveFailure> {
    index
        .spline_handles(spline.id())
        .map_err(|cause| SketchCurveFailure::model(spline.id(), cause))?
        .into_iter()
        .filter(|handle| handle.fit_index() < points.len())
        .map(|handle| native_handle(index, handle, points))
        .collect()
}
fn native_handle(
    index: &SketchReadIndex<'_>,
    handle: SketchSplineHandle2D,
    points: &[Point2],
) -> Result<SketchSplineHandle, SketchCurveFailure> {
    let raw = shape::point(index, handle.end())?;
    let end = if handle.mode() == SketchSplineHandleMode::Flat {
        let fit = points[handle.fit_index()];
        // Zero curvature / flat handle shortens the tangent influence so the curve visibly flattens.
        let scale = 0.08;
        Point2::new(
            fit.x() + (raw[0] - fit.x()) * scale,
            fit.y() + (raw[1] - fit.y()) * scale,
        )
    } else {
        Point2::new(raw[0], raw[1])
    };
    Ok(SketchSplineHandle {
        fit_index: handle.fit_index(),
        end,
    })
}
fn native_points(
    index: &SketchReadIndex<'_>,
    spline: &SketchSpline2D,
) -> Result<Vec<Point2>, SketchCurveFailure> {
    spline
        .points()
        .iter()
        .map(|&id| shape::point(index, id).map(|[x, y]| Point2::new(x, y)))
        .collect()
}
fn authored_ends(spline: &SketchSpline2D) -> Option<[SketchEntityId; 2]> {
    if spline.closed() && spline.kind() == SketchSplineKind::Control {
        return None;
    }
    let first = *spline.points().first()?;
    let last = if spline.closed() {
        first
    } else {
        *spline.points().last()?
    };
    Some([first, last])
}
fn resolved_report(
    entity: SketchEntityId,
    definition: martensite_tkgeomalgo::sketch_spline::SketchSplineDefinition,
    report: SketchSplineReport,
) -> Result<ResolvedSketchCurve, SketchCurveFailure> {
    let definition = owned_definition(&definition)
        .map_err(|cause| SketchCurveFailure::curve(entity, cause.into()))?;
    Ok(ResolvedSketchCurve {
        entity,
        definition: PlanarCurveDefinition {
            geometry: PlanarGeometry::Spline(definition),
            bounds: None,
            left_offset: 0.,
        },
        endpoint_residuals: None,
        spline_construction: Some(construction_report(entity, report)),
    })
}
fn intent(spline: &SketchSpline2D) -> Result<SketchSplineIntent, SketchCurveFailure> {
    let kind = spline.kind();
    if kind == SketchSplineKind::Control {
        return Ok(SketchSplineIntent::Control);
    }
    let spacing = super::natural_tangent::fit_spacing(kind).ok_or_else(|| {
        SketchCurveFailure::input(
            spline.id(),
            format!("spline kind {kind:?}: expected control or a released fit method"),
        )
    })?;
    Ok(SketchSplineIntent::Fit(spacing))
}
fn fit_spacing(spline: &SketchSpline2D) -> Result<SketchFitSpacing, SketchCurveFailure> {
    match intent(spline)? {
        SketchSplineIntent::Fit(spacing) => Ok(spacing),
        SketchSplineIntent::Control => Err(SketchCurveFailure::input(
            spline.id(),
            "active spline handles: expected a fit spline".to_owned(),
        )),
    }
}
fn owned_definition(
    definition: &martensite_tkgeomalgo::sketch_spline::SketchSplineDefinition,
) -> Result<PlanarSplineDefinition, martensite_tkernel::standard::Failure> {
    let curve = definition.curve()?;
    Ok(PlanarSplineDefinition {
        poles: definition
            .poles()
            .iter()
            .map(|point| [point.x(), point.y()])
            .collect(),
        weights: None,
        knots: curve.knots().as_slice().to_vec(),
        multiplicities: curve.multiplicities().as_slice().to_vec(),
        degree: definition.degree(),
        // The released recipe represents closure with wrapped poles, not a periodic flag.
        periodic: false,
    })
}
fn construction_report(
    source: SketchEntityId,
    report: SketchSplineReport,
) -> SketchSplineConstructionReport {
    SketchSplineConstructionReport {
        source,
        stations: report.stations,
        fit_residual: report.fit_residual,
        seam_residuals: report.seam_residuals,
        minimum_pivot: report.options.minimum_pivot,
        maximum_fit_residual: report.options.maximum_fit_residual,
        maximum_seam_residuals: report.options.maximum_seam_residuals,
    }
}
pub(super) fn offset(
    index: &SketchReadIndex<'_>,
    offset: SketchOffsetSpline2D,
    limit: f64,
) -> Result<ResolvedSketchCurve, SketchCurveFailure> {
    let parent = offset_parent(index, offset)?;
    let mut result = resolve(index, parent, limit)?;
    result.entity = offset.id();
    result.endpoint_residuals = None;
    result.definition.left_offset = offset.distance();
    construct::build_curve(&result.definition)
        .map_err(|cause| SketchCurveFailure::curve(result.entity, cause))?;
    Ok(result)
}

pub(super) fn resolve_equation_curve(
    curve: &SketchEquationCurve2D,
) -> Result<ResolvedSketchCurve, SketchCurveFailure> {
    let entity = curve.id;
    let mut pts: Vec<Point2> = Vec::with_capacity(curve.samples.len());
    for &[x, y] in &curve.samples {
        let p = Point2::new(x, y);
        if pts.last().is_none_or(|prev| {
            (prev.x() - x).hypot(prev.y() - y) > crate::tolerances::CONFUSION_TOL
        }) {
            pts.push(p);
        }
    }
    let closed = curve.is_closed() && pts.len() >= 4;
    if closed
        && let (Some(first), Some(last)) = (pts.first(), pts.last())
        && (first.x() - last.x()).hypot(first.y() - last.y())
            <= crate::tolerances::COARSE_SOLVER_TOL
    {
        pts.pop();
    }
    if pts.len() < 2 {
        return Err(SketchCurveFailure::input(
            entity,
            "equation curve samples: expected at least two distinct points".into(),
        ));
    }
    let spacing = super::natural_tangent::fit_spacing(SketchSplineKind::Fit {
        method: oblikovati_api::types::SPLINE_FIT_CHORD,
    })
    .ok_or_else(|| {
        SketchCurveFailure::input(entity, "equation curve: unsupported fit spacing".into())
    })?;
    let report = build_unhandled_spline(
        &pts,
        SketchSplineIntent::Fit(spacing),
        closed,
        SketchSplineOptionsV1::default(),
    )
    .map_err(|cause| SketchCurveFailure::curve(entity, cause.into()))?;
    resolved_report(entity, report.definition.clone(), report)
}

fn offset_parent<'a>(
    index: &SketchReadIndex<'a>,
    offset: SketchOffsetSpline2D,
) -> Result<&'a SketchSpline2D, SketchCurveFailure> {
    let parent = index
        .entity(offset.parent())
        .map_err(|cause| SketchCurveFailure::model(offset.id(), cause))?;
    let OwnedSketchGeometry::Spline(parent) = parent else {
        return Err(SketchCurveFailure::input(
            offset.id(),
            format!(
                "offset parent {:?}: expected an owned spline",
                offset.parent()
            ),
        ));
    };
    Ok(parent)
}
#[cfg(test)]
#[path = "spline_tests.rs"]
mod tests;
