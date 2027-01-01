// SPDX-License-Identifier: GPL-2.0-only
//! The locators that draw curves on surfaces: the curves of one curvature, and the horizon that an
//! eye or a parallel view sees (#4405).
//!
//! Each point of a curve is exact. The view joins the points with lines.

use super::{
    Locator, LocatorAnchor, LocatorOptions,
    list_field::{HORIZON, ISO_CURVATURE},
    measurement::{LocatorReading, LocatorValue, Resolved, ValueUnit},
    number_field::{CURVATURE_VALUE, DIRECTION, EYE, NumberField, SUBDIVISIONS},
};
use crate::{
    eval::EvaluatedPart,
    kernel::body_queries::{
        curvature_range::CurvatureType,
        face_region::FaceRegion,
        locator_geometry::nearest_place,
        zero_contour::{ValueAt, zero_contours},
    },
    tolerances::{PICK_HIT_TOL_CM, SINGULARITY_TOL},
    vec3::{dist, dot, normalize, sub},
};
use martensite_tkbrep::topods::Shape;
use martensite_tkg3d::top_abs::Orientation;

type Vec3 = [f64; 3];
type Curves = Vec<Vec<Vec3>>;

/// The cells along each side of a surface for the horizon.
const HORIZON_CELLS: usize = 64;
/// The samples along each side of a surface that tell whether its curvature is constant.
const SAMPLES: u32 = 9;
/// A curvature in 1/cm that changes less than this is constant (1e-6 per mm).
const CONSTANT: f64 = 1.0e-5; // tol:constant-curvature

/// From where the user looks.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Sight {
    Eye(Vec3),
    Along(Vec3),
}

impl Sight {
    /// The cosine of the angle between the normal and the view. It is above zero where the surface shows its back, and zero on the horizon. A place without a
    /// tangent plane has no value.
    fn facing(self, region: &FaceRegion, uv: [f64; 2]) -> Result<Option<f64>, String> {
        let way = match self {
            Self::Along(along) => along,
            Self::Eye(eye) => sub(region.place(uv)?, eye),
        };
        let normal = region.normal(uv)?;
        let way = normalize(way, SINGULARITY_TOL);
        Ok(normal.zip(way).map(|(normal, way)| dot(normal, way)))
    }
}

impl LocatorOptions {
    fn iso_curvature(&self) -> CurvatureType {
        match ISO_CURVATURE.of(self) {
            0 => CurvatureType::Mean,
            1 => CurvatureType::Gaussian,
            2 => CurvatureType::PrincipalMin,
            _ => CurvatureType::PrincipalMax,
        }
    }

    /// The panel has the value in 1/mm, or in 1/mm² for the Gaussian curvature.
    fn curvature_level(&self) -> (f64, ValueUnit) {
        let value = CURVATURE_VALUE.of(self);
        match self.iso_curvature() {
            CurvatureType::Gaussian => (value * 100.0, ValueUnit::GaussianCurvature),
            _ => (value * 10.0, ValueUnit::Curvature),
        }
    }

    /// The horizon is the one of a view without a perspective.
    pub(super) fn is_parallel(&self) -> bool {
        HORIZON.of(self) == 1
    }

    pub(super) fn vector(&self, fields: [&NumberField; 3]) -> Vec3 {
        fields.map(|field| field.of(self))
    }
}

/// The curves on one face inside its borders.
fn curves_on(region: &FaceRegion, cells: usize, value: ValueAt<'_>) -> Result<Curves, String> {
    let mut curves = Vec::new();
    for path in zero_contours(region, cells, value)? {
        curves.extend(region.inside(&path)?);
    }
    Ok(curves)
}

/// The name, the amount, and the unit of the label.
type CurveValue = (&'static str, Option<f64>, ValueUnit);

/// The label is at the middle of the first curve. Without a curve it is at the `first` surface.
fn reading_of(
    shown: CurveValue,
    lines: Curves,
    (first, note): (&Shape, Option<&str>),
) -> Result<LocatorReading, String> {
    let at = match lines.first() {
        Some(line) => line[line.len() / 2],
        None => middle_of(first)?,
    };
    let notes = note.map(str::to_owned).into_iter().collect();
    Ok(LocatorReading {
        values: vec![value(shown, at)],
        lines,
        notes,
        ..LocatorReading::default()
    })
}

fn value((name, amount, unit): CurveValue, at: Vec3) -> LocatorValue {
    LocatorValue {
        name,
        amount,
        unit,
        at,
        is_tie: false,
    }
}

fn middle_of(face: &Shape) -> Result<Vec3, String> {
    let region = FaceRegion::new(face)?;
    nearest_place(face, region.place(region.at_parts([0.5; 2]))?)
}

/// The curves of a face where its curvature is `level`; `None` when all of the face has it.
fn level_curves(
    face: &Shape,
    (kind, level): (CurvatureType, f64),
    cells: usize,
) -> Result<Option<Curves>, String> {
    let region = FaceRegion::new(face)?;
    let is_reversed = face.orientation() == Orientation::Reversed;
    let value = |uv| {
        let found = region.curvature(uv, kind, is_reversed)?;
        Ok(found.map(|found| found - level))
    };
    if is_near_zero(&region, &value)? {
        return Ok(None);
    }
    curves_on(&region, cells, &value).map(Some)
}

/// Whether the value is zero at each corner of a coarse grid.
fn is_near_zero(region: &FaceRegion, value: ValueAt<'_>) -> Result<bool, String> {
    let mut largest = 0.0_f64;
    for index in 0..SAMPLES * SAMPLES {
        let part = [index % SAMPLES, index / SAMPLES];
        let part = part.map(|it| f64::from(it) / f64::from(SAMPLES - 1));
        let found = value(region.at_parts(part))?;
        largest = largest.max(found.unwrap_or_default().abs());
    }
    Ok(largest <= CONSTANT)
}

/// The horizon of a face; `None` when the eye is on the face.
fn horizon_of(face: &Shape, sight: Sight) -> Result<Option<Curves>, String> {
    if let Sight::Eye(eye) = sight
        && dist(nearest_place(face, eye)?, eye) <= PICK_HIT_TOL_CM
    {
        return Ok(None);
    }
    let region = FaceRegion::new(face)?;
    curves_on(&region, HORIZON_CELLS, &|uv| sight.facing(&region, uv)).map(Some)
}

fn is_surface(anchor: &LocatorAnchor) -> bool {
    matches!(anchor, LocatorAnchor::Face(_))
}

impl EvaluatedPart {
    pub(super) fn curvature_curves_reading(
        &self,
        locator: &Locator,
    ) -> Result<LocatorReading, String> {
        let options = &locator.options;
        let (level, unit) = options.curvature_level();
        let cells = 1 << (SUBDIVISIONS.of(options) as usize);
        let wanted = (options.iso_curvature(), level);
        let faces = self.selected_faces(&locator.anchors)?;
        let found = faces.iter().map(|face| level_curves(face, wanted, cells));
        let (curves, has_constant) = joined(found)?;
        let note = match (has_constant, curves.is_empty()) {
            (true, _) => Some("Face has constant curvature"),
            (_, true) => Some("No iso-curvature curve for this value"),
            _ => None,
        };
        let label = (ISO_CURVATURE.chosen(options), Some(level), unit);
        reading_of(label, curves, (&faces[0], note))
    }

    pub(super) fn horizon_reading(&self, locator: &Locator) -> Result<LocatorReading, String> {
        let sight = self.sight_of(locator)?;
        let surfaces = locator.anchors.iter().filter(|it| is_surface(it));
        let faces = self.selected_faces(&surfaces.cloned().collect::<Vec<_>>())?;
        let (curves, is_eye_on_face) = joined(faces.iter().map(|face| horizon_of(face, sight)))?;
        let note = match (is_eye_on_face, curves.is_empty()) {
            (true, _) => Some("The view point is on the surface"),
            (_, true) => Some("No horizon on this surface"),
            _ => None,
        };
        let label = ("Horizon", None, ValueUnit::Percent);
        let mut reading = reading_of(label, curves, (&faces[0], note))?;
        if let Sight::Eye(eye) = sight {
            reading.marks.push(eye);
            reading.places.push(("View Point", eye));
        }
        Ok(reading)
    }

    /// The horizon follows a picked point, thus the point is before the numbers of the panel.
    fn sight_of(&self, locator: &Locator) -> Result<Sight, String> {
        let options = &locator.options;
        if options.is_parallel() {
            let along = normalize(options.vector(DIRECTION), SINGULARITY_TOL);
            return along.map(Sight::Along).ok_or_else(|| {
                "View Direction 0, 0, 0: expected a direction with a length above 0".into()
            });
        }
        let picked = locator.anchors.iter().rev().find(|it| !is_surface(it));
        match picked.map(|anchor| self.resolve(anchor)).transpose()? {
            Some(Resolved::Point(at)) => Ok(Sight::Eye(at)),
            _ => Ok(Sight::Eye(options.vector(EYE))),
        }
    }
}

/// The curves of all faces, and whether a face has no curves for its special reason.
fn joined(
    found: impl Iterator<Item = Result<Option<Curves>, String>>,
) -> Result<(Curves, bool), String> {
    let found = found.collect::<Result<Vec<_>, _>>()?;
    let is_special = found.iter().any(Option::is_none);
    Ok((found.into_iter().flatten().flatten().collect(), is_special))
}
