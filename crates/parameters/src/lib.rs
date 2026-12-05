// SPDX-License-Identifier: GPL-2.0-only
//! `oblikovati-parameters` Bounded Context: `ParameterSheet` Aggregate Root,
//! expression engine, ISO fits, `.opd` section codec, and `Manage.Parameters` slice.

mod expression;
mod fits;
mod sheet;
mod slice;

pub use fits::{ToleranceSpec, resolve_iso_fit};
pub use sheet::{DerivedParameterTable, Parameter, ParameterKind, ParameterSheet};
pub use slice::{handle_parameters_wire, register_parameters_slices};
