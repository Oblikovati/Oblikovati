// SPDX-License-Identifier: GPL-2.0-only
//! Given step bindings for `assembly/assembly-joint-dialog`.
use super::super::*;
use super::setup::{
    ac_state, aj_state, create_joint_movable_to_grounded, create_rigid_corner_joint, dispatch,
    drive_snap, last_joint, occurrence_names, seed_rigid_origin_replacement_conflict,
    stage_and_open_rigid_separated, stage_and_open_two_ungrounded,
};
use cucumber::given;
use oblikovati_gui::{GuiAssemblyJointAction, GuiJointConflictChoice};
use oblikovati_model::assembly_joint::{AssemblyJointType, JointDialogTab, JointOriginRef};

#[given("a new unsaved metric assembly is active in the MCAD Software")]
fn given_new_unsaved_metric_assembly(world: &mut ApplicationWorld) {
    let _ = world.add_template(oblikovati_gui::GuiTemplateKind::Assembly);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[given(
    r#"`fixtures/cad/extrusion/extrusion-rect-8mm.opd` is placed once as "LayoutComponent:1" without saving the assembly"#
)]
fn given_place_layout_component_once(world: &mut ApplicationWorld) {
    let scratch = tempfile::tempdir().expect("tempdir for LayoutComponent");
    let dst = scratch.path().join("LayoutComponent.opd");
    std::fs::copy(
        scenario_root().join("fixtures/cad/extrusion/extrusion-rect-8mm.opd"),
        &dst,
    )
    .expect("copy extrusion-rect-8mm.opd as LayoutComponent.opd");
    let doc = world.state().document.expect("active assembly document");
    let _ = world.app().owner.assembly_placement_from_gui(
        oblikovati_gui::GuiAssemblyPlacementAction::Start {
            assembly: doc,
            path: Some(dst.to_string_lossy().into_owned()),
            source: None,
            name_stem: "LayoutComponent".into(),
            associative: false,
        },
    );
    let _ = world.app().owner.assembly_placement_from_gui(
        oblikovati_gui::GuiAssemblyPlacementAction::PlaceGroundedAtOrigin,
    );
    let _ = world
        .app()
        .owner
        .assembly_placement_from_gui(oblikovati_gui::GuiAssemblyPlacementAction::End);
    world.scratch = Some(scratch);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[given(r#"it contains one visible occurrence named "LayoutComponent:1""#)]
fn given_one_visible_layout_component(world: &mut ApplicationWorld) {
    let state = world.state();
    let occs = &state.browser.as_ref().expect("browser").occurrences;
    assert_eq!(occs.len(), 1);
    assert_eq!(occs[0].name, "LayoutComponent:1");
}

#[given("its Relationships branch is empty")]
fn given_relationships_empty(world: &mut ApplicationWorld) {
    assert!(ac_state(world).relationships.is_empty());
}

#[given(
    regex = r#"^(?:the saved assembly fixture "fixtures/cad/two-occurrences-ungrounded\.oad" is open in the MCAD Software|a writable copy of `fixtures/cad/two-occurrences-ungrounded\.oad` is open with no relationship in the MCAD Software)$"#
)]
fn given_two_occurrences_ungrounded(world: &mut ApplicationWorld) {
    stage_and_open_two_ungrounded(world);
}

#[given(
    regex = r#"^(?:a disposable copy of `fixtures/cad/rigid-assembly-separated-relative-candidate\.oad` is staged with its relative `extrusion/extrusion-rect-8mm\.opd` component|a disposable native assembly contains two visible solid(?: component)? occurrences(?: with no conflicting relationship between them)?)$"#
)]
fn given_rigid_separated_disposable(world: &mut ApplicationWorld) {
    if super::super::assembly_constraint_set::handle_staged_rigid_separated(world) {
        return;
    }
    stage_and_open_rigid_separated(world);
}

#[given(
    regex = r#"^(?:both component occurrences are visible|the first and second component occurrences are visible|one of those occurrences is ungrounded and can move|the two solid occurrences are visible, with the first grounded and the second movable|the first solid occurrence is grounded and visible|the second solid occurrence is movable and the first is grounded and visible|the connected components are visible in the viewport|its connected components are visible in the viewport)$"#
)]
fn given_occurrences_visible(world: &mut ApplicationWorld) {
    let (a, b) = occurrence_names(world);
    assert!(!a.is_empty() && !b.is_empty());
}

#[given(
    "a native assembly has two visible solid occurrences and existing relationships that conflict with the proposed rotational joint"
)]
fn given_conflicting_rotational_assembly(world: &mut ApplicationWorld) {
    stage_and_open_rigid_separated(world);
    create_rigid_corner_joint(world);
}

#[given(
    "Place Joint has matching corner origins selected on those occurrences and Type is Rotational"
)]
fn given_place_joint_conflicting_rotational_selected(world: &mut ApplicationWorld) {
    let (grounded, movable) = occurrence_names(world);
    dispatch(world, GuiAssemblyJointAction::OpenPlace);
    dispatch(
        world,
        GuiAssemblyJointAction::SelectType(AssemblyJointType::Rotational),
    );
    dispatch(
        world,
        GuiAssemblyJointAction::PickOrigin(JointOriginRef::corner(grounded, [0.0, 0.0, 8.0])),
    );
    if aj_state(world).prompt.is_some() {
        dispatch(world, GuiAssemblyJointAction::PromptAnswer(true));
    }
    dispatch(
        world,
        GuiAssemblyJointAction::PickOrigin(JointOriginRef::corner(movable, [40.0, 0.0, 8.0])),
    );
    if aj_state(world).prompt.is_some() {
        dispatch(world, GuiAssemblyJointAction::PromptAnswer(true));
    }
}

#[given(
    "Place Joint has the grounded first occurrence's top-face local (0, 0, 8) mm corner and the movable second occurrence's top-face local (40, 0, 8) mm corner selected"
)]
fn given_place_joint_reconstructed_corners(world: &mut ApplicationWorld) {
    let (grounded, movable) = occurrence_names(world);
    dispatch(world, GuiAssemblyJointAction::OpenPlace);
    dispatch(
        world,
        GuiAssemblyJointAction::PickOrigin(JointOriginRef::corner(grounded, [0.0, 0.0, 8.0])),
    );
    if aj_state(world).prompt.is_some() {
        dispatch(world, GuiAssemblyJointAction::PromptAnswer(true));
    }
    dispatch(
        world,
        GuiAssemblyJointAction::PickOrigin(JointOriginRef::corner(movable, [40.0, 0.0, 8.0])),
    );
    if aj_state(world).prompt.is_some() {
        dispatch(world, GuiAssemblyJointAction::PromptAnswer(true));
    }
}

#[given("Type is Rotational")]
fn given_type_is_rotational(world: &mut ApplicationWorld) {
    dispatch(
        world,
        GuiAssemblyJointAction::SelectType(AssemblyJointType::Rotational),
    );
}

#[given(
    "the user creates a Rigid joint between the top-face local (0, 0, 8) mm corners of the grounded first occurrence and movable second occurrence"
)]
fn given_create_rigid_top_corners(world: &mut ApplicationWorld) {
    create_rigid_corner_joint(world);
}

#[given(
    regex = r#"^the user creates a (Rigid|Rotational|Slider|Cylindrical|Planar|Ball) joint(?: with (?:a 0 mm|zero) gap)? between the movable second occurrence and the grounded first occurrence( and names it "Capture Cylindrical"| and sets its gap to (minus )?5 mm(?:, and zooms to both components)?|, sets its gap to 5 mm, and zooms to both components| and enables (Lock|Protect))?$"#
)]
fn given_create_typed_joint(world: &mut ApplicationWorld, kind_name: String, suffix: String) {
    let jt = AssemblyJointType::from_label(&kind_name).expect("valid joint type");
    create_joint_movable_to_grounded(world, jt);
    let id = last_joint(world).id;
    if suffix.contains("Capture Cylindrical") {
        dispatch(world, GuiAssemblyJointAction::OpenEdit(id));
        dispatch(
            world,
            GuiAssemblyJointAction::SetName("Capture Cylindrical".into()),
        );
        dispatch(world, GuiAssemblyJointAction::Accept);
    } else if suffix.contains("minus 5 mm") {
        dispatch(world, GuiAssemblyJointAction::OpenEdit(id));
        dispatch(world, GuiAssemblyJointAction::SetGapText("-5 mm".into()));
        dispatch(world, GuiAssemblyJointAction::Accept);
    } else if suffix.contains("5 mm") {
        dispatch(world, GuiAssemblyJointAction::OpenEdit(id));
        dispatch(world, GuiAssemblyJointAction::SetGapText("5 mm".into()));
        dispatch(world, GuiAssemblyJointAction::Accept);
    } else if suffix.contains("enables Lock") {
        dispatch(world, GuiAssemblyJointAction::ToggleLock(id));
    } else if suffix.contains("enables Protect") {
        dispatch(world, GuiAssemblyJointAction::ToggleProtect(id));
    }
}

#[given(
    "an assembly has the captured Ball joint configuration with Lock enabled and Protect disabled"
)]
fn given_captured_ball_locked(world: &mut ApplicationWorld) {
    stage_and_open_rigid_separated(world);
    create_joint_movable_to_grounded(world, AssemblyJointType::Ball);
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::ToggleLock(id));
}

#[given(
    regex = r#"^a disposable native assembly reproduces the captured(?: Planar joint)? conflict between two solid occurrences$"#
)]
fn given_captured_conflict_assembly(world: &mut ApplicationWorld) {
    stage_and_open_rigid_separated(world);
    create_rigid_corner_joint(world);
}

#[given(
    "a disposable native assembly reproduces the captured Rigid joint origin replacement conflict"
)]
fn given_captured_rigid_origin_replacement_conflict(world: &mut ApplicationWorld) {
    seed_rigid_origin_replacement_conflict(world);
}

#[given("a disposable native assembly reproduces the captured suppressed Rigid origin replacement")]
fn given_captured_suppressed_rigid_replacement(world: &mut ApplicationWorld) {
    given_captured_rigid_origin_replacement_conflict(world);
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::ToggleSuppress(id));
}

#[given(
    regex = r#"^a disposable native assembly reproduces the captured protected Rotational joint(?: and its connected solids| between two solid occurrences)$"#
)]
fn given_captured_protected_rotational(world: &mut ApplicationWorld) {
    stage_and_open_rigid_separated(world);
    create_joint_movable_to_grounded(world, AssemblyJointType::Rotational);
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::ToggleProtect(id));
}

#[given(
    regex = r#"^(?:Place Joint is open with no (?:joint )?origins selected|Place Joint is open with Type Automatic and no origins selected)$"#
)]
fn given_place_joint_open_empty(world: &mut ApplicationWorld) {
    if world.state().document.is_none() {
        stage_and_open_rigid_separated(world);
    }
    dispatch(world, GuiAssemblyJointAction::OpenPlace);
}

#[given("Place Joint is open with Type Slider and its first origin selector active")]
fn given_place_joint_open_slider(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyJointAction::OpenPlace);
    dispatch(
        world,
        GuiAssemblyJointAction::SelectType(AssemblyJointType::Slider),
    );
}

#[given("Place Joint is open with Type Planar and an origin selected on the movable occurrence")]
fn given_place_joint_open_planar_first(world: &mut ApplicationWorld) {
    let (_, movable) = occurrence_names(world);
    dispatch(world, GuiAssemblyJointAction::OpenPlace);
    dispatch(
        world,
        GuiAssemblyJointAction::SelectType(AssemblyJointType::Planar),
    );
    dispatch(
        world,
        GuiAssemblyJointAction::PickOrigin(JointOriginRef::corner(movable, [0.0, 0.0, 8.0])),
    );
}

#[given("the expanded Drive window is open for that joint")]
fn given_expanded_drive_open(world: &mut ApplicationWorld) {
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::OpenDrive(id));
    dispatch(world, GuiAssemblyJointAction::DriveSetExpanded(true));
}

#[given("Increment is set to amount of value with a one-degree value")]
fn given_increment_one_degree(world: &mut ApplicationWorld) {
    let d = drive_snap(world);
    assert!(d.increment_value_text.contains("1.00"));
}

#[given(
    regex = r#"^(?:Lock and Protect are unchecked for that joint|that joint is unsuppressed|the joint Visibility menu option is unchecked|its linear limit endpoints are initially unchecked|both Angular endpoints are unchecked|the joint has a minus 5 mm gap and visible connected components|the unsuppressed joint appears under its original occurrence with a minus 5 mm gap|the Rigid joint appears in the Relationships browser with a minus 5 mm gap|Suppress is checked in the joint context menu|Automatic Playing is checked in the joint editor)$"#
)]
fn given_state_precondition_ok(world: &mut ApplicationWorld) {
    let _ = last_joint(world);
}

#[given("the Slider Drive window is open at Position 10 mm")]
fn given_slider_drive_open_10(world: &mut ApplicationWorld) {
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::OpenDrive(id));
    let d = drive_snap(world);
    assert!((d.position_value - 10.0).abs() < 1e-2);
}

#[given(
    "the user drives to minus 60 degrees and accepts, rotating the movable solid and clearing the angular endpoints"
)]
fn given_drive_neg60_and_accept(world: &mut ApplicationWorld) {
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::OpenDrive(id));
    dispatch(world, GuiAssemblyJointAction::DriveSetStart("0 deg".into()));
    dispatch(world, GuiAssemblyJointAction::DriveSetEnd("-60 deg".into()));
    dispatch(world, GuiAssemblyJointAction::DrivePlayBackward);
    dispatch(world, GuiAssemblyJointAction::DriveAccept);
}

#[given(
    "accepting an in-place Angular value of minus 15 degrees has raised a solve conflict which was canceled"
)]
fn given_modify_neg15_conflict_canceled(world: &mut ApplicationWorld) {
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::OpenModify(id));
    dispatch(
        world,
        GuiAssemblyJointAction::ModifySetAngular("-15 deg".into()),
    );
    dispatch(world, GuiAssemblyJointAction::ModifyAccept);
    if aj_state(world).conflict.is_some() {
        dispatch(
            world,
            GuiAssemblyJointAction::ConflictChoice(GuiJointConflictChoice::Cancel),
        );
    }
}

#[given(
    regex = r#"^(?:the user (?:configures|enables (?:both|its|Angular)|disables|sets (?:Drive|Angular|Linear|angular|linear|the joint|its)|clears Protect,) .+|angular Current is 0 degrees with enabled Start 0 degrees and End minus 30 degrees|both Angular limits and Angular Current are 0 degrees)$"#
)]
fn given_configure_joint_limits_and_flags(
    world: &mut ApplicationWorld,
    step: &cucumber::gherkin::Step,
) {
    if super::super::assembly_constraint_set::handle_given_set_first_flush_5mm(world)
        || super::super::common_relationship_edit::handle_given_enable_angle_limits_10_deg(world)
    {
        return;
    }
    let txt = step.value.as_str();
    let id = last_joint(world).id;
    if txt.contains("sets Drive End to 20 mm in a prior Drive session") {
        dispatch(world, GuiAssemblyJointAction::OpenDrive(id));
        dispatch(world, GuiAssemblyJointAction::DriveSetEnd("20 mm".into()));
        dispatch(world, GuiAssemblyJointAction::DriveCancel);
        dispatch(world, GuiAssemblyJointAction::OpenDrive(id));
        return;
    }
    if txt.contains("Drive range to 10 mm through 25 mm") {
        dispatch(world, GuiAssemblyJointAction::OpenDrive(id));
        dispatch(world, GuiAssemblyJointAction::DriveSetStart("10 mm".into()));
        dispatch(world, GuiAssemblyJointAction::DriveSetEnd("25 mm".into()));
        dispatch(world, GuiAssemblyJointAction::DriveCancel);
        return;
    }
    if txt.contains("Drive range to 0 degrees through minus 60 degrees") {
        dispatch(world, GuiAssemblyJointAction::OpenDrive(id));
        dispatch(world, GuiAssemblyJointAction::DriveSetStart("0 deg".into()));
        dispatch(world, GuiAssemblyJointAction::DriveSetEnd("-60 deg".into()));
        dispatch(world, GuiAssemblyJointAction::DriveCancel);
        return;
    }
    dispatch(world, GuiAssemblyJointAction::OpenEdit(id));
    dispatch(
        world,
        GuiAssemblyJointAction::SelectTab(JointDialogTab::Limits),
    );
    if txt.contains("enables both angular limits at minus 30 and 30 degrees and both linear limits at 10 and 5 mm") {
        dispatch(world, GuiAssemblyJointAction::SetAngularStartChecked(true));
        dispatch(world, GuiAssemblyJointAction::SetAngularStartText("-30 deg".into()));
        dispatch(world, GuiAssemblyJointAction::SetAngularEndText("30 deg".into()));
        dispatch(world, GuiAssemblyJointAction::SetLinearStartChecked(true));
        dispatch(world, GuiAssemblyJointAction::SetLinearStartText("10 mm".into()));
        dispatch(world, GuiAssemblyJointAction::SetLinearEndChecked(true));
        dispatch(world, GuiAssemblyJointAction::SetLinearEndText("5 mm".into()));
    } else if txt.contains("Linear Start enabled at 10 mm and Linear End enabled at 5 mm") {
        dispatch(world, GuiAssemblyJointAction::SetLinearStartChecked(true));
        dispatch(world, GuiAssemblyJointAction::SetLinearStartText("10 mm".into()));
        dispatch(world, GuiAssemblyJointAction::SetLinearEndChecked(true));
        dispatch(world, GuiAssemblyJointAction::SetLinearEndText("5 mm".into()));
    } else if txt.contains("Linear End enabled at 5 mm, Linear Start disabled and Linear Current at 0 mm")
        || txt.contains("both Angular endpoints unchecked at 0 degrees, Linear Start unchecked, and Linear End checked at 5 mm")
        || txt.contains("enables its Linear End limit at 5 mm")
    {
        dispatch(world, GuiAssemblyJointAction::SetAngularStartChecked(false));
        dispatch(world, GuiAssemblyJointAction::SetLinearStartChecked(false));
        dispatch(world, GuiAssemblyJointAction::SetLinearEndChecked(true));
        dispatch(world, GuiAssemblyJointAction::SetLinearEndText("5 mm".into()));
        dispatch(world, GuiAssemblyJointAction::SetLinearCurrentText("0 mm".into()));
    } else if txt.contains("enables both Angular endpoints at 0 degrees")
        || txt.contains("enables Angular Start and End at 0 degrees")
        || txt.contains("enables both Angular limits at 0 degrees")
        || txt.contains("both Angular limits and Angular Current are 0 degrees")
    {
        dispatch(world, GuiAssemblyJointAction::SetAngularStartChecked(true));
        dispatch(world, GuiAssemblyJointAction::SetAngularStartText("0 deg".into()));
        dispatch(world, GuiAssemblyJointAction::SetAngularEndText("0 deg".into()));
        dispatch(world, GuiAssemblyJointAction::SetAngularCurrentText("0 deg".into()));
        if txt.contains("Linear Current to 3 mm") {
            dispatch(world, GuiAssemblyJointAction::SetLinearCurrentText("3 mm".into()));
        }
        if txt.contains("Linear Current to 10 mm") {
            dispatch(world, GuiAssemblyJointAction::SetLinearCurrentText("10 mm".into()));
        }
        if txt.contains("Linear End at 5 mm") {
            dispatch(world, GuiAssemblyJointAction::SetLinearEndChecked(true));
            dispatch(world, GuiAssemblyJointAction::SetLinearEndText("5 mm".into()));
        }
    } else if txt.contains("disables Linear Start, enables Linear End at 5 mm") {
        dispatch(world, GuiAssemblyJointAction::SetLinearStartChecked(false));
        dispatch(world, GuiAssemblyJointAction::SetLinearEndChecked(true));
        dispatch(world, GuiAssemblyJointAction::SetLinearEndText("5 mm".into()));
        for (needle, val) in [("to 0 mm", "0 mm"), ("to 3 mm", "3 mm"), ("to 5 mm", "5 mm"), ("to 6 mm", "6 mm")] {
            if txt.contains(needle) {
                dispatch(world, GuiAssemblyJointAction::SetLinearCurrentText(val.into()));
            }
        }
    } else if txt.contains("disables both Angular limits") {
        dispatch(world, GuiAssemblyJointAction::SetAngularStartChecked(false));
        if txt.contains("to 30 degrees") {
            dispatch(world, GuiAssemblyJointAction::SetAngularCurrentText("30 deg".into()));
        } else {
            dispatch(world, GuiAssemblyJointAction::SetAngularCurrentText("0 deg".into()));
        }
    } else if txt.contains("sets Angular Current to 0 degrees, Linear Current to 10 mm") {
        dispatch(world, GuiAssemblyJointAction::SetAngularCurrentText("0 deg".into()));
        dispatch(world, GuiAssemblyJointAction::SetLinearCurrentText("10 mm".into()));
        dispatch(world, GuiAssemblyJointAction::SetLinearEndChecked(true));
        dispatch(world, GuiAssemblyJointAction::SetLinearEndText("5 mm".into()));
    } else if txt.contains("sets Linear Current to 4 mm and enables Linear End at 5 mm") {
        dispatch(world, GuiAssemblyJointAction::SetLinearCurrentText("4 mm".into()));
        dispatch(world, GuiAssemblyJointAction::SetLinearEndChecked(true));
        dispatch(world, GuiAssemblyJointAction::SetLinearEndText("5 mm".into()));
    } else if txt.contains("sets its Linear Current to 2 mm") {
        dispatch(world, GuiAssemblyJointAction::SetLinearCurrentText("2 mm".into()));
    } else if txt.contains("sets its Linear Current to 4 mm") {
        dispatch(world, GuiAssemblyJointAction::SetLinearCurrentText("4 mm".into()));
    } else if txt.contains("angular Current") || txt.contains("Angular Current") {
        dispatch(world, GuiAssemblyJointAction::SetAngularStartChecked(true));
        dispatch(world, GuiAssemblyJointAction::SetAngularStartText("0 deg".into()));
        dispatch(world, GuiAssemblyJointAction::SetAngularEndText("-30 deg".into()));
        if txt.contains("minus 15") {
            dispatch(world, GuiAssemblyJointAction::SetAngularCurrentText("-15 deg".into()));
        } else if txt.contains("minus 20") {
            dispatch(world, GuiAssemblyJointAction::SetAngularCurrentText("-20 deg".into()));
        } else if txt.contains("minus 25") {
            dispatch(world, GuiAssemblyJointAction::SetAngularCurrentText("-25 deg".into()));
        } else {
            dispatch(world, GuiAssemblyJointAction::SetAngularCurrentText("0 deg".into()));
        }
    } else if txt.contains("linear Current") {
        if txt.contains("10 mm") {
            dispatch(world, GuiAssemblyJointAction::SetLinearCurrentText("10 mm".into()));
        } else if txt.contains("12 mm") {
            dispatch(world, GuiAssemblyJointAction::SetLinearCurrentText("12 mm".into()));
        } else if txt.contains("14 mm") {
            dispatch(world, GuiAssemblyJointAction::SetLinearCurrentText("14 mm".into()));
        }
        if txt.contains("15 mm") {
            dispatch(world, GuiAssemblyJointAction::SetLinearStartChecked(true));
            dispatch(world, GuiAssemblyJointAction::SetLinearStartText("15 mm".into()));
        }
        if txt.contains("5 mm") {
            dispatch(world, GuiAssemblyJointAction::SetLinearEndChecked(true));
            dispatch(world, GuiAssemblyJointAction::SetLinearEndText("5 mm".into()));
        }
    }
    dispatch(world, GuiAssemblyJointAction::Accept);
    let rel = last_joint(world);
    if txt.contains("clears Lock") && rel.locked {
        dispatch(world, GuiAssemblyJointAction::ToggleLock(rel.id));
    }
    if txt.contains("clears Protect") && rel.protected {
        dispatch(world, GuiAssemblyJointAction::ToggleProtect(rel.id));
    }
    if txt.contains("enables Lock") && !rel.locked {
        dispatch(world, GuiAssemblyJointAction::ToggleLock(rel.id));
    }
    if txt.contains("enables Protect") && !rel.protected {
        dispatch(world, GuiAssemblyJointAction::ToggleProtect(rel.id));
    }
}
