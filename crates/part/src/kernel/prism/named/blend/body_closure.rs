// SPDX-License-Identifier: GPL-2.0-only
//! The solids and shells of a body are closed and have one orientation (#4430).
//!
//! The analyzer of the kernel examines each face again for this. A join of a plate with 100
//! bosses then used more than half of its time for faces that the join did not change.
use martensite_tkbrep::topods::{self, Shape};
use martensite_tkernel::standard::Failure;
use martensite_tkg3d::top_abs::ShapeEnum;
use martensite_tktopalgo::brep_check::{
    BRepCheckAnalyzer, BRepCheckResult, BRepCheckShell, BRepCheckSolid, BRepCheckStatus,
    ListOfStatus,
};

use super::solid_boolean::entities;

/// Refuse a body with a solid or a shell that is open, disconnected, or badly oriented. The caller
/// examines the faces.
///
/// # Errors
/// Names `context` when the kernel cannot examine the body or finds a defect.
pub(super) fn require_closed_solids(body: &Shape, context: &str) -> Result<(), String> {
    let solids = entities(body, ShapeEnum::Solid)?;
    let failed = |cause: Failure| format!("{context}: expected topological validity: {cause}");
    for solid in &solids {
        if !is_closed_solid(solid, &entities(solid, ShapeEnum::Shell)?).map_err(failed)? {
            return Err(format!(
                "{context}: expected a topologically valid B-rep solid"
            ));
        }
    }
    if solids.is_empty() {
        return Err(format!("{context}: expected at least one solid, found 0"));
    }
    Ok(())
}

/// Refuse a body with a defect in the topology of a solid, a shell, a face, a wire, or an edge.
///
/// # Errors
/// Names `context` when the kernel cannot examine the body or finds a defect.
pub(super) fn require_valid_topology(body: &Shape, context: &str) -> Result<(), String> {
    let parallel = crate::kernel::checked_shape::kernel_parallel_enabled();
    let valid = BRepCheckAnalyzer::new(body, false, parallel, false)
        .and_then(|checker| checker.is_valid())
        .map_err(|cause| format!("{context}: expected topological validity: {cause}"))?;
    valid
        .then_some(())
        .ok_or_else(|| format!("{context}: expected a topologically valid B-rep solid"))
}

fn is_closed_solid(solid: &Shape, shells: &[Shape]) -> Result<bool, Failure> {
    if !is_free_of_defects(&BRepCheckSolid::new(&topods::solid(solid)?)?.status()?) {
        return Ok(false);
    }
    for shell in shells {
        let checker = BRepCheckShell::new(&topods::shell(shell)?)?;
        checker.in_context(solid)?;
        let in_solid = checker.status_on_shape_of(solid)?;
        if !is_free_of_defects(&checker.status()?) || !is_free_of_defects(&in_solid) {
            return Ok(false);
        }
    }
    Ok(true)
}

fn is_free_of_defects(found: &ListOfStatus) -> bool {
    let mut found = found.iter();
    found.all(|status| *status == BRepCheckStatus::NoError)
}

#[cfg(test)]
#[path = "body_closure_tests.rs"]
mod tests;
