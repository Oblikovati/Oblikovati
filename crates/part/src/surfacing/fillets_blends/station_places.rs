// SPDX-License-Identifier: GPL-2.0-only
//! Where the sections of a fillet are. A radius law has positions along the length, but the solver
//! moves along the parameter of a surface, which is not proportional to the length (#4405).

use super::fillet_solver::FilletStation;
use super::measured_radius::{interpolate, length_fractions};
use super::radius_law::FilletRadiusLaw;

/// A uniform section nearer than this part of a step to a section of the law is not necessary.
const NEAR: f64 = 0.4;

/// One section: the parameter of the surface, and the position from 0 to 1 along the length.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct StationPlace {
    pub(super) t: f64,
    pub(super) position: f64,
}

/// `count` sections, before the length is known.
pub(super) fn uniform(count: usize) -> Vec<StationPlace> {
    let part = |i: usize| i as f64 / (count - 1) as f64;
    let place = |i| StationPlace {
        t: part(i),
        position: part(i),
    };
    (0..count).map(place).collect()
}

/// The places after a trace gave the length. Each position of the law gets a section, thus the
/// fillet has exactly the radius of the law there.
pub(super) fn along_length(
    law: &FilletRadiusLaw,
    count: usize,
    places: &[StationPlace],
    stations: &[FilletStation],
) -> Vec<StationPlace> {
    let lengths = length_fractions(&stations.iter().map(FilletStation::apex).collect::<Vec<_>>());
    let ts: Vec<f64> = places.iter().map(|place| place.t).collect();
    let mut all = law_sections(law, &lengths, &ts);
    let kept = far_from(&all, uniform(count));
    all.extend(kept.map(|t| StationPlace {
        t,
        position: interpolate(&ts, &lengths, t),
    }));
    all.sort_by(|a, b| a.t.total_cmp(&b.t));
    all
}

/// One section for each position of the law between the ends.
fn law_sections(law: &FilletRadiusLaw, lengths: &[f64], ts: &[f64]) -> Vec<StationPlace> {
    let inner = law.positions().into_iter().filter(|p| 0.0 < *p && *p < 1.0);
    let place = |position| StationPlace {
        t: interpolate(lengths, ts, position),
        position,
    };
    inner.map(place).collect()
}

/// The two ends of the fillet, and each uniform section that is not near a section of the law.
fn far_from(own: &[StationPlace], uniform: Vec<StationPlace>) -> impl Iterator<Item = f64> + use<> {
    let step = NEAR / (uniform.len() - 1) as f64;
    let own: Vec<f64> = own.iter().map(|own| own.t).collect();
    let is_far = move |t: &f64| own.iter().all(|own| (own - t).abs() > step);
    let ts = uniform.into_iter().map(|it| it.t);
    ts.filter(move |t| *t == 0.0 || *t == 1.0 || is_far(t))
}

/// The two traces have the same sections.
pub(super) fn is_settled(before: &[StationPlace], after: &[StationPlace]) -> bool {
    let near = |(a, b): (&StationPlace, &StationPlace)| {
        (a.t - b.t).abs().max((a.position - b.position).abs()) < crate::tolerances::FINE_NUMERIC_TOL
    };
    before.len() == after.len() && before.iter().zip(after).all(near)
}
