// SPDX-License-Identifier: GPL-2.0-only
//! Pure GUI view-model DTOs for Part feature dialogs (#4308).

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SketchPrismDirection {
    #[default]
    Positive,
    Negative,
    Symmetric,
    Asymmetric,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum PrismBoolean {
    #[default]
    Join,
    Cut,
    Intersect,
    NewSolid,
}
