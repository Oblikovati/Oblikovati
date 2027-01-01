// SPDX-License-Identifier: GPL-2.0-only
//! Check Model: the problems of the surfaces and the curves that would stop a data transfer (#4405).

use super::{
    LocatorOptions,
    document::refused,
    model_check_breaks::{Found, largest_breaks, surface_breaks},
    model_check_fields::{REPORT, check_limits},
    model_check_objects::CheckedObject,
    model_check_panel::Check,
    number_field::{INDISTINCT_KNOTS, MOST_DEGREE, MOST_SPANS, SHORT_EDGE},
    pick::amount_text,
};
use crate::{
    PartDocument,
    eval::EvaluatedPart,
    feature::non_parametric_base::BsplineSurfaceModel,
    kernel::body_queries::{
        face_region::FaceRegion,
        transfer_form::{edge_lengths, transfer_form},
    },
};
use martensite_tkbrep::topods::Shape;
use oblikovati_command_core::PanelValue;
use oblikovati_foundation::{Dimension, DomainError, UnitsOfMeasure};

type Vec3 = [f64; 3];

/// One problem that Check Model found.
#[derive(Clone, Debug, PartialEq)]
pub struct ModelDefect {
    /// The name of the feature that has the surface.
    pub object: String,
    /// The type of the problem and its value, such as "Short Edge 0.05 mm".
    pub problem: String,
    /// The value that a surface without the problem has.
    pub limit: String,
    /// The place of the problem in cm.
    pub at: Vec3,
    /// The surface as the selection names it, such as `face:<key>`.
    pub surface: String,
}

/// The checks that the user chose.
pub(super) struct ModelCheck<'a> {
    pub(super) options: &'a LocatorOptions,
    pub(super) units: &'a UnitsOfMeasure,
    /// The tolerances of the position in cm, of the tangent in radians, and of the curvature.
    pub(super) limits: [f64; 3],
}

/// The knots inside the range with their multiplicities, as parts (0 to 1) of the range.
pub(super) fn inner_knots(expanded: &[f64]) -> Vec<(f64, usize)> {
    let (Some(first), Some(last)) = (expanded.first(), expanded.last()) else {
        return Vec::new();
    };
    let groups = expanded.chunk_by(|a, b| a == b);
    let inside = groups.filter(|group| group[0] > *first && group[0] < *last);
    let part = |group: &[f64]| ((group[0] - first) / (last - first), group.len());
    inside.map(part).collect()
}

/// The smallest distance between two different knots of `expanded`, and the part where it is.
fn nearest_knots(expanded: &[f64]) -> Option<(f64, f64)> {
    let (first, last) = (expanded.first()?, expanded.last()?);
    let steps = expanded.array_windows().filter(|[a, b]| a != b);
    let steps = steps.map(|[a, b]| (b - a, (a - first) / (last - first)));
    steps.min_by(|a, b| a.0.total_cmp(&b.0))
}

impl<'a> ModelCheck<'a> {
    pub(super) fn new(options: &'a LocatorOptions, units: &'a UnitsOfMeasure) -> Self {
        Self {
            options,
            units,
            limits: check_limits(options),
        }
    }

    fn object_defects(&self, object: &CheckedObject) -> Result<Vec<ModelDefect>, String> {
        let found = match object.is_curve {
            true => self.curve_defects(&object.shape),
            false => self.defects(&object.shape),
        };
        let found = found.map_err(|cause| format!("{}: {cause}", object.name))?;
        Ok(found.into_iter().map(|it| object.defect(it)).collect())
    }

    /// The problems of each object, then the ones between two objects. The report "All" also has a
    /// row for each object without a problem.
    fn report(&self, objects: &[CheckedObject]) -> Result<Vec<ModelDefect>, String> {
        let found = objects.iter().map(|it| self.object_defects(it));
        let mut found = found.collect::<Result<Vec<_>, _>>()?.concat();
        found.extend(self.pair_defects(objects)?);
        if REPORT.of(self.options) == 1 {
            let is_bad = |it: &&CheckedObject| found.iter().any(|bad| bad.surface == it.tag);
            let good = objects.iter().filter(|it| !is_bad(it));
            let good = good.map(|it| Ok(it.defect(("OK".into(), String::new(), it.middle()?))));
            let good = good.collect::<Result<Vec<_>, String>>()?;
            found.extend(good);
        }
        Ok(found)
    }

    pub(super) fn length(&self, value: f64) -> String {
        amount_text(value, Dimension::Length, self.units)
    }

    fn defects(&self, face: &Shape) -> Result<Vec<Found>, String> {
        let mut found = match Check::ShortEdges.is_on(self.options) {
            true => self.short_edges(edge_lengths(face)?.into_iter()),
            false => Vec::new(),
        };
        found.extend(self.spline_defects(face)?);
        if Check::TangentBreaks.is_on(self.options) {
            let breaks = surface_breaks(face)?;
            found.extend(largest_breaks(&breaks, self.limits, self.units));
        }
        found.extend(self.shape_defects(face)?);
        Ok(found)
    }

    /// The problems of the edges with these lengths and middles.
    pub(super) fn short_edges(&self, edges: impl Iterator<Item = (f64, Vec3)>) -> Vec<Found> {
        let least = SHORT_EDGE.of(self.options);
        let defect = |(size, at): (f64, Vec3)| {
            let problem = match size == 0.0 {
                true => "Zero Length Edge".to_owned(),
                false => format!("Short Edge {}", self.length(size)),
            };
            (problem, self.length(least), at)
        };
        edges
            .filter(|(size, _)| *size < least)
            .map(defect)
            .collect()
    }

    /// The problems of the spline that the transfer writes, with one row for each type.
    fn spline_defects(&self, face: &Shape) -> Result<Vec<Found>, String> {
        let form = transfer_form(face)?;
        let region = FaceRegion::new(face)?;
        let place = |parts: [f64; 2]| region.place(region.at_parts(parts));
        let mut found = self.size_defects(&form, place([0.5; 2])?);
        for (axis, knots) in [&form.knots_u, &form.knots_v].into_iter().enumerate() {
            for (problem, limit, part) in self.knot_defects(knots) {
                let parts = if axis == 0 { [part, 0.5] } else { [0.5, part] };
                found.push((problem, limit, place(parts)?));
            }
        }
        Ok(found)
    }

    /// The problems of the full surface, which have its middle as their place.
    fn size_defects(&self, form: &BsplineSurfaceModel, middle: Vec3) -> Vec<Found> {
        let degree = form.degree_u.max(form.degree_v);
        let spans = [&form.knots_u, &form.knots_v].map(|it| inner_knots(it).len() + 1);
        let spans = spans[0].max(spans[1]);
        let is_periodic = form.periodic_u || form.periodic_v;
        let mut found = self.kind_defects((form.weights.is_some(), is_periodic), middle);
        found.extend(self.over(Check::Degree, f64::from(degree), middle));
        found.extend(self.over(Check::Spans, spans as f64, middle));
        found
    }

    pub(super) fn kind_defects(
        &self,
        (is_rational, is_periodic): (bool, bool),
        at: Vec3,
    ) -> Vec<Found> {
        let kinds = [
            (Check::Rationals, is_rational, "Rational", "not rational"),
            (Check::Periodics, is_periodic, "Periodic", "not periodic"),
        ];
        let found = kinds
            .into_iter()
            .filter(|(check, is_bad, ..)| *is_bad && check.is_on(self.options));
        found
            .map(|(_, _, problem, limit)| (problem.to_owned(), limit.to_owned(), at))
            .collect()
    }

    /// The problem of a number that is larger than its limit.
    pub(super) fn over(&self, check: Check, value: f64, at: Vec3) -> Option<Found> {
        let (name, limit) = match check {
            Check::Degree => ("Degree", &MOST_DEGREE),
            _ => ("Spans", &MOST_SPANS),
        };
        let limit = limit.of(self.options);
        let is_bad = check.is_on(self.options) && value > limit;
        is_bad.then(|| (format!("{name} {value}"), limit.to_string(), at))
    }

    /// The problems of the knots along one direction, with the part of the range.
    pub(super) fn knot_defects(&self, knots: &[f64]) -> Vec<(String, String, f64)> {
        let most = inner_knots(knots)
            .into_iter()
            .max_by_key(|(_, count)| *count);
        let most = most.filter(|(_, count)| *count > 1 && Check::MultipleKnots.is_on(self.options));
        let multiple = most.map(|(part, count)| (format!("Multi-Knot {count}"), "1".into(), part));
        let limit = INDISTINCT_KNOTS.of(self.options);
        let near = nearest_knots(knots).filter(|(gap, _)| *gap < limit);
        let near = near.filter(|_| Check::IndistinctKnots.is_on(self.options));
        let near = near.map(|(gap, part)| {
            let problem = format!("Indistinct Knots {gap:e}");
            (problem, format!("{limit:e}"), part)
        });
        multiple.into_iter().chain(near).collect()
    }
}

impl EvaluatedPart {
    /// The problems of the surfaces and the curves of `part` with the `fields` of the panel. `picked`
    /// has the selected items, for the option "Active".
    ///
    /// # Example
    /// ```
    /// use oblikovati_foundation::DocumentId;
    /// use oblikovati_part::{PartDocument, PartEvaluationService};
    /// let mut part = PartDocument::new(DocumentId::new(1).unwrap(), "Part1");
    /// let evaluated = PartEvaluationService::new().evaluate(&mut part).unwrap();
    /// assert!(evaluated.model_defects(&part, &[], &[]).is_err(), "nothing to check");
    /// ```
    pub fn model_defects(
        &self,
        part: &PartDocument,
        fields: &[(String, PanelValue)],
        picked: &[String],
    ) -> Result<Vec<ModelDefect>, DomainError> {
        let units = part.parameters().units();
        let options = &LocatorOptions::shown(fields, units);
        let refuse = |cause: String| refused("Check Model".into(), &cause);
        let objects = self.checked_objects(part, options, picked);
        let objects = objects.map_err(refuse)?;
        if objects.is_empty() {
            return Err(refused("Nothing to check".into(), "one or more objects"));
        }
        let check = ModelCheck::new(options, units);
        check.report(&objects).map_err(refuse)
    }
}
