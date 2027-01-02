// SPDX-License-Identifier: GPL-2.0-only
//! A surface from one or more generation curves that move along one rail or between two rails.
//!
//! Each generation curve stays at the place where it meets the rails, and the surface is measured
//! between the generation curves (#4251, #4405).

use super::{
    NurbsSurfacePatch, PrimarySurfaceError,
    basis::compress_knots,
    make_curves_compatible,
    rail_contacts::{RailPair, prepared_generations},
    rail_frames::{RailFrame, RailMotion},
    rail_shape::turned_to_distance,
};
use crate::surfacing::{
    MAX_DEGREE,
    align_rebuild::elevate_curve_degree,
    curves::NurbsCurve3D,
    fit_axis::{FitAxis, SURFACE_FIT_TOL_CM, transposed},
    section_along_rail::{SectionPoles, section_along_rail, weighted_place},
};

pub use super::rail_shape::{CurveSegments, RailShape, RailTransformControl, SingleRail};

/// The options of [`rail_surface_multi`].
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RailOptions {
    pub shape: RailShape,
    /// The smallest degree across the rails; a continuity on a rail needs its own rows there.
    pub fewest_degree: usize,
    /// The smallest number of spans along the rails; a crown needs rows that it can move.
    pub fewest_spans: usize,
}

/// Move `profile` along one rail, or between two rails.
///
/// Example:
/// ```ignore
/// let mono = rail_surface(&profile, &rail1, None)?;
/// let bi = rail_surface(&profile, &rail1, Some(&rail2))?;
/// ```
pub fn rail_surface(
    profile: &NurbsCurve3D,
    rail1: &NurbsCurve3D,
    rail2: Option<&NurbsCurve3D>,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let only = std::slice::from_ref(profile);
    rail_surface_multi(only, rail1, rail2, &RailOptions::default())
}

/// The surface through all `generations`, with U along them and V along the rails. One generation
/// curve moves along the complete rails; more of them limit the surface to the part between the
/// first and the last one.
///
/// Example:
/// ```ignore
/// let patch = rail_surface_multi(&[gen0, gen1], &rail1, Some(&rail2), &RailOptions::default())?;
/// ```
pub fn rail_surface_multi(
    generations: &[NurbsCurve3D],
    rail_1: &NurbsCurve3D,
    rail_2: Option<&NurbsCurve3D>,
    options: &RailOptions,
) -> Result<NurbsSurfacePatch, PrimarySurfaceError> {
    let shape = &options.shape;
    let curves = (generations.to_vec(), rail_1.clone(), rail_2.cloned());
    let (generations, first, second) = shape.prepared(curves).map_err(invalid)?;
    let pair = RailPair::new(&first, second.as_ref(), shape.single);
    let (rails, generations, contacts) =
        prepared_generations(&generations, pair).map_err(invalid)?;
    let generations = with_degree(generations, options.fewest_degree).map_err(invalid)?;
    let generations = make_curves_compatible(&generations)?;
    let motion = RailMotion::new(&rails, &contacts, shape.transform_control)?;
    let sections = MovedSections::new(&generations, motion).map_err(invalid)?;
    sections.surface(&rails.first, options).map_err(invalid)
}

fn invalid(cause: String) -> PrimarySurfaceError {
    PrimarySurfaceError::InvalidInput(cause)
}

fn with_degree(curves: Vec<NurbsCurve3D>, fewest: usize) -> Result<Vec<NurbsCurve3D>, String> {
    let fewest = fewest.min(MAX_DEGREE);
    let raised = curves.into_iter().map(|curve| match curve.degree < fewest {
        true => elevate_curve_degree(&curve, fewest),
        false => Ok(curve),
    });
    raised.collect()
}

/// The generation curves in the frames of the rails, and what is between them.
struct MovedSections {
    motion: RailMotion,
    section: FitAxis,
    /// The axis through the contacts, from 0 to 1; `None` for one generation curve.
    between: Option<FitAxis>,
    /// For each pole of the section: its places in the frames, with its weight.
    poles: Vec<Vec<[f64; 4]>>,
}

impl MovedSections {
    fn new(generations: &[NurbsCurve3D], motion: RailMotion) -> Result<Self, String> {
        let shape = &generations[0];
        let section = FitAxis::new(shape.degree, &shape.knots);
        let local =
            |(curve, at): (&NurbsCurve3D, &f64)| motion.frame(*at).map(|it| it.inside(curve));
        let rows = generations.iter().zip(motion.contacts());
        let rows = rows.map(local).collect::<Result<Vec<_>, _>>()?;
        let columns = transposed(&rows);
        let between = (rows.len() > 1).then(|| FitAxis::through(motion.shares()));
        let poles = match &between {
            Some(axis) => axis.solve_rows(columns)?,
            None => columns,
        };
        Ok(Self {
            motion,
            section,
            between,
            poles,
        })
    }

    /// The poles of the section at `t` of the first rail.
    fn at(&self, t: f64) -> Result<SectionPoles, String> {
        let frame = self.motion.frame(t)?;
        let share = self.motion.share(t);
        let place = |row: &Vec<[f64; 4]>| match &self.between {
            Some(axis) => weighted_place(axis, row, share),
            None => row[0],
        };
        let poles = self.poles.iter().map(place).collect();
        let poles = self.reaching(t, poles)?.into_iter();
        Ok(poles.map(|pole| frame.outside(pole)).collect())
    }

    /// The poles after the turn to the second rail, when the section keeps its size.
    fn reaching(&self, t: f64, poles: Vec<[f64; 4]>) -> Result<Vec<[f64; 4]>, String> {
        let Some((distance, is_trimmed)) = self.motion.reach(t)? else {
            return Ok(poles);
        };
        let places = poles.iter().map(|&[x, y, z, _]| [x, y, z]).collect();
        let weights = poles.iter().map(|pole| pole[3]).collect();
        let (degree, knots) = (self.section.degree, self.section.knots.clone());
        let curve = NurbsCurve3D::from_explicit(degree, places, Some(weights), knots)?;
        let turned = turned_to_distance(&curve, distance, is_trimmed)?;
        let weights = turned.weights.unwrap_or_else(|| vec![1.0; poles.len()]);
        let places = turned.control_points.into_iter().zip(weights);
        Ok(places
            .map(|([x, y, z], weight)| [x, y, z, weight])
            .collect())
    }

    fn surface(
        &self,
        rail: &NurbsCurve3D,
        options: &RailOptions,
    ) -> Result<NurbsSurfacePatch, String> {
        let along = match options.fewest_spans {
            0 => part_of_rail(rail, self.motion.range(), self.motion.follows_tangent()),
            spans => uniform_part(self.motion.range(), spans),
        };
        let at = |t: f64| self.at(t);
        let made = section_along_rail(along, &self.section, SURFACE_FIT_TOL_CM, &at)?.patch;
        section_along_u(made)?.normalized_domain()
    }
}

/// The degree and the knots of the rail between two of its places. The tangent of a rail is one
/// time less smooth at a knot than the rail, thus a frame that follows it needs one more knot there.
fn part_of_rail(rail: &NurbsCurve3D, [start, end]: [f64; 2], follows_tangent: bool) -> FitAxis {
    let is_inside = |knot: &&f64| {
        let near = crate::tolerances::CURVE_PARAM_KNOT_TOL;
        **knot > start + near && **knot < end - near
    };
    let mut knots = vec![start; rail.degree + 1];
    let inner: Vec<f64> = rail
        .knots
        .iter()
        .copied()
        .filter(|knot| is_inside(&knot))
        .collect();
    let (places, counts) = compress_knots(&inner);
    for (place, count) in places.into_iter().zip(counts) {
        let count = (count + usize::from(follows_tangent)).min(rail.degree);
        knots.extend(vec![place; count]);
    }
    knots.extend(vec![end; rail.degree + 1]);
    FitAxis::new(rail.degree, &knots)
}

fn uniform_part([start, end]: [f64; 2], spans: usize) -> FitAxis {
    let unit = FitAxis::uniform(3, spans);
    let knots = unit.knots.iter().map(|at| start + at * (end - start));
    FitAxis::new(unit.degree, &knots.collect::<Vec<_>>())
}

/// The fit has the rail along U, and a rail surface has it along V.
fn section_along_u(made: NurbsSurfacePatch) -> Result<NurbsSurfacePatch, String> {
    let (grid, weights) = (transposed(&made.cv_grid), made.weights.as_deref());
    let turned = weights.map(|rows| {
        let column = |v: usize| rows.iter().map(|row| row[v]).collect();
        (0..rows[0].len()).map(column).collect()
    });
    let (u, v) = (made.v_knots, made.u_knots);
    let patch = NurbsSurfacePatch::new(made.v_degree, made.u_degree, u, v, grid, turned);
    patch.map_err(|cause| cause.to_string())
}

impl RailFrame {
    /// The poles of `curve` in this frame, with their weights.
    fn inside(&self, curve: &NurbsCurve3D) -> Vec<[f64; 4]> {
        let weight = |index: usize| curve.weights.as_ref().map_or(1.0, |all| all[index]);
        let poles = curve.control_points.iter().enumerate();
        poles
            .map(|(index, pole)| {
                let [x, y, z] = self.local(*pole);
                [x, y, z, weight(index)]
            })
            .collect()
    }

    /// The pole in space, multiplied by its weight.
    fn outside(&self, [x, y, z, weight]: [f64; 4]) -> [f64; 4] {
        let [x, y, z] = self.world([x, y, z]);
        [x * weight, y * weight, z * weight, weight]
    }
}

#[cfg(test)]
#[path = "rail_tests.rs"]
mod tests;
