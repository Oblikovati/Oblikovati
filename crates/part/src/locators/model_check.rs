// SPDX-License-Identifier: GPL-2.0-only
//! Check Model: the problems of the surfaces that would stop a data transfer (#4405).

use super::{
    LocatorOptions,
    document::refused,
    list_field::OBJECTS,
    model_check_panel::Check,
    number_field::{CHECK_ANGLE, INDISTINCT_KNOTS, MOST_DEGREE, MOST_SPANS, SHORT_EDGE},
    pick::amount_text,
};
use crate::{
    PartDocument,
    eval::EvaluatedPart,
    feature::{FeatureId, non_parametric_base::BsplineSurfaceModel},
    kernel::{
        NamedSolid,
        body_queries::{
            edge_stations::Spacing,
            face_region::FaceRegion,
            hex_key,
            knot_lines::knot_lines,
            mesh_deviation::mesh_vertices::is_mesh,
            transfer_form::{edge_lengths, transfer_form},
        },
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

/// The problem with its value, the limit, and the place.
type Found = (String, String, Vec3);

/// The name of the feature, the selection text, and the geometry of a surface.
type CheckedSurface = (String, String, Shape);

/// The places of a check on a line of knots.
const KNOT_STATIONS: Spacing = Spacing::PerSpan(5);

/// The checks that the user chose.
struct ModelCheck<'a> {
    options: &'a LocatorOptions,
    units: &'a UnitsOfMeasure,
}

/// The knots inside the range with their multiplicities, as parts (0 to 1) of the range.
fn inner_knots(expanded: &[f64]) -> Vec<(f64, usize)> {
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

impl ModelCheck<'_> {
    fn surface_defects(
        &self,
        (object, surface, face): &CheckedSurface,
    ) -> Result<Vec<ModelDefect>, DomainError> {
        let found = self.defects(face);
        let found = found.map_err(|cause| refused(object.clone(), &cause))?;
        let named = found.into_iter().map(|(problem, limit, at)| ModelDefect {
            object: object.clone(),
            problem,
            limit,
            at,
            surface: surface.clone(),
        });
        Ok(named.collect())
    }

    fn defects(&self, face: &Shape) -> Result<Vec<Found>, String> {
        let edges = self.edge_defects(face)?;
        let spline = self.spline_defects(face)?;
        let breaks = self.tangent_break(face)?;
        Ok(edges.into_iter().chain(spline).chain(breaks).collect())
    }

    fn edge_defects(&self, face: &Shape) -> Result<Vec<Found>, String> {
        if !Check::ShortEdges.is_on(self.options) {
            return Ok(Vec::new());
        }
        let least = SHORT_EDGE.of(self.options);
        let length = |it: f64| amount_text(it, Dimension::Length, self.units);
        let short = edge_lengths(face)?
            .into_iter()
            .filter(|(it, _)| *it < least);
        let defect = |(size, at): (f64, Vec3)| {
            let problem = match size == 0.0 {
                true => "Zero Length Edge".to_owned(),
                false => format!("Short Edge {}", length(size)),
            };
            (problem, length(least), at)
        };
        Ok(short.map(defect).collect())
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

    fn kind_defects(&self, (is_rational, is_periodic): (bool, bool), at: Vec3) -> Vec<Found> {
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
    fn over(&self, check: Check, value: f64, at: Vec3) -> Option<Found> {
        let (name, limit) = match check {
            Check::Degree => ("Degree", &MOST_DEGREE),
            _ => ("Spans", &MOST_SPANS),
        };
        let limit = limit.of(self.options);
        let is_bad = check.is_on(self.options) && value > limit;
        is_bad.then(|| (format!("{name} {value}"), limit.to_string(), at))
    }

    /// The problems of the knots along one direction, with the part of the range.
    fn knot_defects(&self, knots: &[f64]) -> Vec<(String, String, f64)> {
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

    /// The place inside the surface where the tangent plane turns the most.
    fn tangent_break(&self, face: &Shape) -> Result<Option<Found>, String> {
        if !Check::TangentBreaks.is_on(self.options) {
            return Ok(None);
        }
        let mut stations = Vec::new();
        for line in knot_lines(face)? {
            stations.extend(line.stations(face, KNOT_STATIONS)?);
        }
        let limit = CHECK_ANGLE.of(self.options);
        let angles = stations
            .iter()
            .map(|it| (it.joint.angle_deg.to_radians(), it.at));
        let largest = angles.max_by(|a, b| a.0.total_cmp(&b.0));
        let text = |angle| amount_text(angle, Dimension::Angle, self.units);
        let found = largest.filter(|(angle, _)| *angle > limit);
        Ok(found.map(|(angle, at)| {
            let problem = format!("Internal Tangent Discontinuity {}", text(angle));
            (problem, text(limit), at)
        }))
    }
}

impl EvaluatedPart {
    /// The problems of the surfaces of `part` with the `fields` of the panel. `picked` has the
    /// selected items, for the option "Active".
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
        let surfaces = self.checked_surfaces(part, options, picked);
        let surfaces = surfaces.map_err(|cause| refused("Check Model".into(), &cause))?;
        if surfaces.is_empty() {
            return Err(refused("Nothing to check".into(), "one or more surfaces"));
        }
        let check = ModelCheck { options, units };
        let found = surfaces
            .iter()
            .map(|surface| check.surface_defects(surface));
        Ok(found.collect::<Result<Vec<_>, _>>()?.concat())
    }

    fn checked_surfaces(
        &self,
        part: &PartDocument,
        options: &LocatorOptions,
        picked: &[String],
    ) -> Result<Vec<CheckedSurface>, String> {
        let scope = OBJECTS.of(options);
        let mut found = Vec::new();
        for ((feature, _), body) in self.evaluation().ordered_body_slots() {
            if scope == 0 && !self.is_shown(part, body) {
                continue;
            }
            let name = name_of(part, feature);
            let faces = self.named_faces(body)?.into_iter();
            let faces = faces.filter(|(tag, _)| scope != 1 || picked.contains(tag));
            found.extend(faces.map(|(tag, face)| (name.clone(), tag, face)));
        }
        Ok(found)
    }

    fn named_faces(&self, body: &NamedSolid) -> Result<Vec<(String, Shape)>, String> {
        let (scope, guid) = (self.scope(), self.document_guid());
        // The triangles of a mesh have no spline form.
        if is_mesh(body.native_shape(scope, guid)?)? {
            return Ok(Vec::new());
        }
        let keys = body.face_reference_keys(scope, guid)?;
        let face = |key: &Vec<u8>| {
            let face = body.native_face(scope, guid, key)?.clone();
            Ok((format!("face:{}", hex_key(key)), face))
        };
        keys.iter().map(face).collect()
    }
}

fn name_of(part: &PartDocument, feature: FeatureId) -> String {
    let mut features = part.features().features().iter();
    let found = features.find(|it| it.id() == feature);
    found.map_or_else(String::new, |it| it.name().to_owned())
}
