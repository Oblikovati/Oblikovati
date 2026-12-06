// SPDX-License-Identifier: GPL-2.0-only
//! Permanent sketch, entity, constraint, and dimension-name reservation marks.

pub(crate) mod dimension_names;
pub(crate) mod sketch_constraints;
pub(crate) mod sketch_ids;

pub use dimension_names::SketchDimensionNameReservations;
pub use sketch_constraints::{
    SketchConstraintReservationError, SketchConstraintReservations, require_sketch_namespace,
};
pub use sketch_ids::SketchReservationMarks;
