// SPDX-License-Identifier: GPL-2.0-only
//! The rule for a new geometric relation: a tool and a program give the same answer (#4430).

use crate::workspace_sketch_commit::sketch_error;
use oblikovati_api::{
    types::{
        GEO_CONSTRAINT_FIX, GEO_CONSTRAINT_GROUND, GEO_CONSTRAINT_SMOOTH, GEO_CONSTRAINT_SYMMETRY,
    },
    wire::{AddConstraintArgs, AddConstraintResult},
};
use oblikovati_foundation::DomainError;
use oblikovati_part::PartDocument;
use oblikovati_sketch::DocumentSketchId;

/// Add the constraint of a tool. The refusal tells when fixed geometry is the cause, because then the
/// user must select other geometry.
pub(crate) fn add_new_constraint(
    part: &mut PartDocument,
    sketch: DocumentSketchId,
    request: &AddConstraintArgs,
) -> Result<(), DomainError> {
    let is_fixed = has_only_fixed_geometry(part, sketch, request)?;
    match part.add_new_sketch_constraint(sketch, request) {
        Ok(_) if is_fixed && !is_useful_when_fixed(request) => Err(fixed_geometry(request)),
        Ok(_) => Ok(()),
        Err(cause) if !is_fixed || cause.to_string().contains("already exists") => Err(cause),
        Err(_) => Err(fixed_geometry(request)),
    }
}

/// Add the constraint of a program. It refuses fixed geometry as a tool does, but a constraint that
/// the sketch already has gives its index and no error.
pub(crate) fn add_program_constraint(
    part: &mut PartDocument,
    sketch: DocumentSketchId,
    request: &AddConstraintArgs,
) -> Result<AddConstraintResult, DomainError> {
    let is_fixed = has_only_fixed_geometry(part, sketch, request)? && !repeats_the_hold(request);
    let placed = part.sketches().get(sketch).map_err(sketch_error)?;
    let known = placed.geometry().geometric_constraints().count() as i64;
    match part.add_sketch_constraint(sketch, request) {
        Ok(reply) if is_fixed && reply.index >= known && !is_useful_when_fixed(request) => {
            Err(fixed_geometry(request))
        }
        Err(_) if is_fixed => Err(fixed_geometry(request)),
        other => other,
    }
}

/// A program often fixes the first corner of its geometry, or joins two lines there. At the origin the
/// sketch holds that point already, and what the program asks for is true (#4436).
fn repeats_the_hold(request: &AddConstraintArgs) -> bool {
    let is_fix = request.kind == GEO_CONSTRAINT_FIX.0 || request.kind == GEO_CONSTRAINT_GROUND.0;
    is_fix || matches!(request.entities.as_deref(), Some([first, second]) if first == second)
}

fn has_only_fixed_geometry(
    part: &PartDocument,
    sketch: DocumentSketchId,
    request: &AddConstraintArgs,
) -> Result<bool, DomainError> {
    let entities = request.entities.as_deref().unwrap_or_default();
    let placed = part.sketches().get(sketch).map_err(sketch_error)?;
    Ok(placed.has_only_fixed_geometry(moved_by(request, entities)))
}

/// Fix does not hold the shape of a spline, thus Smooth can still say something about it. Each other
/// relation of fixed geometry changes nothing, also when the geometry satisfies it.
fn is_useful_when_fixed(request: &AddConstraintArgs) -> bool {
    request.kind == GEO_CONSTRAINT_SMOOTH.0
}

fn fixed_geometry(request: &AddConstraintArgs) -> DomainError {
    let entities = request.entities.as_deref().unwrap_or_default();
    let subject = format!("sketch constraint {:?} of {entities:?}", request.kind);
    crate::workspace_tool_commit::domain_err(&subject, FIXED_GEOMETRY)
}

/// The geometry that the relation moves. The axis of Symmetric comes last; the user compares the
/// other two with it, thus it must not move to them (symmetric-02).
fn moved_by<'a>(request: &AddConstraintArgs, entities: &'a [u64]) -> &'a [u64] {
    match entities {
        [first_two @ .., _axis] if request.kind == GEO_CONSTRAINT_SYMMETRY.0 => first_two,
        all => all,
    }
}

const FIXED_GEOMETRY: &str =
    "free geometry; a constraint cannot change reference or fixed geometry";
