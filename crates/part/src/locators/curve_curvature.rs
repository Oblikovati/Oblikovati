// SPDX-License-Identifier: GPL-2.0-only
//! The locator with the curvature comb of a curve (#4405).

use super::{
    Locator,
    LocatorAnchor::Edge,
    LocatorOptions,
    comb_needles::{
        NeedlePiece, RADIUS, UNIT_NORMAL, comb_lines, needle_ends, needles_of, square_to,
    },
    comb_options::{INFLECTIONS, SHOW_RADIUS_LIMIT, SURFACE_RELATIVE, TORSION, is_on, shown_part},
    comb_stations::{CombPiece, Station, comb_pieces, inflections},
    deviation::{MAX, MIN},
    list_field::PLOT,
    measurement::{LocatorReading, LocatorValue, ValueUnit, wrong_items},
    number_field::{COMB_SAMPLES, RADIUS_MIN},
};
use crate::{
    eval::EvaluatedPart,
    kernel::{body_queries::locator_geometry::face_normal_near, curve_projection::space_curve},
    vec3::norm,
};
use martensite_tkbrep::topods::Shape;

const FREE_CURVE: &str = "Surface Relative has no effect: the curve has no surface";

impl EvaluatedPart {
    pub(super) fn curve_curvature_reading(
        &self,
        locator: &Locator,
    ) -> Result<LocatorReading, String> {
        let [Edge(key)] = locator.anchors.as_slice() else {
            return Err(wrong_items(locator.kind, &locator.anchors));
        };
        let (options, curve) = (&locator.options, space_curve(&self.locator_edge(key)?)?);
        let part = shown_part(options);
        let mut pieces = comb_pieces(&curve, part, COMB_SAMPLES.of(options) as usize)?;
        let mut found = marks(options, &pieces);
        if is_on(options, INFLECTIONS) {
            mark(&mut found, "Inflection Point", inflections(&curve, part)?);
        }
        if is_on(options, SURFACE_RELATIVE) {
            let note = self.look_along_surface(key, &mut pieces)?;
            found.notes.extend(note.map(str::to_owned));
        }
        Ok(with_comb(options, &pieces, found))
    }

    /// The note tells that a free curve has no surface.
    fn look_along_surface(
        &self,
        key: &str,
        pieces: &mut [CombPiece],
    ) -> Result<Option<&'static str>, String> {
        let Some(face) = self.surface_beside(key)? else {
            return Ok(Some(FREE_CURVE));
        };
        look_along_normals(&face, pieces)?;
        Ok(None)
    }

    /// The first surface that has this edge; `None` for a free curve.
    fn surface_beside(&self, key: &str) -> Result<Option<Shape>, String> {
        let (scope, document) = (self.scope(), self.document_guid());
        let mut bodies = self.evaluation().ordered_bodies();
        let faces = bodies.find_map(|body| {
            let faces = body.incident_face_keys_for_edge(scope, document, key);
            faces.ok()?.into_iter().next()
        });
        faces.map(|face| self.locator_face(&face)).transpose()
    }
}

/// A place without a tangent plane keeps the curvature of the curve.
fn look_along_normals(face: &Shape, pieces: &mut [CombPiece]) -> Result<(), String> {
    for station in pieces.iter_mut().flatten() {
        if let Some(normal) = face_normal_near(face, station.at)? {
            station.curvature = square_to(station.curvature, normal);
        }
    }
    Ok(())
}

/// The marks of the limits. A direction along a surface does not change the radius of the curve.
fn marks(options: &LocatorOptions, pieces: &[CombPiece]) -> LocatorReading {
    let mut found = LocatorReading::default();
    if is_on(options, SHOW_RADIUS_LIMIT) {
        mark(&mut found, "Small Radius", small_radii(options, pieces));
    }
    found
}

fn mark(found: &mut LocatorReading, name: &'static str, places: Vec<[f64; 3]>) {
    found.places.extend(places.iter().map(|at| (name, *at)));
    found.marks.extend(places);
}

/// The places of the comb where the radius is smaller than the limit.
fn small_radii(options: &LocatorOptions, pieces: &[CombPiece]) -> Vec<[f64; 3]> {
    let is_small = |it: &&Station| norm(it.curvature) * RADIUS_MIN.of(options) > 1.0;
    let small = pieces.iter().flatten().filter(is_small);
    small.map(|it| it.at).collect()
}

fn with_comb(
    options: &LocatorOptions,
    pieces: &[CombPiece],
    found: LocatorReading,
) -> LocatorReading {
    let needles = pieces.iter().map(|piece| needles_of(piece, options));
    let needles: Vec<NeedlePiece> = needles.collect();
    LocatorReading {
        values: extreme(options, &needles).into_iter().collect(),
        lines: comb_lines(options, &needles),
        curve_needles: needle_ends(options, &needles),
        ..found
    }
}

/// The place where the curve bends most: the largest curvature or torsion, or the smallest radius.
fn extreme(options: &LocatorOptions, pieces: &[NeedlePiece]) -> Option<LocatorValue> {
    let all = || pieces.iter().flatten().flatten();
    let largest = || all().max_by(|a, b| a.amount.abs().total_cmp(&b.amount.abs()));
    let (name, unit, found) = match PLOT.of(options) {
        _ if is_on(options, TORSION) => (MAX, ValueUnit::Curvature, largest()?),
        UNIT_NORMAL => return None,
        RADIUS => {
            let least = all().min_by(|a, b| a.amount.total_cmp(&b.amount));
            (MIN, ValueUnit::Length, least?)
        }
        _ => (MAX, ValueUnit::Curvature, largest()?),
    };
    Some(LocatorValue {
        name,
        amount: Some(found.amount),
        unit,
        at: found.at,
        is_tie: false,
    })
}
