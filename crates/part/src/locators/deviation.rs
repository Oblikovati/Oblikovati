// SPDX-License-Identifier: GPL-2.0-only
//! The locators with the smallest, the mean, and the largest deviation of a curve or a surface
//! (#4405).

use super::{
    Locator, LocatorKind, LocatorOptions,
    angular::CHAIN_SELECT,
    comb_density::with_density,
    comb_options,
    continuity::{EDGE_LABELS, MAX_LABELS},
    curve_continuity::SIMPLE,
    curve_deviation::CONNECT,
    deviation_map::{ABSOLUTE, BANDS},
    deviation_samples::range_samples,
    gap::{GUIDE, MODIFY_RANGE},
    interior::INTERIOR,
    measurement::{LocatorReading, LocatorValue, Resolved, SizedLine, ValueUnit, wrong_items},
    number_field::DEVIATION_SCALE,
    surface_curve_panel::POINT,
};
use crate::{
    eval::EvaluatedPart,
    kernel::body_queries::{
        deviation_range::{Deviation, DeviationRange, deviation_comb, deviation_range},
        deviation_target::DeviationTarget,
        locator_geometry::is_beyond_border,
        mesh_deviation::mesh_plane::mesh_plane_deviation,
    },
    vec3::{add, lerp, scale},
};
use martensite_tkbrep::topods::Shape;

pub(super) const MIN: &str = "Min";
pub(super) const MEAN: &str = "Mean";
pub(super) const MAX: &str = "Max";
pub(super) const COMB: &str = "Comb";

impl LocatorKind {
    /// A label has the name of its value, because the locator can have more than one.
    pub(super) fn has_named_values(self) -> bool {
        self.has_range()
            || self.is_continuity()
            || matches!(
                self,
                Self::ArcLength
                    | Self::MinMaxCurvature
                    | Self::CurveCurvature
                    | Self::CurvatureCurves
            )
    }

    /// The locator checks its result against tolerances.
    pub(super) fn is_continuity(self) -> bool {
        matches!(
            self,
            Self::SurfaceContinuity | Self::CurveContinuity | Self::AngularDeviation
        )
    }

    /// The locator has a smallest and a largest value.
    pub(super) fn has_range(self) -> bool {
        matches!(
            self,
            Self::CurveDeviation
                | Self::CurveSurfaceDeviation
                | Self::SurfaceDeviation
                | Self::PlaneDeviation
                | Self::MeshDeviation
                | Self::GapCheck
        )
    }

    /// Only the tool for a plane shows the mean value until the user changes it. A guide curve, a
    /// chain, and a check of the inside are extra steps.
    pub(super) fn shows(self, options: &LocatorOptions, item: &str) -> bool {
        let usual = match item {
            MEAN => self == Self::PlaneDeviation,
            MAX_LABELS | EDGE_LABELS => self == Self::AngularDeviation,
            COMB => self != Self::SurfaceContinuity,
            MODIFY_RANGE => matches!(self, Self::CurveCurvature | Self::CurveDeviation),
            ABSOLUTE | BANDS | POINT => false,
            GUIDE | SIMPLE | CHAIN_SELECT | CONNECT | INTERIOR | comb_options::INVERT => false,
            item if comb_options::SWITCHES.contains(&item) => false,
            _ => true,
        };
        options.switched.get(item).copied().unwrap_or(usual)
    }
}

impl EvaluatedPart {
    pub(super) fn deviation_reading(&self, locator: &Locator) -> Result<LocatorReading, String> {
        let [from, to] = locator.anchors.as_slice() else {
            return Err(wrong_items(locator.kind, &locator.anchors));
        };
        let pair = [self.resolve(from)?, self.resolve(to)?];
        let measured = measured_range(&locator.options, pair);
        let (found, face) = measured.map_err(|cause| format!("{from} and {to}: {cause}"))?;
        let mut reading = limits_reading(locator, &found);
        if locator.kind.shows(&locator.options, COMB) {
            reading.needles = comb_lines(&locator.options, &found.comb, face.as_ref())?;
        }
        Ok(reading)
    }
}

/// The deviation, and the face of the target if it has one.
fn measured_range(
    options: &LocatorOptions,
    pair: [Resolved; 2],
) -> Result<(DeviationRange, Option<Shape>), String> {
    if let [Resolved::Body(mesh), Resolved::Plane(plane)]
    | [Resolved::Plane(plane), Resolved::Body(mesh)] = &pair
    {
        let mut found = mesh_plane_deviation(mesh, *plane)?;
        // The comb has each corner of the mesh already.
        let all = found.comb.clone();
        found.comb = with_density(options, found.comb, |_| Ok(all))?;
        return Ok((found, None));
    }
    let (source, target, face) = measured_pair(pair)?;
    let mut found = deviation_range(&source, [0.0, 1.0], &target)?;
    let more = |count| deviation_comb(&source, &target, count);
    found.comb = with_density(options, found.comb, more)?;
    Ok((found, face))
}

/// The source, the target, and the face of the target if it has one. A plane is always the target.
fn measured_pair(
    [from, to]: [Resolved; 2],
) -> Result<(Shape, DeviationTarget, Option<Shape>), String> {
    let (source, target, face) = match (from, to) {
        (Resolved::Plane(plane), object) | (object, Resolved::Plane(plane)) => {
            (object, DeviationTarget::Plane(plane), None)
        }
        (source, Resolved::Face(face)) => (source, DeviationTarget::shape(&face)?, Some(face)),
        (source, target) => {
            let target = shape_of(target).ok_or(WANTED)?;
            (source, DeviationTarget::shape(&target)?, None)
        }
    };
    Ok((shape_of(source).ok_or(WANTED)?, target, face))
}

const WANTED: &str = "expected a curve or a surface";

fn shape_of(item: Resolved) -> Option<Shape> {
    match item {
        Resolved::Edge(shape) | Resolved::Face(shape) => Some(shape),
        Resolved::Point(_) | Resolved::Plane(_) | Resolved::Body(_) => None,
    }
}

pub(super) fn limits_reading(locator: &Locator, found: &DeviationRange) -> LocatorReading {
    let is_shown = |(item, _): &(&str, &Deviation)| locator.kind.shows(&locator.options, item);
    let mean = mean_of(found);
    let values = [(MIN, &found.least), (MEAN, &mean), (MAX, &found.most)];
    let shown: Vec<_> = values.into_iter().filter(is_shown).collect();
    let spans = spans_of(&shown);
    LocatorReading {
        values: shown
            .iter()
            .map(|(name, it)| deviation_value(name, it))
            .collect(),
        lines: spans.iter().map(|(_, ends)| ends.to_vec()).collect(),
        marks: spans.iter().flat_map(|(_, ends)| *ends).collect(),
        spans,
        tolerance: Some(found.tolerance),
        samples: range_samples(found),
        ..LocatorReading::default()
    }
}

/// The mean value has its label at the needle in the middle.
fn mean_of(found: &DeviationRange) -> Deviation {
    let middle = found.comb.get(found.comb.len() / 2).unwrap_or(&found.least);
    Deviation {
        distance: found.mean,
        ..*middle
    }
}

/// The places of the two limits. A mean value has no place.
pub(super) fn spans_of(shown: &[(&'static str, &Deviation)]) -> Vec<(&'static str, [[f64; 3]; 2])> {
    let limits = shown.iter().filter(|(name, _)| *name != MEAN);
    limits.map(|(name, it)| (*name, [it.at, it.foot])).collect()
}

/// The needles of the comb, each with its size. The scale of the options changes only the drawn
/// length. A needle beyond the border of the surface has dashes, because it is not square to the
/// surface.
pub(super) fn comb_lines(
    options: &LocatorOptions,
    comb: &[Deviation],
    face: Option<&Shape>,
) -> Result<Vec<SizedLine>, String> {
    let (mut lines, size) = (Vec::new(), DEVIATION_SCALE.of(options));
    for needle in comb {
        let ends = [needle.at, lerp(needle.at, needle.foot, size)];
        let is_beyond = |face: &Shape| is_beyond_border(face, needle.at, needle.foot);
        match face.map(is_beyond).transpose()? {
            Some(true) => lines.extend(dashes(ends).map(|dash| (needle.distance, dash))),
            _ => lines.push((needle.distance, ends.to_vec())),
        }
    }
    Ok(lines)
}

fn dashes([from, to]: [[f64; 3]; 2]) -> impl Iterator<Item = Vec<[f64; 3]>> {
    let at = move |step: usize| lerp(from, to, step as f64 / DASH_STEPS as f64);
    (0..DASH_STEPS)
        .step_by(2)
        .map(move |step| vec![at(step), at(step + 1)])
}

/// The dashes of a needle and the spaces between them.
const DASH_STEPS: usize = 9;

/// The label is on the source; the one of the mean value is on the line to the target.
pub(super) fn deviation_value(name: &'static str, found: &Deviation) -> LocatorValue {
    let at = match name {
        MEAN => scale(add(found.at, found.foot), 0.5),
        _ => found.at,
    };
    LocatorValue {
        name,
        amount: Some(found.distance),
        unit: ValueUnit::Length,
        at,
        is_tie: false,
    }
}
