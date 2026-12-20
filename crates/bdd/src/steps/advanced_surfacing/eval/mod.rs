// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Advanced Surfacing evaluation steps (#4304).

pub(crate) mod blackbox;
mod blackbox_assert;
#[cfg(test)]
mod blackbox_tests;

mod align_extend;
mod curvature_diagnostic;
mod rebuild_smooth;
