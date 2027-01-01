// SPDX-License-Identifier: GPL-2.0-only
//! The checks of the size and the shape of one surface (#4405).

use super::{
    model_check::ModelCheck,
    model_check_breaks::Found,
    model_check_fields::{LEAST_RADIUS, TINY_SPAN, TRIM_GAP},
    model_check_panel::Check,
};
use crate::{
    kernel::body_queries::{
        curvature_range::{CurvatureType, curvature_range},
        edge_stations::edge_stations,
        face_borders::face_borders,
        locator_geometry::nearest_place,
        span_sizes::{SpanSize, surface_spans},
        transfer_form::{border_shapes, edge_lengths},
    },
    tolerances::CONFUSION_TOL,
    vec3::dist,
};
use martensite_tkbrep::topods::Shape;

type Vec3 = [f64; 3];

/// A border that is not longer than this has collapsed (0.01 mm).
const COLLAPSED: f64 = 0.001; // tol:transfer
/// The places on a border where the check measures its distance to the surface.
const BORDER_PLACES: usize = 17;

impl ModelCheck<'_> {
    pub(super) fn shape_defects(&self, face: &Shape) -> Result<Vec<Found>, String> {
        let is_on = |check: Check| check.is_on(self.options);
        let mut found = Vec::new();
        if is_on(Check::TinySpans) || is_on(Check::Degenerate) {
            found.extend(self.span_defects(face)?);
        }
        if is_on(Check::SmallRadius) {
            found.extend(self.small_radius(largest_curvature(face)?));
        }
        if is_on(Check::TrimBoundary) {
            found.extend(self.trim_gaps(face)?);
        }
        Ok(found)
    }

    fn span_defects(&self, face: &Shape) -> Result<Vec<Found>, String> {
        let spans = surface_spans(face)?;
        let sizes = spans
            .iter()
            .flat_map(|it| it.lengths.map(|length| (length, it.at)));
        let mut found: Vec<Found> = self.tiny_span(sizes).into_iter().collect();
        if !Check::Degenerate.is_on(self.options) {
            return Ok(found);
        }
        let borders = edge_lengths(face)?.into_iter();
        let collapsed = borders.filter(|(length, _)| *length <= COLLAPSED);
        found.extend(collapsed.map(|(length, at)| {
            let texts = [length, COLLAPSED].map(|it| self.length(it));
            Found::new(Check::Degenerate, "Degenerate Edge", texts, at)
        }));
        let empty = spans.iter().filter(|it| is_empty(it));
        found.extend(empty.map(|it| empty_span(it.at)));
        Ok(found)
    }

    /// The shortest span when it is too short.
    pub(super) fn tiny_span(&self, sizes: impl Iterator<Item = (f64, Vec3)>) -> Option<Found> {
        let least = TINY_SPAN.of(self.options);
        let shortest = sizes.min_by(|a, b| a.0.total_cmp(&b.0));
        let tiny = shortest.filter(|(length, _)| *length < least);
        let tiny = tiny.filter(|_| Check::TinySpans.is_on(self.options));
        tiny.map(|(length, at)| {
            let texts = [length, least].map(|it| self.length(it));
            Found::new(Check::TinySpans, "Tiny Span", texts, at).worse_by(least / length)
        })
    }

    /// The problem of the largest curvature (1/cm) when its radius is too small.
    pub(super) fn small_radius(&self, (curvature, at): (f64, Vec3)) -> Option<Found> {
        let least = LEAST_RADIUS.of(self.options);
        (curvature * least > 1.0).then(|| {
            let texts = [1.0 / curvature, least].map(|it| self.length(it));
            let found = Found::new(Check::SmallRadius, "Small Radius", texts, at);
            found.worse_by(curvature * least)
        })
    }

    /// The largest distance from a border to the surface, and the largest distance between the ends of
    /// two borders.
    fn trim_gaps(&self, face: &Shape) -> Result<Vec<Found>, String> {
        let gaps = [largest(border_gaps(face)?), largest(end_gaps(face)?)];
        Ok(self.wide_trim_gaps(gaps))
    }

    /// The gaps to the surface and between two borders that are too large.
    pub(super) fn wide_trim_gaps(&self, gaps: [Option<(f64, Vec3)>; 2]) -> Vec<Found> {
        let limit = TRIM_GAP.of(self.options);
        let names = ["Trim Boundary Gap", "Open Trim Boundary"];
        let gaps = names
            .into_iter()
            .zip(gaps)
            .filter_map(|(name, gap)| Some((name, gap?)));
        let wide = gaps.filter(|(_, (gap, _))| *gap > limit);
        let defect = |(name, (gap, at)): (&str, (f64, Vec3))| {
            let texts = [gap, limit].map(|it| self.length(it));
            Found::new(Check::TrimBoundary, name, texts, at).worse_by(gap / limit)
        };
        wide.map(defect).collect()
    }
}

fn empty_span(at: Vec3) -> Found {
    let texts = ["Span".into(), "an area".into()];
    Found::new(Check::Degenerate, "Degenerate", texts, at)
}

/// A product of two lengths hides a span that is only a line, thus its area decides.
fn is_empty(span: &SpanSize) -> bool {
    span.area <= CONFUSION_TOL * span.lengths[0].max(span.lengths[1]).max(CONFUSION_TOL)
}

fn largest(sizes: Vec<(f64, Vec3)>) -> Option<(f64, Vec3)> {
    sizes.into_iter().max_by(|a, b| a.0.total_cmp(&b.0))
}

/// The largest curvature (1/cm) of both principal directions, without its sign.
fn largest_curvature(face: &Shape) -> Result<(f64, Vec3), String> {
    let mut found = (0.0, [0.0; 3]);
    for kind in [CurvatureType::PrincipalMin, CurvatureType::PrincipalMax] {
        let range = curvature_range(std::slice::from_ref(face), kind)?;
        for place in [range.least, range.most] {
            if place.value.abs() > found.0 {
                found = (place.value.abs(), place.at);
            }
        }
    }
    Ok(found)
}

fn border_gaps(face: &Shape) -> Result<Vec<(f64, Vec3)>, String> {
    let mut found = Vec::new();
    for edge in border_shapes(face)? {
        for station in edge_stations(&edge, [0.0, 1.0], BORDER_PLACES, None)? {
            found.push((
                dist(station.at, nearest_place(face, station.at)?),
                station.at,
            ));
        }
    }
    Ok(found)
}

/// The distance from each end of a border to the nearest end of another one. The border of a circle has
/// its own start there.
fn end_gaps(face: &Shape) -> Result<Vec<(f64, Vec3)>, String> {
    let borders = face_borders(face)?;
    let ends = borders.iter().flat_map(|it| [it.places[0], it.places[2]]);
    let ends: Vec<Vec3> = ends.collect();
    let gap = |(index, at): (usize, &Vec3)| {
        let others = ends.iter().enumerate().filter(|(other, _)| *other != index);
        let gaps = others.map(|(_, other)| dist(*at, *other));
        Some((gaps.min_by(f64::total_cmp)?, *at))
    };
    Ok(ends.iter().enumerate().filter_map(gap).collect())
}
