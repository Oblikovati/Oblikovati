// SPDX-License-Identifier: GPL-2.0-only
//! The surface of a fillet that starts at a contact line, and what the user must know of it (#4405).

use super::super::{
    fit_axis::FitAxis, primary_surfaces::NurbsSurfacePatch, section_along_rail::section_along_rail,
};
use super::fillet_contact::{ContactTrace, FilletContact};
use super::fillet_solver::FilletStation;
use super::surface_fillet::{FilletPath, FilletTrimType, SurfaceFilletSpec, build_fillet_section};
use crate::tolerances::{self, CONTACT_FIT_TOL_CM};
use std::{cell::RefCell, collections::BTreeMap};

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
    let ends = [trace.station_at(&run, 0.0)?, trace.station_at(&run, 1.0)?];
    Ok(Some(ContactResult {
        part: run.part,
        is_trimmed: spec.trim_type == FilletTrimType::Automatic && divides_both(spec, &ends),
    }))
}

/// `count` parts from 0 to 1.
fn equal_parts(count: usize) -> Vec<f64> {
    let last = (count - 1) as f64;
    (0..count).map(|i| i as f64 / last).collect()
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

/// The section moves along the contact line, with a station at each place where the fit is exact.
/// The trim of the two surfaces uses the same stations, thus it follows a strongly curved line.
pub(super) fn build_contact_fillet(
    spec: &SurfaceFilletSpec,
    contact: &FilletContact,
) -> Result<(NurbsSurfacePatch, FilletPath), String> {
    let trace = ContactTrace::new([&spec.surface_a, &spec.surface_b], contact)?;
    let run = trace.run()?;
    let solved = RefCell::new(BTreeMap::new());
    let section_at = |part: f64| {
        let station = trace.station_at(&run, part)?;
        solved.borrow_mut().insert(part.to_bits(), station);
        build_fillet_section(spec, &station, run.signs.0, run.signs.1)
    };
    let first = section_at(0.0)?;
    let section = FitAxis::new(first.degree, &first.knots);
    let rail = FitAxis::through(equal_parts(spec.u_samples.max(4)));
    let poles_at = |part: f64| Ok(section_at(part)?.to_homogeneous());
    let fillet = section_along_rail(rail, &section, CONTACT_FIT_TOL_CM, &poles_at)?;
    let path = path_at(fillet.places, &solved.into_inner());
    Ok((fillet.patch, path))
}

/// The solved stations at the places where the fillet is exact.
fn path_at(places: Vec<f64>, solved: &BTreeMap<u64, FilletStation>) -> FilletPath {
    let station = |place: &f64| solved.get(&place.to_bits()).copied();
    let stations = places.iter().filter_map(station).collect();
    FilletPath { places, stations }
}
