// SPDX-License-Identifier: GPL-2.0-only
//! One surface from a section that moves along a rail: flanges, fillets, and tubes. The tool gives
//! the section at each place of the rail, and the surface is measured between the places (#4405).

use super::{
    fit_axis::{FitAxis, transposed},
    primary_surfaces::{
        NurbsSurfacePatch,
        basis::{basis_functions, find_span},
    },
};
use crate::vec3;
use std::{cell::RefCell, collections::BTreeMap};

/// Places across the section where the surface is measured.
const ACROSS: [f64; 5] = [0.0, 0.25, 0.5, 0.75, 1.0];

/// The poles of a section, each multiplied by its weight, and the weight.
pub(super) type SectionPoles = Vec<[f64; 4]>;
type SectionAt<'a> = dyn Fn(f64) -> Result<SectionPoles, String> + 'a;

/// A pole without an influence of a weight.
pub(super) fn plain_pole([x, y, z]: [f64; 3]) -> [f64; 4] {
    [x, y, z, 1.0]
}

/// A surface from `section_along_rail`, and the places of the rail where it is exact.
#[derive(Debug)]
pub(super) struct RailSurface {
    pub(super) patch: NurbsSurfacePatch,
    pub(super) places: Vec<f64>,
}

/// The surface with the rail along U and the section along V. `rail` has the degree and the knots
/// to start with; it gets more spans while the surface is more than `limit` cm from the sections.
/// Each section has the degree and the knots of `section`.
///
/// # Example
/// ```ignore
/// let ends = |t| Ok(vec![plain_pole(start(t)), plain_pole(end(t))]);
/// let ruled = section_along_rail(rail, &straight, SURFACE_FIT_TOL_CM, &ends)?.patch;
/// ```
pub(super) fn section_along_rail(
    mut rail: FitAxis,
    section: &FitAxis,
    limit: f64,
    section_at: &SectionAt<'_>,
) -> Result<RailSurface, String> {
    let solved = SolvedSections::new(section_at);
    let section_at = |t: f64| solved.at(t);
    loop {
        let patch = through_sections(&rail, section, &section_at)?;
        let is_far = |t: f64| Ok(gap_from(&patch, section, t, &section_at(t)?)? > limit);
        let far = rail.far_spans(&is_far)?;
        if !far.contains(&true) {
            let places = rail.places();
            return Ok(RailSurface { patch, places });
        }
        rail = rail.refined(&far, limit)?;
    }
}

/// Each section is solved one time: a refinement uses the places of the fit before it, and its new
/// places are probes of that fit.
struct SolvedSections<'a> {
    solve: &'a SectionAt<'a>,
    known: RefCell<BTreeMap<u64, SectionPoles>>,
}

impl<'a> SolvedSections<'a> {
    fn new(solve: &'a SectionAt<'a>) -> Self {
        let known = RefCell::default();
        Self { solve, known }
    }

    fn at(&self, t: f64) -> Result<SectionPoles, String> {
        if let Some(poles) = self.known.borrow().get(&t.to_bits()) {
            return Ok(poles.clone());
        }
        let poles = (self.solve)(t)?;
        self.known.borrow_mut().insert(t.to_bits(), poles.clone());
        Ok(poles)
    }
}

fn through_sections(
    rail: &FitAxis,
    section: &FitAxis,
    section_at: &SectionAt<'_>,
) -> Result<NurbsSurfacePatch, String> {
    let places = rail.places().into_iter();
    let sections = places.map(section_at).collect::<Result<Vec<_>, _>>()?;
    // The solution of weights that are all 1 is not exactly 1.
    let is_rational = sections.iter().flatten().any(|pole| pole[3] != 1.0);
    let net = transposed(&rail.solve_rows(transposed(&sections))?);
    let (poles, weights) = poles_and_weights(&net, is_rational);
    let (u, v) = (rail.knots.clone(), section.knots.clone());
    NurbsSurfacePatch::new(rail.degree, section.degree, u, v, poles, weights)
        .map_err(|cause| cause.to_string())
}

type PolesAndWeights = (Vec<Vec<[f64; 3]>>, Option<Vec<Vec<f64>>>);

fn poles_and_weights(net: &[SectionPoles], is_rational: bool) -> PolesAndWeights {
    let place = |pole: &[f64; 4]| match is_rational {
        true => place_of(*pole),
        false => [pole[0], pole[1], pole[2]],
    };
    let poles = net.iter().map(|row| row.iter().map(place).collect());
    let weights = net
        .iter()
        .map(|row| row.iter().map(|pole| pole[3]).collect());
    (poles.collect(), is_rational.then(|| weights.collect()))
}

fn place_of([x, y, z, weight]: [f64; 4]) -> [f64; 3] {
    vec3::scale([x, y, z], 1.0 / weight)
}

/// The largest distance in cm between the surface at `t` and the section that it must have there.
fn gap_from(
    fit: &NurbsSurfacePatch,
    section: &FitAxis,
    t: f64,
    wanted: &[[f64; 4]],
) -> Result<f64, String> {
    let (first, last) = fit.v_domain();
    let gap = |share: f64| {
        let v = first + (last - first) * share;
        vec3::dist(fit.eval(t, v), place_of(weighted_place(section, wanted, v)))
    };
    let gaps = ACROSS.map(gap);
    match gaps.iter().all(|gap| gap.is_finite()) {
        true => Ok(gaps.into_iter().fold(0.0, f64::max)),
        false => Err(format!(
            "section at {t} of the rail: expected finite places, got {wanted:?}"
        )),
    }
}

/// The point at `t` of the curve with these poles, multiplied by its weight, and the weight.
pub(super) fn weighted_place(axis: &FitAxis, poles: &[[f64; 4]], t: f64) -> [f64; 4] {
    let span = find_span(poles.len(), axis.degree, t, &axis.knots);
    let basis = basis_functions(span, t, axis.degree, &axis.knots);
    let near = &poles[span - axis.degree..];
    let sum = |part: usize| basis.iter().zip(near).map(|(b, pole)| b * pole[part]).sum();
    [sum(0), sum(1), sum(2), sum(3)]
}

#[cfg(test)]
#[path = "section_along_rail_tests.rs"]
mod tests;
