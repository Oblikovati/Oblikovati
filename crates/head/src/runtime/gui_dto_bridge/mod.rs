// SPDX-License-Identifier: GPL-2.0-only
//! Boundary conversions between `oblikovati-gui` view-model DTOs and legacy/domain types (#4308).

mod assembly_dialogs;
mod assets;
mod drawing;
pub(crate) mod feature;
mod part_meta;
mod shape_generator;
mod sketch;
pub(crate) use assembly_dialogs::*;
pub(crate) use assets::*;
pub(crate) use feature::{FromGui, ToGui};
pub(crate) use part_meta::*;
pub(crate) use shape_generator::*;
pub(crate) use sketch::*;

use oblikovati_gui::declarative::view_models::{
    GuiAssemblyJointType, GuiAssemblyRelationshipKind, GuiCopyComponentStatus, GuiJointDialogTab,
    GuiJointDriveParameter, GuiJointOriginRef, GuiSpatialAxis, GuiSpatialEquationCoordinateSystem,
    GuiSpatialPointImportMode, GuiSpatialProjectDirection,
};
use oblikovati_model::{
    assembly::AssemblyRelationshipKind,
    assembly_copy::CopyComponentStatus,
    assembly_joint::{AssemblyJointType, JointDialogTab, JointDriveParameter, JointOriginRef},
    spatial_sketch::{
        SpatialAxis, SpatialEquationCoordinateSystem, SpatialPointImportMode,
        SpatialProjectDirection,
    },
};

pub(crate) fn spatial_axis_from_gui(axis: GuiSpatialAxis) -> SpatialAxis {
    match axis {
        GuiSpatialAxis::X => SpatialAxis::X,
        GuiSpatialAxis::Y => SpatialAxis::Y,
        GuiSpatialAxis::Z => SpatialAxis::Z,
        GuiSpatialAxis::Xy => SpatialAxis::Xy,
        GuiSpatialAxis::Yz => SpatialAxis::Yz,
        GuiSpatialAxis::Xz => SpatialAxis::Xz,
    }
}

pub(crate) fn spatial_axis_to_gui(axis: SpatialAxis) -> GuiSpatialAxis {
    match axis {
        SpatialAxis::X => GuiSpatialAxis::X,
        SpatialAxis::Y => GuiSpatialAxis::Y,
        SpatialAxis::Z => GuiSpatialAxis::Z,
        SpatialAxis::Xy => GuiSpatialAxis::Xy,
        SpatialAxis::Yz => GuiSpatialAxis::Yz,
        SpatialAxis::Xz => GuiSpatialAxis::Xz,
    }
}

pub(crate) fn spatial_project_direction_to_gui(
    dir: SpatialProjectDirection,
) -> GuiSpatialProjectDirection {
    match dir {
        SpatialProjectDirection::OriginX => GuiSpatialProjectDirection::OriginX,
        SpatialProjectDirection::OriginY => GuiSpatialProjectDirection::OriginY,
        SpatialProjectDirection::OriginZ => GuiSpatialProjectDirection::OriginZ,
    }
}

pub(crate) fn spatial_point_import_mode_from_gui(
    mode: GuiSpatialPointImportMode,
) -> SpatialPointImportMode {
    match mode {
        GuiSpatialPointImportMode::CreatePoints => SpatialPointImportMode::CreatePoints,
        GuiSpatialPointImportMode::CreateLines => SpatialPointImportMode::CreateLines,
        GuiSpatialPointImportMode::CreateSpline => SpatialPointImportMode::CreateSpline,
    }
}

pub(crate) fn spatial_equation_coord_from_gui(
    system: GuiSpatialEquationCoordinateSystem,
) -> SpatialEquationCoordinateSystem {
    match system {
        GuiSpatialEquationCoordinateSystem::Cartesian => SpatialEquationCoordinateSystem::Cartesian,
        GuiSpatialEquationCoordinateSystem::Cylindrical => {
            SpatialEquationCoordinateSystem::Cylindrical
        }
        GuiSpatialEquationCoordinateSystem::Spherical => SpatialEquationCoordinateSystem::Spherical,
    }
}

pub(crate) fn spatial_equation_coord_to_gui(
    system: SpatialEquationCoordinateSystem,
) -> GuiSpatialEquationCoordinateSystem {
    match system {
        SpatialEquationCoordinateSystem::Cartesian => GuiSpatialEquationCoordinateSystem::Cartesian,
        SpatialEquationCoordinateSystem::Cylindrical => {
            GuiSpatialEquationCoordinateSystem::Cylindrical
        }
        SpatialEquationCoordinateSystem::Spherical => GuiSpatialEquationCoordinateSystem::Spherical,
    }
}

pub(crate) fn assembly_relationship_kind_to_gui(
    kind: AssemblyRelationshipKind,
) -> GuiAssemblyRelationshipKind {
    match kind {
        AssemblyRelationshipKind::Mate => GuiAssemblyRelationshipKind::Mate,
        AssemblyRelationshipKind::Flush => GuiAssemblyRelationshipKind::Flush,
        AssemblyRelationshipKind::Angle => GuiAssemblyRelationshipKind::Angle,
        AssemblyRelationshipKind::Tangent => GuiAssemblyRelationshipKind::Tangent,
        AssemblyRelationshipKind::Insert => GuiAssemblyRelationshipKind::Insert,
        AssemblyRelationshipKind::Symmetry => GuiAssemblyRelationshipKind::Symmetry,
        AssemblyRelationshipKind::Rotation => GuiAssemblyRelationshipKind::Rotation,
        AssemblyRelationshipKind::RotationTranslation => {
            GuiAssemblyRelationshipKind::RotationTranslation
        }
        AssemblyRelationshipKind::Transitional => GuiAssemblyRelationshipKind::Transitional,
        AssemblyRelationshipKind::Rigid => GuiAssemblyRelationshipKind::Rigid,
        AssemblyRelationshipKind::Rotational => GuiAssemblyRelationshipKind::Rotational,
        AssemblyRelationshipKind::Slider => GuiAssemblyRelationshipKind::Slider,
        AssemblyRelationshipKind::Cylindrical => GuiAssemblyRelationshipKind::Cylindrical,
        AssemblyRelationshipKind::Planar => GuiAssemblyRelationshipKind::Planar,
        AssemblyRelationshipKind::Ball => GuiAssemblyRelationshipKind::Ball,
    }
}

pub(crate) fn copy_component_status_from_gui(
    status: GuiCopyComponentStatus,
) -> CopyComponentStatus {
    match status {
        GuiCopyComponentStatus::Copy => CopyComponentStatus::Copy,
        GuiCopyComponentStatus::Reuse => CopyComponentStatus::Reuse,
        GuiCopyComponentStatus::Exclude => CopyComponentStatus::Exclude,
    }
}

pub(crate) fn joint_type_from_gui(kind: GuiAssemblyJointType) -> AssemblyJointType {
    match kind {
        GuiAssemblyJointType::Automatic => AssemblyJointType::Automatic,
        GuiAssemblyJointType::Rigid => AssemblyJointType::Rigid,
        GuiAssemblyJointType::Rotational => AssemblyJointType::Rotational,
        GuiAssemblyJointType::Slider => AssemblyJointType::Slider,
        GuiAssemblyJointType::Cylindrical => AssemblyJointType::Cylindrical,
        GuiAssemblyJointType::Planar => AssemblyJointType::Planar,
        GuiAssemblyJointType::Ball => AssemblyJointType::Ball,
    }
}

pub(crate) fn joint_type_to_gui(kind: AssemblyJointType) -> GuiAssemblyJointType {
    match kind {
        AssemblyJointType::Automatic => GuiAssemblyJointType::Automatic,
        AssemblyJointType::Rigid => GuiAssemblyJointType::Rigid,
        AssemblyJointType::Rotational => GuiAssemblyJointType::Rotational,
        AssemblyJointType::Slider => GuiAssemblyJointType::Slider,
        AssemblyJointType::Cylindrical => GuiAssemblyJointType::Cylindrical,
        AssemblyJointType::Planar => GuiAssemblyJointType::Planar,
        AssemblyJointType::Ball => GuiAssemblyJointType::Ball,
    }
}

pub(crate) fn joint_tab_from_gui(tab: GuiJointDialogTab) -> JointDialogTab {
    match tab {
        GuiJointDialogTab::Joint => JointDialogTab::Joint,
        GuiJointDialogTab::Limits => JointDialogTab::Limits,
    }
}

pub(crate) fn joint_tab_to_gui(tab: JointDialogTab) -> GuiJointDialogTab {
    match tab {
        JointDialogTab::Joint => GuiJointDialogTab::Joint,
        JointDialogTab::Limits => GuiJointDialogTab::Limits,
    }
}

pub(crate) fn joint_drive_param_from_gui(param: GuiJointDriveParameter) -> JointDriveParameter {
    match param {
        GuiJointDriveParameter::Angular => JointDriveParameter::Angular,
        GuiJointDriveParameter::Linear => JointDriveParameter::Linear,
    }
}

pub(crate) fn joint_drive_param_to_gui(param: JointDriveParameter) -> GuiJointDriveParameter {
    match param {
        JointDriveParameter::Angular => GuiJointDriveParameter::Angular,
        JointDriveParameter::Linear => GuiJointDriveParameter::Linear,
    }
}

pub(crate) fn joint_origin_to_gui(origin: JointOriginRef) -> GuiJointOriginRef {
    GuiJointOriginRef {
        occurrence: origin.occurrence,
        label: origin.label,
        local_point: origin.local_point,
        normal: origin.normal,
        x_axis: origin.x_axis,
    }
}

pub(crate) fn joint_origin_from_gui(origin: GuiJointOriginRef) -> JointOriginRef {
    JointOriginRef {
        occurrence: origin.occurrence,
        label: origin.label,
        local_point: origin.local_point,
        normal: origin.normal,
        x_axis: origin.x_axis,
    }
}
