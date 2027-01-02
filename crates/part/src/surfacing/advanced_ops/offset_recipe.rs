// SPDX-License-Identifier: GPL-2.0-only
//! How an offset surface is made: its structure, its accuracy and its side (#4405).

use super::{
    offset_edges::with_accurate_edges,
    offset_fit::{FitLimits, axes_of, fit_once, fit_over},
    planar_offset::{OffsetDistances, OffsetRule},
};
use crate::surfacing::{
    fit_axis::{FitAxis, SURFACE_FIT_TOL_CM},
    primary_surfaces::{NurbsSurfacePatch, basis::greville_abscissae},
};
use serde::{Deserialize, Serialize};

/// The smallest length that the contract permits for a span: 0.001 mm.
pub(crate) const LEAST_SPAN_CM: f64 = 1.0e-4; // tol:surface-fit — smallest `minSpanLength`

/// Why an offset with a distance for each corner refuses its source.
pub(crate) const TRIMMED_SOURCE: &str = "Trimmed surfaces are not supported";

/// The place of a corner distance in a request, before its number.
const CORNER_PLACE: &str = "cornerDistances/";

/// With Edge Accuracy, an edge of an automatic offset has this part of the permitted deviation.
const EDGE_SHARE: f64 = 0.1;

/// The structure of an offset surface.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", rename_all_fields = "camelCase")]
pub enum OffsetMode {
    /// Divide the spans until the offset is within `tolerance` cm. No new span is shorter than
    /// `min_span` cm.
    Automatic { tolerance: f64, min_span: f64 },
    /// Move each control point along the normal of the source, and keep its weight.
    CvOffset,
    /// The given degree and number of equal spans in U and in V.
    Explicit {
        degrees: [usize; 2],
        spans: [usize; 2],
    },
    /// The degrees and the knots of the source, through the exact offset at one place for each pole.
    Original,
}

/// The options of an offset besides its distance. The default is an offset from before the options.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct OffsetRecipe {
    /// Without a mode the offset is automatic within 0.01 mm, with the smallest permitted spans.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mode: Option<OffsetMode>,
    /// The offset goes to the other side of the source.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub flipped: bool,
    /// Offset the complete surface of a trimmed source.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub full_surface: bool,
    /// Keep the edges nearer to the exact offset than the interior.
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub edge_accuracy: bool,
    /// The distances in cm at the corners (U min, V min), (U max, V min), (U max, V max) and
    /// (U min, V max), in place of the one distance. The source has no trims.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub corners: Option<[f64; 4]>,
}

impl OffsetRecipe {
    /// True when the recipe has no option, thus a file does not need it.
    ///
    /// Example: `assert!(OffsetRecipe::default().is_plain());`
    pub fn is_plain(&self) -> bool {
        *self == Self::default()
    }

    /// The mode, also for an offset from before the modes.
    pub(crate) fn effective_mode(&self) -> OffsetMode {
        self.mode.unwrap_or(OffsetMode::Automatic {
            tolerance: SURFACE_FIT_TOL_CM,
            min_span: LEAST_SPAN_CM,
        })
    }

    /// The mode to store. The sizes of an offset from before the modes give no mode, thus the same
    /// offset always has the same recipe.
    ///
    /// Example: `assert_eq!(OffsetRecipe::stored(OffsetRecipe::default().effective_mode()), None);`
    pub(crate) fn stored(mode: OffsetMode) -> Option<OffsetMode> {
        let is_plain = match mode {
            OffsetMode::Automatic {
                tolerance,
                min_span,
            } => same_size(tolerance, SURFACE_FIT_TOL_CM) && same_size(min_span, LEAST_SPAN_CM),
            _ => false,
        };
        (!is_plain).then_some(mode)
    }

    /// Offset `source` by `distance` cm along its normal.
    ///
    /// Example: `let offset = OffsetRecipe::default().offset(&patch, 0.5)?;`
    pub fn offset(
        &self,
        source: &NurbsSurfacePatch,
        distance: f64,
    ) -> Result<NurbsSurfacePatch, String> {
        let rule = self.rule(source, distance)?;
        match (self.effective_mode(), self.edge_accuracy) {
            (mode @ OffsetMode::Automatic { .. }, _) | (mode, false) => {
                self.fit(source, &rule, mode)
            }
            (mode, true) => {
                let made = self.fit(source, &rule, mode)?;
                with_accurate_edges(made, &|u, v| rule.point(u, v))
            }
        }
    }

    fn follow_corner(&mut self, corner: &str, cm: f64) -> bool {
        let corner = self.corners.as_mut().zip(corner.parse().ok());
        let distance = corner.and_then(|(corners, index): (_, usize)| corners.get_mut(index));
        distance.map(|distance| *distance = cm).is_some()
    }

    /// Refuse a trimmed source for an offset with a distance for each corner: a trim can remove them.
    ///
    /// Example: `recipe.require_untrimmed(base_body.is_some())?;`
    pub(crate) fn require_untrimmed(&self, is_trimmed: bool) -> Result<(), String> {
        match self.corners.is_some() && is_trimmed {
            true => Err(TRIMMED_SOURCE.into()),
            false => Ok(()),
        }
    }

    /// The place of the exact offset over the parameters `uv` of the source.
    ///
    /// Example: `let place = recipe.exact_point(&patch, 0.5, [0.0, 1.0])?;`
    pub fn exact_point(
        &self,
        source: &NurbsSurfacePatch,
        distance: f64,
        [u, v]: [f64; 2],
    ) -> Result<[f64; 3], String> {
        self.rule(source, distance)?.point(u, v)
    }

    fn rule<'a>(
        &self,
        source: &'a NurbsSurfacePatch,
        distance: f64,
    ) -> Result<OffsetRule<'a>, String> {
        let side = if self.flipped { -1.0 } else { 1.0 };
        let distances = match self.corners {
            None => OffsetDistances::Constant(side * distance),
            Some(corners) => OffsetDistances::Corners(corners.map(|corner| side * corner)),
        };
        OffsetRule::new(source, distances)
    }

    fn fit(
        &self,
        source: &NurbsSurfacePatch,
        rule: &OffsetRule<'_>,
        mode: OffsetMode,
    ) -> Result<NurbsSurfacePatch, String> {
        let point_at = |u: f64, v: f64| rule.point(u, v);
        match mode {
            OffsetMode::Automatic {
                tolerance,
                min_span,
            } => fit_over(source, self.limits(tolerance, min_span), &point_at),
            OffsetMode::CvOffset => moved_poles(source, rule),
            OffsetMode::Explicit { degrees, spans } => {
                fit_once(&explicit_axes(source, degrees, spans), &point_at)
            }
            OffsetMode::Original => fit_once(&axes_of(source), &point_at),
        }
    }

    /// Give the size `name` of a request its current value in cm. False for another name.
    ///
    /// Example: `recipe.follow("deviationTolerance", 0.01);`
    pub(crate) fn follow(&mut self, name: &str, cm: f64) -> bool {
        match name.strip_prefix(CORNER_PLACE) {
            Some(corner) => self.follow_corner(corner, cm),
            None => self.follow_mode(name, cm),
        }
    }

    fn follow_mode(&mut self, name: &str, cm: f64) -> bool {
        let OffsetMode::Automatic {
            mut tolerance,
            mut min_span,
        } = self.effective_mode()
        else {
            return false;
        };
        let size = match name {
            "deviationTolerance" => &mut tolerance,
            "minSpanLength" => &mut min_span,
            _ => return false,
        };
        *size = cm;
        self.mode = Self::stored(OffsetMode::Automatic {
            tolerance,
            min_span,
        });
        true
    }

    fn limits(&self, tolerance: f64, min_span: f64) -> FitLimits {
        let share = if self.edge_accuracy { EDGE_SHARE } else { 1.0 };
        FitLimits {
            tolerance,
            edge_tolerance: share * tolerance,
            min_span,
        }
    }
}

/// A change of units can change the last digits of a size.
fn same_size(a: f64, b: f64) -> bool {
    (a - b).abs() <= 8.0 * f64::EPSILON * b
}

/// The axes keep the domain of the source, thus its trims stay valid on the offset.
fn explicit_axes(
    source: &NurbsSurfacePatch,
    degrees: [usize; 2],
    spans: [usize; 2],
) -> [FitAxis; 2] {
    let axis = |index: usize, (start, end): (f64, f64)| {
        let unit = FitAxis::uniform(degrees[index], spans[index]);
        let knots: Vec<f64> = unit.knots.iter().map(|t| place(*t, start, end)).collect();
        FitAxis::new(degrees[index], &knots)
    };
    [axis(0, source.u_domain()), axis(1, source.v_domain())]
}

/// The two ends are exact, because the trims compare them with the domain of the source.
fn place(share: f64, start: f64, end: f64) -> f64 {
    match share {
        1.0 => end,
        _ => start + (end - start) * share,
    }
}

fn moved_poles(
    source: &NurbsSurfacePatch,
    rule: &OffsetRule<'_>,
) -> Result<NurbsSurfacePatch, String> {
    let at_u = greville_abscissae(source.poles_u(), source.u_degree, &source.u_knots);
    let at_v = greville_abscissae(source.poles_v(), source.v_degree, &source.v_knots);
    let mut moved = source.clone();
    for (row, u) in moved.cv_grid.iter_mut().zip(at_u) {
        for (pole, v) in row.iter_mut().zip(&at_v) {
            *pole = rule.moved(*pole, u, *v)?;
        }
    }
    Ok(moved)
}

#[cfg(test)]
#[path = "offset_recipe_tests.rs"]
mod tests;
