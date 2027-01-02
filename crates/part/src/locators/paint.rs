// SPDX-License-Identifier: GPL-2.0-only
//! The colors that a locator puts on surfaces (#4405).

use super::{
    Locator, LocatorKind, LocatorOptions,
    contact_analysis::{contact_legend, contact_sections},
    deviation_map::{map_legend, map_sections},
    surface_curve_panel::surface_curve_sections,
    surface_grid::{GridPlace, SurfaceGrid},
};
use crate::vec3::{cross, dot, sub};
use oblikovati_command_core::PanelSection;
use oblikovati_foundation::UnitsOfMeasure;

type Vec3 = [f64; 3];
pub(super) type Color = [f32; 4];

pub(super) const GREEN: Color = [0.12, 0.72, 0.25, 1.0];
pub(super) const RED: Color = [0.9, 0.1, 0.1, 1.0];
pub(super) const GREY: Color = [0.6, 0.6, 0.6, 1.0];

/// The part of a step of the hatch that a strip fills.
const HATCH_PART: f64 = 0.2;

/// A bar with the color of each value.
#[derive(Clone, Debug, PartialEq)]
pub struct PaintLegend {
    pub title: String,
    /// From the smallest to the largest value.
    pub colors: Vec<[f32; 4]>,
    /// The places on the bar, from 0 to 1, with the texts of their values.
    pub limits: Vec<(f64, String)>,
}

/// Triangles with a color at each corner, in centimeters.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LocatorPaint {
    pub triangles: Vec<[([f64; 3], [f32; 4]); 3]>,
    /// The strips on the parts that have no value.
    pub hatches: Vec<[[f64; 3]; 3]>,
    pub legend: Option<PaintLegend>,
}

impl LocatorPaint {
    /// Color each place of `grid`. A triangle with a place without a color is grey, and with a
    /// `hatch` distance it has strips too.
    pub(super) fn add<Place: GridPlace>(
        &mut self,
        grid: &SurfaceGrid<Place>,
        color: impl Fn(&Place) -> Option<Color>,
        hatch: Option<f64>,
    ) {
        for triangle in &grid.triangles {
            let places = triangle.map(|index| &grid.places[index]);
            let colors = places.map(&color);
            let at = triangle.map(|index| grid.drawn[index]);
            let is_colored = colors.iter().all(Option::is_some);
            let own = colors.map(|color| color.filter(|_| is_colored).unwrap_or(GREY));
            self.triangles
                .push([0, 1, 2].map(|index| (at[index], own[index])));
            if let Some(step) = hatch.filter(|_| !is_colored) {
                self.hatches.extend(hatch_strips(&at, step));
            }
        }
    }
}

/// The parts of a triangle between parallel planes, as triangles. The view puts only triangles in front
/// of the map, and not lines. The planes are at 45 degrees to the two axes that the triangle is nearest
/// to, thus the strips go on in the next triangle.
fn hatch_strips(triangle: &[Vec3; 3], step: f64) -> Vec<[Vec3; 3]> {
    let [a, b, c] = *triangle;
    let normal = cross(sub(b, a), sub(c, a)).map(f64::abs);
    let across = (0..3).max_by(|x, y| normal[*x].total_cmp(&normal[*y]));
    let along: Vec3 = std::array::from_fn(|axis| f64::from(Some(axis) != across));
    let corners = triangle.map(|at| (at, dot(at, along) / step));
    let levels = corners.map(|(_, level)| level);
    let least = levels.iter().copied().fold(f64::INFINITY, f64::min).floor() as i64;
    let most = levels.iter().copied().fold(f64::NEG_INFINITY, f64::max) as i64;
    let strip = |level: i64| {
        let low = level as f64;
        let above = cut(&corners, |own| own - low);
        cut(&above, |own| low + HATCH_PART - own)
    };
    let strips = (least..=most).map(strip);
    strips.flat_map(|strip| fan(&strip)).collect()
}

/// A place with its number of steps along the hatch.
type Leveled = (Vec3, f64);

/// The part of a convex polygon where `inside` is not below zero.
fn cut(polygon: &[Leveled], inside: impl Fn(f64) -> f64) -> Vec<Leveled> {
    let mut kept = Vec::new();
    for (index, from) in polygon.iter().enumerate() {
        let to = polygon[(index + 1) % polygon.len()];
        let [own, next] = [inside(from.1), inside(to.1)];
        if own >= 0.0 {
            kept.push(*from);
        }
        if (own >= 0.0) != (next >= 0.0) {
            let part = own / (own - next);
            let mixed = |a: f64, b: f64| a + part * (b - a);
            let at = std::array::from_fn(|axis| mixed(from.0[axis], to.0[axis]));
            kept.push((at, mixed(from.1, to.1)));
        }
    }
    kept
}

fn fan(polygon: &[Leveled]) -> Vec<[Vec3; 3]> {
    let pairs = polygon.array_windows().skip(1);
    pairs
        .map(|[from, to]| [polygon[0].0, from.0, to.0])
        .collect()
}

impl LocatorKind {
    /// It puts colors or curves on surfaces instead of measuring one value.
    pub(super) fn is_drawn_on_surfaces(self) -> bool {
        self.draws_curves() || matches!(self, Self::DeviationMap | Self::ContactAnalysis)
    }
}

/// The fields of a kind that `is_drawn_on_surfaces`.
pub(super) fn painted_sections(
    kind: LocatorKind,
    options: &LocatorOptions,
    units: &UnitsOfMeasure,
) -> Vec<PanelSection> {
    match kind {
        LocatorKind::DeviationMap => map_sections(options, units),
        kind if kind.draws_curves() => surface_curve_sections(kind, options, units),
        _ => contact_sections(options, units),
    }
}

impl Locator {
    /// The bar with the colors of a map.
    pub(super) fn paint_legend(&self, units: &UnitsOfMeasure) -> Option<PaintLegend> {
        match self.kind {
            LocatorKind::DeviationMap => map_legend(&self.options, units),
            LocatorKind::ContactAnalysis => Some(contact_legend()),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests;
