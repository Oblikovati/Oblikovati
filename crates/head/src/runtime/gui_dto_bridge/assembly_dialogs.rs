// SPDX-License-Identifier: GPL-2.0-only
//! Boundary conversions for Assembly In-Place, Constraint, Mirror, and Pattern GUI DTOs (#4308).

use oblikovati_gui::declarative::view_models::assembly_dialogs::{
    GuiAssemblyCircularOrientation, GuiAssemblyCircularPositioning, GuiAssemblyConstraintRef,
    GuiAssemblyConstraintTab, GuiAssemblyConstraintUnit, GuiAssemblyMirrorPlane,
    GuiAssemblyMirrorStatus, GuiAssemblyPatternAxis, GuiAssemblyPatternMode, GuiAssemblyWorkPlane,
    GuiDriveIncrementMode, GuiDriveRepetitionMode, GuiInPlaceComponentKind, GuiLimitViolationField,
};
use oblikovati_model::{
    assembly_constraint::{
        AssemblyConstraintRef, AssemblyConstraintTab, AssemblyConstraintUnit, AssemblyWorkPlane,
        DriveIncrementMode, DriveRepetitionMode, LimitViolationField,
    },
    assembly_in_place::InPlaceComponentKind,
    assembly_mirror::{AssemblyMirrorPlane, AssemblyMirrorStatus},
    assembly_pattern::{
        AssemblyCircularOrientation, AssemblyCircularPositioning, AssemblyPatternAxis,
        AssemblyPatternMode,
    },
};

pub(crate) fn in_place_kind_to_gui(kind: InPlaceComponentKind) -> GuiInPlaceComponentKind {
    match kind {
        InPlaceComponentKind::Part => GuiInPlaceComponentKind::Part,
        InPlaceComponentKind::SheetMetal => GuiInPlaceComponentKind::SheetMetal,
        InPlaceComponentKind::Assembly => GuiInPlaceComponentKind::Assembly,
    }
}

pub(crate) fn in_place_kind_from_gui(kind: GuiInPlaceComponentKind) -> InPlaceComponentKind {
    match kind {
        GuiInPlaceComponentKind::Part => InPlaceComponentKind::Part,
        GuiInPlaceComponentKind::SheetMetal => InPlaceComponentKind::SheetMetal,
        GuiInPlaceComponentKind::Assembly => InPlaceComponentKind::Assembly,
    }
}

pub(crate) fn constraint_tab_to_gui(tab: AssemblyConstraintTab) -> GuiAssemblyConstraintTab {
    match tab {
        AssemblyConstraintTab::Assembly => GuiAssemblyConstraintTab::Assembly,
        AssemblyConstraintTab::Motion => GuiAssemblyConstraintTab::Motion,
        AssemblyConstraintTab::Transitional => GuiAssemblyConstraintTab::Transitional,
        AssemblyConstraintTab::ConstraintSet => GuiAssemblyConstraintTab::ConstraintSet,
    }
}

pub(crate) fn constraint_tab_from_gui(tab: GuiAssemblyConstraintTab) -> AssemblyConstraintTab {
    match tab {
        GuiAssemblyConstraintTab::Assembly => AssemblyConstraintTab::Assembly,
        GuiAssemblyConstraintTab::Motion => AssemblyConstraintTab::Motion,
        GuiAssemblyConstraintTab::Transitional => AssemblyConstraintTab::Transitional,
        GuiAssemblyConstraintTab::ConstraintSet => AssemblyConstraintTab::ConstraintSet,
    }
}

pub(crate) fn constraint_unit_to_gui(unit: AssemblyConstraintUnit) -> GuiAssemblyConstraintUnit {
    match unit {
        AssemblyConstraintUnit::Millimeters => GuiAssemblyConstraintUnit::Millimeters,
        AssemblyConstraintUnit::Degrees => GuiAssemblyConstraintUnit::Degrees,
        AssemblyConstraintUnit::Unitless => GuiAssemblyConstraintUnit::Unitless,
        AssemblyConstraintUnit::None => GuiAssemblyConstraintUnit::None,
    }
}

pub(crate) fn limit_violation_to_gui(field: LimitViolationField) -> GuiLimitViolationField {
    match field {
        LimitViolationField::Value => GuiLimitViolationField::Value,
        LimitViolationField::Minimum => GuiLimitViolationField::Minimum,
        LimitViolationField::Maximum => GuiLimitViolationField::Maximum,
    }
}

pub(crate) fn drive_increment_from_gui(mode: GuiDriveIncrementMode) -> DriveIncrementMode {
    match mode {
        GuiDriveIncrementMode::AmountOfValue => DriveIncrementMode::AmountOfValue,
        GuiDriveIncrementMode::TotalSteps => DriveIncrementMode::TotalSteps,
    }
}

pub(crate) fn drive_increment_to_gui(mode: DriveIncrementMode) -> GuiDriveIncrementMode {
    match mode {
        DriveIncrementMode::AmountOfValue => GuiDriveIncrementMode::AmountOfValue,
        DriveIncrementMode::TotalSteps => GuiDriveIncrementMode::TotalSteps,
    }
}

pub(crate) fn drive_repetition_from_gui(mode: GuiDriveRepetitionMode) -> DriveRepetitionMode {
    match mode {
        GuiDriveRepetitionMode::StartEnd => DriveRepetitionMode::StartEnd,
        GuiDriveRepetitionMode::StartEndStart => DriveRepetitionMode::StartEndStart,
    }
}

pub(crate) fn drive_repetition_to_gui(mode: DriveRepetitionMode) -> GuiDriveRepetitionMode {
    match mode {
        DriveRepetitionMode::StartEnd => GuiDriveRepetitionMode::StartEnd,
        DriveRepetitionMode::StartEndStart => GuiDriveRepetitionMode::StartEndStart,
    }
}

pub(crate) fn assembly_work_plane_to_gui(wp: AssemblyWorkPlane) -> GuiAssemblyWorkPlane {
    GuiAssemblyWorkPlane {
        name: wp.name,
        base_plane: wp.base_plane,
        offset_mm: wp.offset_mm,
    }
}

pub(crate) fn constraint_ref_to_gui(r: AssemblyConstraintRef) -> GuiAssemblyConstraintRef {
    match r {
        AssemblyConstraintRef::AssemblyOriginPlane(s) => {
            GuiAssemblyConstraintRef::AssemblyOriginPlane(s)
        }
        AssemblyConstraintRef::AssemblyOriginAxis(s) => {
            GuiAssemblyConstraintRef::AssemblyOriginAxis(s)
        }
        AssemblyConstraintRef::AssemblyOriginCenterPoint => {
            GuiAssemblyConstraintRef::AssemblyOriginCenterPoint
        }
        AssemblyConstraintRef::AssemblyWorkPlane { name, offset_mm } => {
            GuiAssemblyConstraintRef::AssemblyWorkPlane { name, offset_mm }
        }
        AssemblyConstraintRef::AssemblyUcs {
            name,
            origin,
            x_dir,
            y_dir,
            z_dir,
        } => GuiAssemblyConstraintRef::AssemblyUcs {
            name,
            origin,
            x_dir,
            y_dir,
            z_dir,
        },
        AssemblyConstraintRef::OccurrenceOriginPlane { occurrence, plane } => {
            GuiAssemblyConstraintRef::OccurrenceOriginPlane { occurrence, plane }
        }
        AssemblyConstraintRef::OccurrenceOriginAxis { occurrence, axis } => {
            GuiAssemblyConstraintRef::OccurrenceOriginAxis { occurrence, axis }
        }
        AssemblyConstraintRef::OccurrenceOriginCenterPoint { occurrence } => {
            GuiAssemblyConstraintRef::OccurrenceOriginCenterPoint { occurrence }
        }
        AssemblyConstraintRef::OccurrenceUcs {
            occurrence,
            name,
            origin,
            x_dir,
            y_dir,
            z_dir,
        } => GuiAssemblyConstraintRef::OccurrenceUcs {
            occurrence,
            name,
            origin,
            x_dir,
            y_dir,
            z_dir,
        },
        AssemblyConstraintRef::OccurrencePlanarFace {
            occurrence,
            face_id,
            normal,
            origin,
        } => GuiAssemblyConstraintRef::OccurrencePlanarFace {
            occurrence,
            face_id,
            normal,
            origin,
        },
        AssemblyConstraintRef::OccurrenceCurvedFace {
            occurrence,
            face_id,
            axis,
            center,
            radius,
        } => GuiAssemblyConstraintRef::OccurrenceCurvedFace {
            occurrence,
            face_id,
            axis,
            center,
            radius,
        },
        AssemblyConstraintRef::OccurrenceCircularEdge {
            occurrence,
            edge_id,
            center,
            axis,
            radius,
        } => GuiAssemblyConstraintRef::OccurrenceCircularEdge {
            occurrence,
            edge_id,
            center,
            axis,
            radius,
        },
        AssemblyConstraintRef::OccurrenceStraightEdge {
            occurrence,
            edge_id,
            start,
            end,
        } => GuiAssemblyConstraintRef::OccurrenceStraightEdge {
            occurrence,
            edge_id,
            start,
            end,
        },
    }
}

pub(crate) fn constraint_ref_from_gui(r: GuiAssemblyConstraintRef) -> AssemblyConstraintRef {
    match r {
        GuiAssemblyConstraintRef::AssemblyOriginPlane(s) => {
            AssemblyConstraintRef::AssemblyOriginPlane(s)
        }
        GuiAssemblyConstraintRef::AssemblyOriginAxis(s) => {
            AssemblyConstraintRef::AssemblyOriginAxis(s)
        }
        GuiAssemblyConstraintRef::AssemblyOriginCenterPoint => {
            AssemblyConstraintRef::AssemblyOriginCenterPoint
        }
        GuiAssemblyConstraintRef::AssemblyWorkPlane { name, offset_mm } => {
            AssemblyConstraintRef::AssemblyWorkPlane { name, offset_mm }
        }
        GuiAssemblyConstraintRef::AssemblyUcs {
            name,
            origin,
            x_dir,
            y_dir,
            z_dir,
        } => AssemblyConstraintRef::AssemblyUcs {
            name,
            origin,
            x_dir,
            y_dir,
            z_dir,
        },
        GuiAssemblyConstraintRef::OccurrenceOriginPlane { occurrence, plane } => {
            AssemblyConstraintRef::OccurrenceOriginPlane { occurrence, plane }
        }
        GuiAssemblyConstraintRef::OccurrenceOriginAxis { occurrence, axis } => {
            AssemblyConstraintRef::OccurrenceOriginAxis { occurrence, axis }
        }
        GuiAssemblyConstraintRef::OccurrenceOriginCenterPoint { occurrence } => {
            AssemblyConstraintRef::OccurrenceOriginCenterPoint { occurrence }
        }
        GuiAssemblyConstraintRef::OccurrenceUcs {
            occurrence,
            name,
            origin,
            x_dir,
            y_dir,
            z_dir,
        } => AssemblyConstraintRef::OccurrenceUcs {
            occurrence,
            name,
            origin,
            x_dir,
            y_dir,
            z_dir,
        },
        GuiAssemblyConstraintRef::OccurrencePlanarFace {
            occurrence,
            face_id,
            normal,
            origin,
        } => AssemblyConstraintRef::OccurrencePlanarFace {
            occurrence,
            face_id,
            normal,
            origin,
        },
        GuiAssemblyConstraintRef::OccurrenceCurvedFace {
            occurrence,
            face_id,
            axis,
            center,
            radius,
        } => AssemblyConstraintRef::OccurrenceCurvedFace {
            occurrence,
            face_id,
            axis,
            center,
            radius,
        },
        GuiAssemblyConstraintRef::OccurrenceCircularEdge {
            occurrence,
            edge_id,
            center,
            axis,
            radius,
        } => AssemblyConstraintRef::OccurrenceCircularEdge {
            occurrence,
            edge_id,
            center,
            axis,
            radius,
        },
        GuiAssemblyConstraintRef::OccurrenceStraightEdge {
            occurrence,
            edge_id,
            start,
            end,
        } => AssemblyConstraintRef::OccurrenceStraightEdge {
            occurrence,
            edge_id,
            start,
            end,
        },
    }
}

pub(crate) fn mirror_plane_from_gui(plane: GuiAssemblyMirrorPlane) -> AssemblyMirrorPlane {
    match plane {
        GuiAssemblyMirrorPlane::Yz => AssemblyMirrorPlane::Yz,
        GuiAssemblyMirrorPlane::Xz => AssemblyMirrorPlane::Xz,
        GuiAssemblyMirrorPlane::Xy => AssemblyMirrorPlane::Xy,
    }
}

pub(crate) fn mirror_status_from_gui(status: GuiAssemblyMirrorStatus) -> AssemblyMirrorStatus {
    match status {
        GuiAssemblyMirrorStatus::Mirror => AssemblyMirrorStatus::Mirror,
        GuiAssemblyMirrorStatus::Reuse => AssemblyMirrorStatus::Reuse,
        GuiAssemblyMirrorStatus::Exclude => AssemblyMirrorStatus::Exclude,
    }
}

pub(crate) fn pattern_mode_from_gui(mode: GuiAssemblyPatternMode) -> AssemblyPatternMode {
    match mode {
        GuiAssemblyPatternMode::Associative => AssemblyPatternMode::Associative,
        GuiAssemblyPatternMode::Rectangular => AssemblyPatternMode::Rectangular,
        GuiAssemblyPatternMode::Circular => AssemblyPatternMode::Circular,
    }
}

pub(crate) fn pattern_mode_to_gui(mode: AssemblyPatternMode) -> GuiAssemblyPatternMode {
    match mode {
        AssemblyPatternMode::Associative => GuiAssemblyPatternMode::Associative,
        AssemblyPatternMode::Rectangular => GuiAssemblyPatternMode::Rectangular,
        AssemblyPatternMode::Circular => GuiAssemblyPatternMode::Circular,
    }
}

pub(crate) fn pattern_axis_from_gui(axis: GuiAssemblyPatternAxis) -> AssemblyPatternAxis {
    match axis {
        GuiAssemblyPatternAxis::X => AssemblyPatternAxis::X,
        GuiAssemblyPatternAxis::Y => AssemblyPatternAxis::Y,
        GuiAssemblyPatternAxis::Z => AssemblyPatternAxis::Z,
    }
}

pub(crate) fn pattern_axis_to_gui(axis: AssemblyPatternAxis) -> GuiAssemblyPatternAxis {
    match axis {
        AssemblyPatternAxis::X => GuiAssemblyPatternAxis::X,
        AssemblyPatternAxis::Y => GuiAssemblyPatternAxis::Y,
        AssemblyPatternAxis::Z => GuiAssemblyPatternAxis::Z,
    }
}

pub(crate) fn circular_positioning_from_gui(
    pos: GuiAssemblyCircularPositioning,
) -> AssemblyCircularPositioning {
    match pos {
        GuiAssemblyCircularPositioning::Incremental => AssemblyCircularPositioning::Incremental,
        GuiAssemblyCircularPositioning::Fitted => AssemblyCircularPositioning::Fitted,
    }
}

pub(crate) fn circular_positioning_to_gui(
    pos: AssemblyCircularPositioning,
) -> GuiAssemblyCircularPositioning {
    match pos {
        AssemblyCircularPositioning::Incremental => GuiAssemblyCircularPositioning::Incremental,
        AssemblyCircularPositioning::Fitted => GuiAssemblyCircularPositioning::Fitted,
    }
}

pub(crate) fn circular_orientation_from_gui(
    ori: GuiAssemblyCircularOrientation,
) -> AssemblyCircularOrientation {
    match ori {
        GuiAssemblyCircularOrientation::Rotational => AssemblyCircularOrientation::Rotational,
        GuiAssemblyCircularOrientation::Fixed => AssemblyCircularOrientation::Fixed,
    }
}

pub(crate) fn circular_orientation_to_gui(
    ori: AssemblyCircularOrientation,
) -> GuiAssemblyCircularOrientation {
    match ori {
        AssemblyCircularOrientation::Rotational => GuiAssemblyCircularOrientation::Rotational,
        AssemblyCircularOrientation::Fixed => GuiAssemblyCircularOrientation::Fixed,
    }
}
