// SPDX-License-Identifier: GPL-2.0-only
//! The checks of a free curve (#4405).

use super::{
    comb_stations::comb_pieces,
    model_check::{ModelCheck, inner_knots},
    model_check_breaks::{Found, curve_breaks, largest_breaks},
    model_check_fields::PLANE_FACTOR,
    model_check_panel::Check,
};
use crate::{
    feature::non_parametric_base::BsplineCurveModel,
    kernel::{
        body_queries::{
            edge_length::length_to,
            locator_geometry::edge_place,
            span_sizes::{curve_form, curve_spans},
        },
        curve_projection::space_curve,
    },
    surfacing::curve_tools::best_fit_plane,
    vec3::{dot, norm, sub},
};
use martensite_tkbrep::topods::Shape;

/// The places where the check measures the curvature of a curve, and two more at each knot.
const CURVATURE_PLACES: usize = 400;

impl ModelCheck<'_> {
    pub(super) fn curve_defects(&self, edge: &Shape) -> Result<Vec<Found>, String> {
        let form = curve_form(edge)?;
        let mut found = self.curve_size_defects(edge, &form)?;
        found.extend(self.curve_knot_defects(edge, &form)?);
        if Check::TangentBreaks.is_on(self.options) {
            let breaks = curve_breaks(edge)?;
            found.extend(largest_breaks(&breaks, self.limits, self.units));
        }
        if Check::TinySpans.is_on(self.options) {
            let inner = inner_knots(&form.knots).into_iter().map(|it| it.0);
            found.extend(self.tiny_span(curve_spans(edge, inner)?.into_iter()));
        }
        if Check::SmallRadius.is_on(self.options) {
            found.extend(self.small_curve_radius(edge)?);
        }
        if Check::Planar.is_on(self.options) {
            found.extend(self.out_of_plane(&form)?);
        }
        Ok(found)
    }

    fn curve_knot_defects(
        &self,
        edge: &Shape,
        form: &BsplineCurveModel,
    ) -> Result<Vec<Found>, String> {
        let found = self.knot_defects(&form.knots).into_iter();
        let place = |part| edge_place(edge, part);
        let found = found.map(|(problem, limit, part)| Ok((problem, limit, place(part)?)));
        found.collect()
    }

    /// The problems of the full curve, which have its middle as their place.
    fn curve_size_defects(
        &self,
        edge: &Shape,
        form: &BsplineCurveModel,
    ) -> Result<Vec<Found>, String> {
        let middle = edge_place(edge, 0.5)?;
        let length = Check::ShortEdges
            .is_on(self.options)
            .then(|| length_to(edge, 1.0));
        let length = length.transpose()?.map(|length| (length, middle));
        let mut found = self.short_edges(length.into_iter());
        found.extend(self.kind_defects((form.weights.is_some(), form.periodic), middle));
        let spans = inner_knots(&form.knots).len() + 1;
        found.extend(self.over(Check::Degree, f64::from(form.degree), middle));
        found.extend(self.over(Check::Spans, spans as f64, middle));
        Ok(found)
    }

    fn small_curve_radius(&self, edge: &Shape) -> Result<Option<Found>, String> {
        let pieces = comb_pieces(&space_curve(edge)?, [0.0, 1.0], CURVATURE_PLACES)?;
        let places = pieces.iter().flatten();
        let sizes = places.map(|it| (norm(it.curvature), it.at));
        let largest = sizes.max_by(|a, b| a.0.total_cmp(&b.0));
        Ok(largest.and_then(|it| self.small_radius(it)))
    }

    /// The control point that is farthest from the best plane. Three points are always in a plane.
    fn out_of_plane(&self, form: &BsplineCurveModel) -> Result<Option<Found>, String> {
        let points: Vec<_> = form.poles.iter().map(|it| [it.x, it.y, it.z]).collect();
        if points.len() < 4 {
            return Ok(None);
        }
        let (center, normal) = best_fit_plane(&points)?;
        let far = points
            .iter()
            .map(|at| (dot(sub(*at, center), normal).abs(), *at));
        let farthest = far.max_by(|a, b| a.0.total_cmp(&b.0));
        let limit = PLANE_FACTOR.of(self.options) * self.limits[0];
        let found = farthest.filter(|(distance, _)| *distance > limit);
        Ok(found.map(|(distance, at)| {
            (
                format!("Not Planar {}", self.length(distance)),
                self.length(limit),
                at,
            )
        }))
    }
}
