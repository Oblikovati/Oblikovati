// SPDX-License-Identifier: GPL-2.0-only
//! Snapshot and browser fixtures for headless Assembly dialog render tests.
use oblikovati_api::types::{DOCUMENT_ASSEMBLY, DOCUMENT_PART};
use oblikovati_api::wire::DocumentInfo;
use oblikovati_foundation::DatumFeatureId;
use oblikovati_gui::declarative::view_models::{
    GuiAssemblyConstraintRef as AssemblyConstraintRef,
    GuiAssemblyConstraintTab as AssemblyConstraintTab,
    GuiAssemblyConstraintUnit as AssemblyConstraintUnit, GuiAssemblyJointType as AssemblyJointType,
    GuiAssemblyRelationshipKind as AssemblyRelationshipKind,
    GuiAssemblyWorkPlane as AssemblyWorkPlane, GuiDriveIncrementMode as DriveIncrementMode,
    GuiDriveRepetitionMode as DriveRepetitionMode, GuiInPlaceComponentKind as InPlaceComponentKind,
    GuiJointDialogTab as JointDialogTab, GuiJointDriveParameter as JointDriveParameter,
    GuiJointOriginRef as JointOriginRef, GuiLimitViolationField as LimitViolationField,
};
use oblikovati_gui::*;

pub fn frame_request(commands: GuiCommandState) -> GuiFrameRequest {
    GuiFrameRequest {
        extent: [2800, 1080],
        events: Vec::new(),
        status: None,
        delta_seconds: 1. / 60.,
        framebuffer_scale: [1., 1.],
        commands,
    }
}

pub fn assembly_request(browser: GuiModelBrowser) -> GuiFrameRequest {
    let storage = GuiDocumentStorage {
        path: Some("/tmp/Assembly1.oad".into()),
        ..Default::default()
    };
    frame_request(GuiCommandState {
        document: Some(1),
        document_type: Some(DOCUMENT_ASSEMBLY),
        document_generation: Some(1),
        authoring: GuiAuthoringContext::OtherDocument,
        documents: vec![DocumentInfo {
            id: 1,
            name: "Assembly1.oad".into(),
            ..DocumentInfo::default()
        }],
        document_storage: [(1, storage)].into_iter().collect(),
        browser: Some(browser),
        ..Default::default()
    })
}

pub fn part_request() -> GuiFrameRequest {
    frame_request(GuiCommandState {
        document: Some(2),
        document_type: Some(DOCUMENT_PART),
        document_generation: Some(1),
        authoring: GuiAuthoringContext::Part,
        certified_part_feature_available: true,
        documents: vec![DocumentInfo {
            id: 2,
            name: "Part1.opd".into(),
            ..DocumentInfo::default()
        }],
        browser: Some(sample_part_browser()),
        ..Default::default()
    })
}

fn sample_part_browser() -> GuiModelBrowser {
    let solid = GuiBrowserBody {
        name: "Solid1".into(),
        feature: DatumFeatureId(1),
        key: "body-1".into(),
        index: 1,
        visible: true,
        faces: 6,
        appearance: String::new(),
        physical: None,
    };
    GuiModelBrowser {
        name: "Part1.opd".into(),
        kind: GuiBrowserKind::Part,
        has_origin: true,
        bodies: vec![solid],
        ..Default::default()
    }
}

fn occ(name: &str, ordinal: usize, grounded: bool) -> GuiBrowserOccurrence {
    GuiBrowserOccurrence {
        path: vec![(1, 1, ordinal)],
        name: name.into(),
        component: format!("{name}.opd"),
        suppressed: false,
        hidden: false,
        disabled: false,
        grounded,
        virtual_: false,
        bom_default: "Normal".into(),
        bom_override: String::new(),
        component_kind: InPlaceComponentKind::Part,
        deferred: false,
        error: None,
        relationships: vec!["Mate:1".into()],
        children: Vec::new(),
    }
}

pub fn sample_assembly_browser() -> GuiModelBrowser {
    let mut suppressed = occ("Bolt:1", 1, false);
    suppressed.suppressed = true;
    suppressed.hidden = true;
    let mut sub = occ("SubAsm:1", 2, false);
    sub.component = "SubAsm.oad".into();
    sub.component_kind = InPlaceComponentKind::Assembly;
    sub.children = vec![GuiBrowserOccurrence {
        path: vec![(1, 1, 2), (2, 1, 0)],
        ..occ("Pin:1", 0, false)
    }];
    let mut virt = occ("Lubricant:1", 3, false);
    virt.virtual_ = true;
    virt.bom_override = "Phantom".into();
    let mut broken = occ("Missing:1", 4, false);
    broken.deferred = true;
    broken.error = Some("Unresolved".into());
    GuiModelBrowser {
        name: "Assembly1.oad".into(),
        kind: GuiBrowserKind::Assembly,
        has_origin: true,
        path: Some("/tmp/Assembly1.oad".into()),
        occurrences: vec![occ("Bracket:1", 0, true), suppressed, sub, virt, broken],
        assembly_relationships: vec!["Mate:1".into()],
        selected_occurrence: Some(vec![(1, 1, 0)]),
        ..Default::default()
    }
}

fn rel(id: u64, name: &str, kind: AssemblyRelationshipKind) -> GuiRelationshipEntry {
    GuiRelationshipEntry {
        id,
        name: name.into(),
        display_label: format!("{name} (0.0 mm)"),
        kind,
        offset: 0.0,
        solution: 0,
        suppressed: id == 2,
        visible: true,
        lock_rotation: id == 1,
        locked: id == 3,
        protected: id == 3,
        inconsistent: id == 4,
        has_limits: id == 1,
        occurrences: vec!["Bracket:1".into(), "Bolt:1".into()],
    }
}

fn constraint_dialog(tab: AssemblyConstraintTab, type_index: u8) -> GuiConstraintDialogSnapshot {
    let p = |s: &str| AssemblyConstraintRef::AssemblyOriginPlane(s.into());
    GuiConstraintDialogSnapshot {
        mode: GuiAssemblyConstraintMode::Place,
        tab,
        type_index,
        solution: 0,
        active_selector: 1,
        multiselect: false,
        first_ref: Some(p("XY Plane")),
        second_refs: vec![p("YZ Plane")],
        third_ref: None,
        value_text: "10 mm".into(),
        value_invalid: false,
        name_text: "Mate:1".into(),
        suppress: false,
        preview: true,
        expanded: true,
        use_resting: true,
        max_enabled: true,
        max_text: "25 mm".into(),
        max_invalid: false,
        min_enabled: true,
        min_text: "0 mm".into(),
        min_invalid: false,
        ok_enabled: true,
        apply_enabled: true,
        status_prompt: "Select first geometry".into(),
        unit: AssemblyConstraintUnit::Millimeters,
        preview_active: true,
        translucent_preview: true,
        angle_preview_label: Some("45.0 deg".into()),
        warning: Some("Value outside limits".into()),
        warning_focus: Some(LimitViolationField::Value),
    }
}

fn constraint_drive() -> GuiDriveDialogSnapshot {
    GuiDriveDialogSnapshot {
        relationship_id: 1,
        relationship_name: "Mate:1".into(),
        parameter_name: "d0".into(),
        unit: AssemblyConstraintUnit::Millimeters,
        start_text: "0 mm".into(),
        end_text: "50 mm".into(),
        position_value: 15.0,
        position_text: "15 mm".into(),
        pause_delay_text: "0.1 s".into(),
        minimize_during_recording: false,
        expanded: true,
        drive_adaptivity: true,
        collision_detection: true,
        increment_mode: DriveIncrementMode::AmountOfValue,
        increment_value_text: "5 mm".into(),
        increment_steps_text: "10".into(),
        repetition_mode: DriveRepetitionMode::StartEndStart,
        avi_rate_text: "10".into(),
        ok_enabled: true,
        warning: Some("Collision detected".into()),
    }
}

pub fn constraint_state(tab: AssemblyConstraintTab, type_index: u8) -> GuiAssemblyConstraintState {
    GuiAssemblyConstraintState {
        dialog: Some(constraint_dialog(tab, type_index)),
        drive: Some(constraint_drive()),
        modify: Some(GuiModifyDialogSnapshot {
            relationship_id: 1,
            value_text: "10 mm".into(),
            invalid: true,
            warning: Some("Invalid value".into()),
        }),
        ..Default::default()
    }
}

pub fn conflict_recover_state(
    kind: GuiConflictKind,
    stage: GuiRecoverStage,
) -> GuiAssemblyConstraintState {
    GuiAssemblyConstraintState {
        conflict: Some(GuiConflictDialogSnapshot {
            kind,
            message: "Conflict".into(),
        }),
        recover: Some(GuiRecoverDialogSnapshot {
            relationship_id: 4,
            relationship_name: "Mate:4".into(),
            occurrences: vec!["Bracket:1".into(), "Bolt:1".into()],
            stage,
            problem_highlighted: true,
            treatment: GuiRecoverTreatment::Suppress,
        }),
        ..Default::default()
    }
}

fn joint_dialog(tab: JointDialogTab) -> GuiJointDialogSnapshot {
    GuiJointDialogSnapshot {
        mode: GuiJointMode::Place,
        tab,
        joint_type: AssemblyJointType::Cylindrical,
        type_dropdown_open: true,
        gap_text: "2 mm".into(),
        gap_enabled: true,
        gap_invalid: false,
        name_text: "Cylindrical:1".into(),
        suppress: false,
        automatic_playing: true,
        active_selector: 1,
        first_origin: Some(JointOriginRef::corner("Bracket:1", [0.0, 0.0, 0.0])),
        second_origin: Some(JointOriginRef::corner("Bolt:1", [10.0, 0.0, 0.0])),
        connect_flip: false,
        align_flip: false,
        align_controls_active: true,
        play_control_active: true,
        angular_active: true,
        angular_start_checked: true,
        angular_start_text: "0 deg".into(),
        angular_end_checked: true,
        angular_end_text: "180 deg".into(),
        angular_current_text: "45 deg".into(),
        linear_active: true,
        linear_start_checked: true,
        linear_start_text: "0 mm".into(),
        linear_end_checked: true,
        linear_end_text: "40 mm".into(),
        linear_current_text: "12 mm".into(),
        ok_enabled: true,
        apply_enabled: true,
        status_prompt: "Select second origin".into(),
        status_guidance: "Pick face or edge origin".into(),
        translucent_preview: true,
        angular_manipulator_visible: true,
        linear_manipulator_visible: true,
        viewport_angle_annotation: Some("45 deg".into()),
        viewport_linear_annotation: Some("12 mm".into()),
    }
}

fn joint_drive() -> GuiJointDriveSnapshot {
    GuiJointDriveSnapshot {
        relationship_id: 10,
        relationship_name: "Cylindrical:1".into(),
        joint_type: AssemblyJointType::Cylindrical,
        available_parameters: vec![JointDriveParameter::Angular, JointDriveParameter::Linear],
        selected_parameter: JointDriveParameter::Angular,
        start_text: "0 deg".into(),
        end_text: "90 deg".into(),
        position_value: 30.0,
        position_text: "30 deg".into(),
        pause_delay_text: "0.1 s".into(),
        minimize_during_recording: false,
        expanded: true,
        drive_adaptivity: false,
        collision_detection: true,
        increment_mode: DriveIncrementMode::TotalSteps,
        increment_value_text: "5 deg".into(),
        increment_steps_text: "18".into(),
        repetition_mode: DriveRepetitionMode::StartEnd,
        repetition_value_text: "2".into(),
        avi_rate_text: "10".into(),
        ok_enabled: true,
    }
}

fn joint_modify() -> GuiJointModifySnapshot {
    GuiJointModifySnapshot {
        relationship_id: 10,
        joint_type: AssemblyJointType::Cylindrical,
        show_gap: true,
        gap_text: "2 mm".into(),
        gap_invalid: false,
        show_angular: true,
        angular_text: "45 deg".into(),
        angular_invalid: false,
        show_linear: true,
        linear_text: "12 mm".into(),
        linear_invalid: false,
        accept_enabled: true,
        options_menu_open: true,
        pin_position: true,
        auto_fade: false,
        viewport_angular_annotation: Some("45 deg".into()),
        viewport_linear_annotation: Some("12 mm".into()),
    }
}

pub fn joint_state(tab: JointDialogTab, kind: GuiJointConflictKind) -> GuiAssemblyJointState {
    GuiAssemblyJointState {
        dialog: Some(joint_dialog(tab)),
        drive: Some(joint_drive()),
        modify: Some(joint_modify()),
        prompt: Some(GuiJointPromptSnapshot {
            kind: GuiJointPromptKind::GroundedFirstComponent,
            message: "First component is grounded".into(),
        }),
        conflict: Some(GuiJointConflictSnapshot {
            kind,
            message: "Joint conflict".into(),
        }),
        diagnose: Some(GuiJointDiagnoseSnapshot {
            relationship_id: 10,
            relationship_name: "Cylindrical:1".into(),
            solve_failed: true,
            suppress_broken_selected: true,
            display_only_conflicting: true,
            tree_entries: vec![("Bracket:1".into(), "Cylindrical:1".into())],
        }),
        ..Default::default()
    }
}

pub fn browser_constraint_state() -> GuiAssemblyConstraintState {
    GuiAssemblyConstraintState {
        relationships: vec![
            rel(1, "Mate:1", AssemblyRelationshipKind::Mate),
            rel(2, "Flush:1", AssemblyRelationshipKind::Flush),
            rel(3, "Angle:1", AssemblyRelationshipKind::Angle),
            rel(4, "Insert:1", AssemblyRelationshipKind::Insert),
        ],
        work_planes: vec![AssemblyWorkPlane {
            name: "Work Plane1".into(),
            base_plane: "XY Plane".into(),
            offset_mm: 15.0,
        }],
        assembly_ucs: vec![GuiConstraintUcsEntry {
            occurrence: None,
            name: "UCS1".into(),
            reference: AssemblyConstraintRef::AssemblyUcs {
                name: "UCS1".into(),
                origin: [0.0, 0.0, 0.0],
                x_dir: [1.0, 0.0, 0.0],
                y_dir: [0.0, 1.0, 0.0],
                z_dir: [0.0, 0.0, 1.0],
            },
        }],
        occurrence_ucs: vec![GuiConstraintUcsEntry {
            occurrence: Some("Bracket:1".into()),
            name: "PartUCS1".into(),
            reference: AssemblyConstraintRef::AssemblyOriginCenterPoint,
        }],
        expanded_occurrences: vec!["Bracket:1".into()],
        selected_relationship: Some((1, Some("Bracket:1".into()))),
        ..Default::default()
    }
}
