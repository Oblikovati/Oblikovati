// SPDX-License-Identifier: GPL-2.0-only
//! The checks and actions that the steps of more than one area use.
//!
//! The steps of one area are in the crate of that area, for example crates/bdd-sketch. A part of an
//! area is here, at the same module path, only when another area uses it: thus no area depends on
//! another area, and a changed step compiles only its own crate (#4429).

pub mod advanced_surfacing;
pub mod assembly;
pub mod camera_view;
pub mod drawing;
pub mod expect;
pub mod live_checks;
pub mod part;
pub mod shell;
pub mod sketch;
pub mod sketch3d;
