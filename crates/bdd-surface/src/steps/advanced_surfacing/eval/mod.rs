// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Advanced Surfacing evaluation steps (#4304).

pub(crate) mod blackbox;
mod blackbox_assert;
#[cfg(test)]
mod blackbox_tests;

pub(crate) mod align;
mod curvature_diagnostic;
mod extend;
mod rebuild_smooth;
mod saved_evaluations;
mod shading_colors;
