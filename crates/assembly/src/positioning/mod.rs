// SPDX-License-Identifier: GPL-2.0-only
//! The placements of the components from the constraints and the joints (ADR-0050, #4380).
//!
//! A relationship becomes equations between the exact geometry of two components. The shared
//! solver finds the placements, and the null space of the derivatives gives the remaining freedom.

mod collision;
mod constraint;
mod contradiction;
mod drive;
mod equation;
pub(crate) mod extras;
mod freedom;
mod health;
mod joint;
mod joint_frame;
mod least_motion;
mod model;
mod pose;
mod primitive;
mod problem;
mod relation;
mod resolve;
mod seed;
mod settle;
mod snap;
mod state;
mod system;
pub(crate) mod vector;

pub(crate) use constraint::{constraint_relation, directed_axis, mate_sense};
pub(crate) use contradiction::Contradictions;
pub(crate) use drive::{Drive, collides_after, contact_step, contact_stops, preview};
pub(crate) use health::assess;
pub(crate) use joint::{
    JointModel, JointVariable, bounds, joint_frame, joint_freedom, joint_variables,
};
pub(crate) use model::Pin;
pub(crate) use pose::{Pose, placed_point, point_in_component};
pub(crate) use primitive::Primitive;
pub(crate) use resolve::GeometrySource;
pub(crate) use settle::{Change, HEALTHY, Travel, settle};
pub(crate) use snap::snapped_kind;
