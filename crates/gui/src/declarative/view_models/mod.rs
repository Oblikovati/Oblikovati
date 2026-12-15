// SPDX-License-Identifier: GPL-2.0-only
//! Pure GUI-owned view-model DTOs and input syntax helpers decoupled from CAD domain crates (#4308).

pub mod assembly;
pub mod assembly_bom;
pub mod assembly_dialogs;
pub mod assets;
pub mod drawing;
pub mod expr_syntax;
pub mod feature;
pub mod ipart;
pub mod part_views;
pub mod shape_generator;
pub mod sketch;
pub mod spatial;
#[cfg(test)]
mod tests;

pub use assembly::{
    GuiAssemblyJointType, GuiAssemblyRelationshipKind, GuiCopyComponentStatus, GuiJointDialogTab,
    GuiJointDriveParameter, GuiJointOriginRef,
};
pub use assembly_bom::BomSourceComponent;
pub use assembly_dialogs::{
    DEFAULT_CIRCULAR_ANGLE_DEG, DEFAULT_CIRCULAR_COUNT, DEFAULT_MIRROR_FILE_NAME_RULE,
    DEFAULT_RECTANGULAR_COUNT, DEFAULT_RECTANGULAR_SPACING_MM, EMPTY_COMPONENT_NAME_MESSAGE,
    GuiAssemblyCircularOrientation, GuiAssemblyCircularPositioning, GuiAssemblyConstraintRef,
    GuiAssemblyConstraintTab, GuiAssemblyConstraintUnit, GuiAssemblyMirrorPlane,
    GuiAssemblyMirrorStatus, GuiAssemblyPatternAxis, GuiAssemblyPatternMode, GuiAssemblyWorkPlane,
    GuiBomStructure, GuiDriveIncrementMode, GuiDriveRepetitionMode, GuiInPlaceComponentKind,
    GuiInPlaceReturnAvailability, GuiLimitViolationField, GuiMirrorFileNameTokens,
    evaluate_file_name_rule, next_generated_name, validate_component_name,
};
pub use expr_syntax::expression_syntax_valid;
pub use spatial::{
    GuiSpatialAxis, GuiSpatialEquationCoordinateSystem, GuiSpatialPointImportMode,
    GuiSpatialProjectDirection, default_helix_start_point,
};
