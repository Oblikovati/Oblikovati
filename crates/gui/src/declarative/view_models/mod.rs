// SPDX-License-Identifier: GPL-2.0-only
//! Pure GUI-owned view-model DTOs and input syntax helpers decoupled from CAD domain crates (#4308).

pub mod assembly;
pub mod expr_syntax;
pub mod spatial;
#[cfg(test)]
mod tests;

pub use assembly::{
    GuiAssemblyJointType, GuiAssemblyRelationshipKind, GuiCopyComponentStatus, GuiJointDialogTab,
    GuiJointDriveParameter, GuiJointOriginRef,
};
pub use expr_syntax::expression_syntax_valid;
pub use spatial::{
    GuiSpatialAxis, GuiSpatialEquationCoordinateSystem, GuiSpatialPointImportMode,
    GuiSpatialProjectDirection, default_helix_start_point,
};
