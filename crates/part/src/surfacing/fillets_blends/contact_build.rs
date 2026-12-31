// SPDX-License-Identifier: GPL-2.0-only
//! The surface of a fillet that starts at a contact line, and what the user must know of it (#4405).

use super::super::primary_surfaces::{NurbsSurfacePatch, skin_surface, skin_surface_at};
use super::super::trim_extend::transpose_patch;
use super::fillet_contact::{ContactTrace, FilletContact};
use super::fillet_solver::FilletStation;
use super::surface_fillet::{FilletTrimType, SurfaceFilletSpec, build_fillet_section};
use crate::tolerances;

/// The number of sections doubles until the edges are near enough to their surfaces.
const MOST_SECTIONS: usize = 257;
/// tol:contact - 5e-5 cm between an edge of the fillet and its contact line.
const MOST_GAP_CM: f64 = 0.5 * tolerances::PLANARITY_SEW_TOL;

/// What the result of a fillet with a contact line does not have of the request.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContactResult {
    /// The part of the contact line that has a fillet, as fractions of its length.
    pub part: [f64; 2],
    /// The two surfaces are trimmed. A fillet that ends inside a surface cannot divide it.
    pub is_trimmed: bool,
}

/// The used part of the contact line; `None` for a fillet that has a radius.
///
/// # Example
/// `let part = contact_result(&spec)?.map(|result| result.part);`
pub fn contact_result(spec: &SurfaceFilletSpec) -> Result<Option<ContactResult>, String> {
    let Some(contact) = &spec.contact else {
        return Ok(None);
    };
    let trace = ContactTrace::new([&spec.surface_a, &spec.surface_b], contact)?;
    let run = trace.run()?;
    let (_, ends) = trace.stations(&run, 2)?;
    Ok(Some(ContactResult {
        part: run.part,
        is_trimmed: spec.trim_type == FilletTrimType::Automatic && divides_both(spec, &ends),
    }))
}

/// The two contact lines go from edge to edge of their surfaces.
pub(super) fn divides_both(spec: &SurfaceFilletSpec, stations: &[FilletStation]) -> bool {
    let ends = [stations.first(), stations.last()].into_iter().flatten();
    ends.into_iter().all(|end| {
        is_at_edge(&spec.surface_a, (end.ua, end.va))
            && is_at_edge(&spec.surface_b, (end.ub, end.vb))
    })
}

fn is_at_edge(surface: &NurbsSurfacePatch, (u, v): (f64, f64)) -> bool {
    let touches = |at: f64, (first, last): (f64, f64)| {
        (at - first).min(last - at) <= tolerances::COARSE_SOLVER_TOL * (last - first)
    };
    touches(u, surface.u_domain()) || touches(v, surface.v_domain())
}

pub(super) fn build_contact_fillet(
    spec: &SurfaceFilletSpec,
    contact: &FilletContact,
) -> Result<(NurbsSurfacePatch, Vec<FilletStation>), String> {
    let trace = ContactTrace::new([&spec.surface_a, &spec.surface_b], contact)?;
    let run = trace.run()?;
    let mut count = spec.u_samples.max(4);
    loop {
        let (places, stations) = trace.stations(&run, count)?;
        let steps = contact.follows_line.then(|| parts_of(&places));
        let fillet = skin_stations(spec, &stations, run.signs, steps.as_deref())?;
        let gap = trace.largest_gap(&fillet, between(&fillet, &places));
        if gap <= MOST_GAP_CM {
            return Ok((fillet, stations));
        }
        count = more_sections(count, gap)?;
    }
}

/// The next number of sections for a fillet that is `gap` cm from its contact line.
fn more_sections(count: usize, gap: f64) -> Result<usize, String> {
    let next = 2 * count - 1;
    match next <= MOST_SECTIONS {
        true => Ok(next),
        false => Err(format!(
            "the fillet with {count} sections is {gap:.3e} cm from its contact line: \
             expected at most {MOST_GAP_CM:.0e} cm"
        )),
    }
}

/// The surface through the sections, which are at `steps` when it is there.
fn skin_stations(
    spec: &SurfaceFilletSpec,
    stations: &[FilletStation],
    signs: (f64, f64),
    steps: Option<&[f64]>,
) -> Result<NurbsSurfacePatch, String> {
    let sections = stations.iter();
    let sections = sections.map(|it| build_fillet_section(spec, it, signs.0, signs.1));
    let sections: Vec<_> = sections.collect::<Result<_, _>>()?;
    let skin = match steps {
        Some(steps) => skin_surface_at(&sections, steps),
        None => skin_surface(&sections),
    };
    let skin = skin.map_err(|cause| cause.to_string())?;
    transpose_patch(&skin).map_err(|cause| cause.to_string())
}

/// The places as parts of the distance from the first one to the last one.
fn parts_of(places: &[f64]) -> Vec<f64> {
    let (first, last) = (places[0], places[places.len() - 1]);
    let part = |place: &f64| (place - first) / (last - first);
    places.iter().map(part).collect()
}

/// Parameters of the fillet, and a place on the contact line near each of them.
fn between(fillet: &NurbsSurfacePatch, places: &[f64]) -> impl Iterator<Item = (f64, f64)> {
    let (first, last) = fillet.u_domain();
    let steps = 2 * (places.len() - 1);
    let place = move |i: usize| {
        let near = places[i / 2];
        if i % 2 == 0 {
            return near;
        }
        0.5 * (near + places[i / 2 + 1])
    };
    let places: Vec<f64> = (0..=steps).map(place).collect();
    let along = (0..=steps).map(move |i| first + (last - first) * i as f64 / steps as f64);
    along.zip(places)
}
