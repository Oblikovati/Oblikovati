// SPDX-License-Identifier: GPL-2.0-only
//! The colored map of the distances from a surface or a mesh to other ones (#4405).
//!
//! The distance is the one to the nearest place, and its sign is positive on the side of the normal of
//! the reference. A place that is
//! more than two ramps away has no distance, thus it is grey.

use super::{
    Locator, LocatorKind, LocatorOptions,
    measurement::LocatorReading,
    number_field::{ACCEPTABLE, RAMP},
    paint::{Color, GREEN, LocatorPaint, PaintLegend, RED},
    panel::{reset_button, section, switch},
    pick::amount_text,
    surface_grid::{GridPlace, SurfaceGrid, largest_side},
    surface_set::{NearPlace, SurfaceFace, SurfaceSet},
};
use crate::{
    eval::EvaluatedPart,
    tolerances::CONFUSION_TOL,
    vec3::{dist, dot, sub},
};
use oblikovati_command_core::{PanelSection, PropertyPanelSpec};
use oblikovati_foundation::{Diagnostic, Dimension, Severity, UnitsOfMeasure};

pub(super) const ABSOLUTE: &str = "Absolute Value Ramp";
pub(super) const BANDS: &str = "Use Bands";
const BAND_COUNT: f64 = 7.0;
const YELLOW: Color = [0.95, 0.85, 0.1, 1.0];
const CYAN: Color = [0.1, 0.75, 0.8, 1.0];
const BLUE: Color = [0.1, 0.2, 0.9, 1.0];
/// The sides of the triangles are not longer than this part of the largest side of the map.
const PARTS: f64 = 40.0;
/// A place without a distance is farther away than this number of ramps.
const REACH: f64 = 2.0;
const LEGEND_COLORS: i32 = 70;
/// The note of a map that has its largest number of places before all its sides are short.
const COARSE: &str = "The map is coarser than usual";
const RAMP_TOO_SMALL: &str = "Ramp must exceed Acceptable";

/// How a distance gets its color. The lengths are in cm.
pub(crate) struct Ramp {
    acceptable: f64,
    end: f64,
    is_absolute: bool,
    has_bands: bool,
}

impl Ramp {
    /// The ramp of a distance without a sign.
    ///
    /// Example: `let ramp = Ramp::of_sizes(0.01, 0.1)?;`
    pub(crate) fn of_sizes(acceptable: f64, end: f64) -> Result<Self, String> {
        match end > acceptable {
            true => Ok(Self {
                acceptable,
                end,
                is_absolute: true,
                has_bands: false,
            }),
            false => Err(RAMP_TOO_SMALL.into()),
        }
    }

    /// Triangles with a place and its distance at each corner, in the colors of the map.
    pub(crate) fn paint(
        &self,
        triangles: impl Iterator<Item = [([f64; 3], f64); 3]>,
        units: &UnitsOfMeasure,
    ) -> LocatorPaint {
        let colored =
            |corners: [([f64; 3], f64); 3]| corners.map(|(at, gap)| (at, self.color(gap)));
        LocatorPaint {
            triangles: triangles.map(colored).collect(),
            legend: Some(self.legend(units)),
            ..LocatorPaint::default()
        }
    }

    fn of(options: &LocatorOptions) -> Result<Self, String> {
        let [acceptable, end] = [ACCEPTABLE.of(options), RAMP.of(options)];
        if end <= acceptable {
            return Err(RAMP_TOO_SMALL.into());
        }
        let is_on = |item| LocatorKind::DeviationMap.shows(options, item);
        Ok(Self {
            acceptable,
            end,
            is_absolute: is_on(ABSOLUTE),
            has_bands: is_on(BANDS),
        })
    }

    fn start(&self) -> f64 {
        if self.is_absolute { 0.0 } else { -self.end }
    }

    fn color(&self, signed: f64) -> Color {
        let value = if self.is_absolute {
            signed.abs()
        } else {
            signed
        };
        if value.abs() <= self.acceptable + CONFUSION_TOL {
            return GREEN;
        }
        self.shade(if self.has_bands {
            self.band(value)
        } else {
            value
        })
    }

    /// The middle of the band of `value`. The band with zero can be wider than the acceptable zone,
    /// and then its outer limit gives the color.
    fn band(&self, value: f64) -> f64 {
        let width = (self.end - self.start()) / BAND_COUNT;
        let index = ((value - self.start()) / width).floor();
        let low = self.start() + width * index.clamp(0.0, BAND_COUNT - 1.0);
        let middle = low + 0.5 * width;
        match middle.abs() <= self.acceptable {
            true if value < 0.0 => low,
            true => low + width,
            false => middle,
        }
    }

    fn shade(&self, value: f64) -> Color {
        let part = (value.abs() - self.acceptable) / (self.end - self.acceptable);
        let part = part.clamp(0.0, 1.0) as f32;
        let [middle, last] = if value < 0.0 {
            [CYAN, BLUE]
        } else {
            [YELLOW, RED]
        };
        match part < 0.5 {
            true => mixed(GREEN, middle, 2.0 * part),
            false => mixed(middle, last, 2.0 * part - 1.0),
        }
    }

    fn legend(&self, units: &UnitsOfMeasure) -> PaintLegend {
        let length = self.end - self.start();
        let color = |step| {
            self.color(self.start() + length * (f64::from(step) + 0.5) / f64::from(LEGEND_COLORS))
        };
        let limit = |value: f64| {
            let text = amount_text(value, Dimension::Length, units);
            ((value - self.start()) / length, text)
        };
        PaintLegend {
            title: "Deviation".into(),
            colors: (0..LEGEND_COLORS).map(color).collect(),
            limits: self.limits().into_iter().map(limit).collect(),
        }
    }

    /// The most important limits are first, because a small bar has no room for all.
    fn limits(&self) -> Vec<f64> {
        let mut limits = vec![self.end, self.start(), self.acceptable];
        if !self.is_absolute {
            limits.push(-self.acceptable);
        }
        if self.has_bands {
            let width = (self.end - self.start()) / BAND_COUNT;
            limits.extend((1..BAND_COUNT as i32).map(|it| self.start() + width * f64::from(it)));
        }
        limits
    }
}

fn mixed(from: Color, to: Color, part: f32) -> Color {
    std::array::from_fn(|channel| (1.0 - part) * from[channel] + part * to[channel])
}

pub(super) fn map_sections(options: &LocatorOptions, units: &UnitsOfMeasure) -> Vec<PanelSection> {
    let is_on = |item| LocatorKind::DeviationMap.shows(options, item);
    let controls = vec![
        RAMP.control(options, units),
        ACCEPTABLE.control(options, units),
        switch(ABSOLUTE, ABSOLUTE, is_on(ABSOLUTE)),
        switch(BANDS, BANDS, is_on(BANDS)),
        reset_button(),
    ];
    vec![section("options", "Options", controls)]
}

/// The slider, and the refusal of a ramp that ends in the acceptable zone.
pub(super) fn complete_map_panel(
    panel: &mut PropertyPanelSpec,
    options: &LocatorOptions,
    units: &UnitsOfMeasure,
) {
    let track = ACCEPTABLE.track([0.001, 1.0], units); // tol:input-range — 0.01 mm to 10 mm
    panel.sliders.insert(ACCEPTABLE.id.into(), track);
    if let Err(cause) = Ramp::of(options) {
        panel.refuse_field(RAMP.id, Diagnostic::new(Severity::Error, "P006", cause));
    }
}

pub(super) fn map_rows(options: &LocatorOptions, units: &UnitsOfMeasure) -> Vec<String> {
    vec![RAMP.row(options, units), ACCEPTABLE.row(options, units)]
}

pub(super) fn map_legend(options: &LocatorOptions, units: &UnitsOfMeasure) -> Option<PaintLegend> {
    Ramp::of(options).ok().map(|ramp| ramp.legend(units))
}

/// A place of the map with its signed distance; `None` far from the reference.
#[derive(Clone)]
struct MapPlace {
    at: [f64; 3],
    signed: Option<f64>,
}

impl GridPlace for MapPlace {
    fn at(&self) -> [f64; 3] {
        self.at
    }
}

/// A place that is far away from all of the reference has no distance.
fn signed_distance(at: [f64; 3], near: &NearPlace, reach: f64) -> Option<f64> {
    if near.distance > reach {
        return None;
    }
    let is_below = dot(sub(at, near.at), near.normal) < 0.0;
    Some(if is_below {
        -near.distance
    } else {
        near.distance
    })
}

struct MapCheck<'a> {
    reference: &'a SurfaceSet,
    ramp: Ramp,
    /// The longest side of a triangle.
    limit: f64,
}

impl MapCheck<'_> {
    fn measure(&self, at: [f64; 3]) -> Result<MapPlace, String> {
        let near = self.reference.nearest(at)?;
        let signed = signed_distance(at, &near, REACH * self.ramp.end);
        Ok(MapPlace { at, signed })
    }

    fn grids(&self, colored: &SurfaceSet) -> Result<Vec<SurfaceGrid<MapPlace>>, String> {
        let is_long = |a: &MapPlace, b: &MapPlace| dist(a.at, b.at) > self.limit;
        let of_face = |face: &SurfaceFace| {
            let on_face = |at: &[f64; 3]| self.measure(face.places.foot(*at)?.at);
            SurfaceGrid::new(&face.triangles, on_face, is_long)
        };
        let faces = colored.faces.iter().map(of_face);
        let meshes = colored.meshes.iter().map(|mesh| {
            let corners: Vec<_> = mesh.corners().copied().collect();
            SurfaceGrid::new(&corners, |at| self.measure(*at), is_long)
        });
        faces.chain(meshes).collect()
    }

    fn paint(&self, grids: &[SurfaceGrid<MapPlace>]) -> LocatorPaint {
        let mut paint = LocatorPaint::default();
        let color = |place: &MapPlace| place.signed.map(|signed| self.ramp.color(signed));
        for grid in grids {
            paint.add(grid, color, Some(self.limit));
        }
        paint
    }
}

impl EvaluatedPart {
    pub(super) fn deviation_map_reading(
        &self,
        locator: &Locator,
    ) -> Result<LocatorReading, String> {
        let (colored, reference) = locator.anchors.split_at(1);
        let (colored, reference) = (self.surface_set(colored)?, self.surface_set(reference)?);
        let check = MapCheck {
            reference: &reference,
            ramp: Ramp::of(&locator.options)?,
            limit: largest_side(colored.triangles()) / PARTS,
        };
        let grids = check.grids(&colored)?;
        Ok(LocatorReading {
            paint: check.paint(&grids),
            notes: notes_of(&grids, &check.ramp),
            ..LocatorReading::default()
        })
    }
}

fn notes_of(grids: &[SurfaceGrid<MapPlace>], ramp: &Ramp) -> Vec<String> {
    let places = grids.iter().flat_map(|grid| &grid.places);
    let share = acceptable_share(places.filter_map(|place| place.signed), ramp);
    let is_coarse = grids.iter().any(|grid| grid.is_coarse);
    let coarse = is_coarse.then(|| COARSE.to_owned());
    [share].into_iter().chain(coarse).collect()
}

/// How many of the measured places are in the acceptable zone, as the browser tells it.
fn acceptable_share(distances: impl Iterator<Item = f64>, ramp: &Ramp) -> String {
    let limit = ramp.acceptable + CONFUSION_TOL;
    let (within, all) = distances.fold((0_u32, 0_u32), |(within, all), signed| {
        (within + u32::from(signed.abs() <= limit), all + 1)
    });
    match all {
        0 => "No place has a distance".into(),
        _ => format!("Acceptable: {within} of {all} places"),
    }
}
