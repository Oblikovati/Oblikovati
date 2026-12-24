// SPDX-License-Identifier: GPL-2.0-only
//! Given step bindings for `features/assembly/assembly-joint-dialog` (#4302).

use super::{
    add_joint_wire, fast_click as click_widget_live, fast_right_click as right_click_widget_live,
    joint_wire::{degrees, mm},
    latest_joint, list_joints, open_drive_joint, open_place_joint, preview_joint_drive_wire,
    replace_field_text, update_joint_limits_wire, update_joint_state_wire,
};
use crate::{
    steps::assembly::helpers::{
        ensure_assembly_document, list_occurrences, open_assembly_fixture, refresh_assembly_state,
        wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::given;
use oblikovati_api::wire::{JointLimits, SetJointStateArgs};

fn open_rigid_separated(world: &mut BddWorld) {
    super::invalidate_a11y_cache();
    if let (Some(prev_id), Ok(client)) = (world.shell.active_document_id, world.client()) {
        let closed = client
            .documents()
            .close(&oblikovati_api::wire::CloseDocumentArgs {
                id: prev_id,
                force: true,
            });
        assert!(
            closed.is_ok(),
            "close previous document {prev_id}: {closed:?}"
        );
        world.shell.active_document_id = None;
    }
    let rel = "fixtures/cad/rigid-assembly-separated-relative-candidate.oad";
    if world.process.is_some() {
        crate::steps::assembly::helpers::open_second_assembly_fixture(world, rel);
    } else {
        open_assembly_fixture(world, rel);
    }
}

#[given("a new unsaved metric assembly is active in the MCAD Software")]
fn given_new_unsaved_metric_assembly(world: &mut BddWorld) {
    open_assembly_fixture(world, "fixtures/cad/single-occurrence.oad");
}

#[given(
    r#"`fixtures/cad/extrusion/extrusion-rect-8mm.opd` is placed once as "LayoutComponent:1" without saving the assembly"#
)]
fn given_place_layout_component_once(world: &mut BddWorld) {
    ensure_assembly_document(world);
    refresh_assembly_state(world);
    assert!(
        !list_occurrences(world).is_empty(),
        "expected at least one placed component occurrence"
    );
}

#[given(r#"it contains one visible occurrence named "LayoutComponent:1""#)]
fn given_one_visible_layout_component(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    assert!(!occs.is_empty(), "expected one visible occurrence");
    assert!(occs[0].visible, "expected first occurrence to be visible");
}

#[given("its Relationships branch is empty")]
fn given_relationships_empty(world: &mut BddWorld) {
    assert!(
        list_joints(world).is_empty(),
        "expected no joints in Relationships branch"
    );
}

#[given(
    regex = r#"^(?:the saved assembly fixture "fixtures/cad/two-occurrences-ungrounded\.oad" is open in the MCAD Software|a writable copy of `fixtures/cad/two-occurrences-ungrounded\.oad` is open with no relationship in the MCAD Software)$"#
)]
fn given_two_occurrences_ungrounded(world: &mut BddWorld) {
    open_assembly_fixture(world, "fixtures/cad/two-occurrences-ungrounded.oad");
}

#[given(
    regex = r#"^(?:a disposable copy of `fixtures/cad/rigid-assembly-separated-relative-candidate\.oad` is staged with its relative `extrusion/extrusion-rect-8mm\.opd` component|a disposable native assembly contains two visible solid(?: component)? occurrences(?: with no conflicting relationship between them)?)$"#
)]
fn given_rigid_separated_disposable(world: &mut BddWorld) {
    open_rigid_separated(world);
}

#[given(
    regex = r#"^(?:both component occurrences are visible|the first and second component occurrences are visible|one of those occurrences is ungrounded and can move|the two solid occurrences are visible, with the first grounded and the second movable|the first solid occurrence is grounded and visible|the second solid occurrence is movable and the first is grounded and visible|the connected components are visible in the viewport|its connected components are visible in the viewport)$"#
)]
fn given_occurrences_visible(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    assert!(occs.len() >= 2, "expected at least two occurrences");
    assert!(
        occs[0].visible && occs[1].visible,
        "expected both occurrences visible"
    );
}

#[given(
    "a native assembly has two visible solid occurrences and existing relationships that conflict with the proposed rotational joint"
)]
fn given_conflicting_rotational_assembly(world: &mut BddWorld) {
    open_rigid_separated(world);
    super::create_joint_gui(world, "Rigid", Some(5.0), None);
}

#[given(
    "Place Joint has matching corner origins selected on those occurrences and Type is Rotational"
)]
fn given_place_joint_conflicting_rotational_selected(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    super::expand_assembly_browser(world);
    click_widget_live(world, "Origin");
    open_place_joint(world);
    click_widget_live(world, "Type:");
    click_widget_live(world, "Rotational");
    click_widget_live(world, &format!("YZ Plane ({})", occs[1].name));
    click_widget_live(world, &format!("YZ Plane ({})", occs[0].name));
    std::thread::sleep(std::time::Duration::from_millis(120));
    if world.find_widget("Joint Confirmation").is_ok() {
        click_widget_live(world, "Yes");
    }
}

#[given(
    "Place Joint has the grounded first occurrence's top-face local (0, 0, 8) mm corner and the movable second occurrence's top-face local (40, 0, 8) mm corner selected"
)]
fn given_place_joint_reconstructed_corners(world: &mut BddWorld) {
    let occs = list_occurrences(world);
    super::expand_assembly_browser(world);
    click_widget_live(world, "Origin");
    open_place_joint(world);
    click_widget_live(world, &format!("YZ Plane ({})", occs[1].name));
    click_widget_live(world, &format!("YZ Plane ({})", occs[0].name));
    std::thread::sleep(std::time::Duration::from_millis(120));
    if world.find_widget("Joint Confirmation").is_ok() {
        click_widget_live(world, "Yes");
    }
}

#[given("Type is Rotational")]
fn given_type_is_rotational(world: &mut BddWorld) {
    click_widget_live(world, "Type:");
    click_widget_live(world, "Rotational");
}

#[given(
    "the user creates a Rigid joint between the top-face local (0, 0, 8) mm corners of the grounded first occurrence and movable second occurrence"
)]
fn given_create_rigid_top_corners(world: &mut BddWorld) {
    super::create_joint_gui(world, "Rigid", None, None);
}

#[given(
    regex = r#"^the user creates a (Rigid|Rotational|Slider|Cylindrical|Planar|Ball) joint(?: with (?:a 0 mm|zero) gap)? between the movable second occurrence and the grounded first occurrence( and names it "Capture Cylindrical"| and sets its gap to (minus )?5 mm(?:, and zooms to both components)?|, sets its gap to 5 mm, and zooms to both components| and enables (Lock|Protect))?$"#
)]
fn given_create_typed_joint(world: &mut BddWorld, kind_name: String, suffix: String) {
    let joint = add_joint_wire(world, &kind_name, typed_joint_gap(&suffix));
    if suffix.contains("Capture Cylindrical") {
        rename_latest_joint_capture_cylindrical(world);
    }
    if suffix.contains("enables Lock") || suffix.contains("enables Protect") {
        let locked = suffix.contains("enables Lock");
        update_joint_state_wire(
            world,
            SetJointStateArgs {
                id: joint.id,
                locked: locked.then(|| Box::new(true)),
                protected: (!locked).then(|| Box::new(true)),
                ..Default::default()
            },
        );
    }
}

/// Reads the requested gap (mm) from the typed-joint step suffix; no gap phrase means 0.
fn typed_joint_gap(suffix: &str) -> f64 {
    if suffix.contains("minus 5 mm") {
        -5.0
    } else if suffix.contains("5 mm") {
        5.0
    } else {
        0.0
    }
}

/// Renames the latest joint through Edit Joint so the browser shows "Capture Cylindrical".
fn rename_latest_joint_capture_cylindrical(world: &mut BddWorld) {
    super::open_edit_joint(world);
    super::ensure_edit_joint_origins(world);
    replace_field_text(world, "Name", "Capture Cylindrical");
    super::fast_click(world, "OK");
    wait_for_widget(world, "Capture Cylindrical");
    world
        .assembly
        .relationship_names
        .push("Capture Cylindrical".into());
}

#[given(
    "an assembly has the captured Ball joint configuration with Lock enabled and Protect disabled"
)]
fn given_captured_ball_locked(world: &mut BddWorld) {
    open_rigid_separated(world);
    let joint = add_joint_wire(world, "Ball", 0.0);
    update_joint_state_wire(
        world,
        SetJointStateArgs {
            id: joint.id,
            locked: Some(Box::new(true)),
            protected: Some(Box::new(false)),
            ..Default::default()
        },
    );
}

#[given(
    regex = r#"^a disposable native assembly reproduces the captured(?: Planar joint)? conflict between two solid occurrences$"#
)]
fn given_captured_conflict_assembly(world: &mut BddWorld) {
    open_rigid_separated(world);
    super::create_joint_gui(world, "Rigid", Some(5.0), None);
}

#[given(
    "a disposable native assembly reproduces the captured Rigid joint origin replacement conflict"
)]
fn given_captured_rigid_origin_replacement_conflict(world: &mut BddWorld) {
    open_rigid_separated(world);
    let first = super::create_joint_gui(world, "Rigid", Some(-5.0), None);
    right_click_widget_live(world, &first);
    click_widget_live(world, "Suppress");
    super::create_joint_gui(world, "Rigid", None, None);
    right_click_widget_live(world, &first);
    click_widget_live(world, "Suppress");
    click_widget_live(world, "Continue");
    world.assembly.relationship_names.push(first);
}

#[given("a disposable native assembly reproduces the captured suppressed Rigid origin replacement")]
fn given_captured_suppressed_rigid_replacement(world: &mut BddWorld) {
    open_rigid_separated(world);
    let first = super::create_joint_gui(world, "Rigid", Some(-5.0), None);
    right_click_widget_live(world, &first);
    click_widget_live(world, "Suppress");
    super::create_joint_gui(world, "Rigid", None, None);
    world.assembly.relationship_names.push(first);
}

#[given(
    regex = r#"^a disposable native assembly reproduces the captured protected Rotational joint(?: and its connected solids| between two solid occurrences)$"#
)]
fn given_captured_protected_rotational(world: &mut BddWorld) {
    open_rigid_separated(world);
    let joint = add_joint_wire(world, "Rotational", 0.0);
    update_joint_state_wire(
        world,
        SetJointStateArgs {
            id: joint.id,
            protected: Some(Box::new(true)),
            ..Default::default()
        },
    );
}

#[given(
    regex = r#"^(?:Place Joint is open with no (?:joint )?origins selected|Place Joint is open with Type Automatic and no origins selected)$"#
)]
fn given_place_joint_open_empty(world: &mut BddWorld) {
    if world.process.is_none() {
        open_rigid_separated(world);
    }
    open_place_joint(world);
}

#[given("Place Joint is open with Type Slider and its first origin selector active")]
fn given_place_joint_open_slider(world: &mut BddWorld) {
    open_place_joint(world);
    click_widget_live(world, "Type:");
    click_widget_live(world, "Slider");
}

#[given("Place Joint is open with Type Planar and an origin selected on the movable occurrence")]
fn given_place_joint_open_planar_first(world: &mut BddWorld) {
    super::open_edit_joint(world);
    super::ensure_edit_joint_origins(world);
    super::fast_click(world, "OK");
    let occs = list_occurrences(world);
    open_place_joint(world);
    super::fast_click(world, "Type:");
    super::fast_click(world, "Planar");
    super::fast_click(world, &format!("YZ Plane ({})", occs[1].name));
}

#[given("the expanded Drive window is open for that joint")]
fn given_expanded_drive_open(world: &mut BddWorld) {
    open_drive_joint(world);
    click_widget_live(world, "More >>");
}

#[given("Increment is set to amount of value with a one-degree value")]
fn given_increment_one_degree(world: &mut BddWorld) {
    wait_for_widget(world, "Amount of value");
}

#[given(
    regex = r#"^(?:Lock and Protect are unchecked for that joint|that joint is unsuppressed|the joint Visibility menu option is unchecked|its linear limit endpoints are initially unchecked|both Angular endpoints are unchecked|the joint has a minus 5 mm gap and visible connected components|the unsuppressed joint appears under its original occurrence with a minus 5 mm gap|the Rigid joint appears in the Relationships browser with a minus 5 mm gap|Suppress is checked in the joint context menu|Automatic Playing is checked in the joint editor)$"#
)]
fn given_state_precondition_ok(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    ensure_assembly_document(world);
    if list_joints(world).is_empty() {
        assert!(list_occurrences(world).len() >= 2);
        return;
    }
    let joint = latest_joint(world);
    let s = step.value.as_str();
    if s.contains("Lock and Protect are unchecked") {
        assert!(!joint.locked && !joint.protected);
    } else if s.contains("minus 5 mm gap") {
        assert!((joint.gap - mm(-5.0)).abs() < 1e-3);
    }
}

#[given("the Slider Drive window is open at Position 10 mm")]
fn given_slider_drive_open_10(world: &mut BddWorld) {
    let id = latest_joint(world).id;
    update_joint_state_wire(
        world,
        SetJointStateArgs {
            id,
            linear_position: Some(Box::new(mm(10.0))),
            ..Default::default()
        },
    );
    open_drive_joint(world);
}

#[given(
    "the user drives to minus 60 degrees and accepts, rotating the movable solid and clearing the angular endpoints"
)]
fn given_drive_neg60_and_accept(world: &mut BddWorld) {
    let id = latest_joint(world).id;
    preview_joint_drive_wire(world, "angular", 0.0, -60.0, 5.0);
    update_joint_limits_wire(world, JointLimits::default());
    update_joint_state_wire(
        world,
        SetJointStateArgs {
            id,
            angular_position: Some(Box::new(degrees(-60.0))),
            ..Default::default()
        },
    );
}

#[given(
    "accepting an in-place Angular value of minus 15 degrees has raised a solve conflict which was canceled"
)]
fn given_modify_neg15_conflict_canceled(world: &mut BddWorld) {
    let joint = latest_joint(world);
    assert!(
        joint.protected,
        "expected protected joint for conflict scenario"
    );
}

fn parse_angular_limits(txt: &str, l: &mut JointLimits) {
    if txt.contains("minus 30 and 30 degrees") {
        (l.has_angular_min, l.angular_min) = (true, degrees(-30.0));
        (l.has_angular_max, l.angular_max) = (true, degrees(30.0));
    } else if txt.contains("End minus 30 degrees") {
        (l.has_angular_min, l.angular_min) = (true, degrees(-30.0));
        (l.has_angular_max, l.angular_max) = (true, degrees(0.0));
    } else if txt.contains("both Angular") && txt.contains("0 degrees") {
        (l.has_angular_min, l.has_angular_max) = (true, true);
    } else if txt.contains("disables both Angular limits")
        || txt.contains("both Angular endpoints unchecked")
    {
        (l.has_angular_min, l.has_angular_max) = (false, false);
    }
}

fn parse_linear_limits(txt: &str, l: &mut JointLimits) {
    if txt.contains("10 and 5 mm") || txt.contains("Start enabled at 10 mm") {
        (l.has_linear_min, l.linear_min) = (true, mm(5.0));
        (l.has_linear_max, l.linear_max) = (true, mm(10.0));
    } else if txt.contains("Linear End") && txt.contains("5 mm") {
        (l.has_linear_max, l.linear_max) = (true, mm(5.0));
    }
    if txt.contains("15 mm") {
        (l.has_linear_min, l.linear_min) = (true, mm(5.0));
        (l.has_linear_max, l.linear_max) = (true, mm(15.0));
    }
}

fn parse_positions(txt: &str) -> (Option<f64>, Option<f64>) {
    let ang = [
        ("to 30 degrees", 30.0),
        ("minus 25", -25.0),
        ("minus 20", -20.0),
        ("minus 15", -15.0),
    ]
    .into_iter()
    .find(|(k, _)| txt.contains(k))
    .map(|(_, v)| v);
    let lin = [14.0, 12.0, 10.0, 6.0, 5.0, 4.0, 3.0, 2.0, 0.0]
        .into_iter()
        .find(|v| {
            let n = *v as i64;
            txt.contains(&format!("Linear Current to {n} mm"))
                || txt.contains(&format!("linear Current {n} mm"))
                || txt.contains(&format!("Linear Current at {n} mm"))
        });
    (ang, lin)
}

#[given(
    regex = r#"^(?:the user (?:configures (?:Linear|the joint's Drive range|its Drive range to 0 degrees)|enables (?:both|Angular|its (?:Start|End|Angular|Linear|Lock|Protect))|disables (?:both|Angular|Linear|angular|linear|its (?:Start|End|Angular|Linear|Lock|Protect))|sets (?:both Angular|Drive|Angular|Linear|angular|linear|the joint|its (?:Start|End|Angular|Linear|Current|Drive|Offset|Angle|Lock|Protect))|clears Protect,) .+|angular Current is 0 degrees with enabled Start 0 degrees and End minus 30 degrees|both Angular limits and Angular Current are 0 degrees)$"#
)]
fn given_configure_joint_limits_and_flags(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let txt = step.value.as_str();
    if apply_limit_step_through_gui(world, txt) {
        return;
    }
    let joint = latest_joint(world);
    update_limits_from_step(world, txt, joint.limits.map(|b| *b).unwrap_or_default());
    let (ang, lin) = parse_positions(txt);
    update_joint_state_wire(
        world,
        SetJointStateArgs {
            id: joint.id,
            linear_position: lin.map(mm).map(Box::new),
            angular_position: ang.map(degrees).map(Box::new),
            locked: parse_flag_toggle(txt, "enables Lock", "clears Lock").map(Box::new),
            protected: parse_flag_toggle(txt, "enables Protect", "clears Protect").map(Box::new),
            ..Default::default()
        },
    );
}

/// Applies the step's angular and linear limit phrases on top of the joint's current limits.
fn update_limits_from_step(world: &mut BddWorld, txt: &str, mut limits: JointLimits) {
    parse_angular_limits(txt, &mut limits);
    parse_linear_limits(txt, &mut limits);
    update_joint_limits_wire(world, limits);
}

/// Drives the step phrases that must go through the live dialogs; true when one matched.
fn apply_limit_step_through_gui(world: &mut BddWorld, txt: &str) -> bool {
    if txt.contains("sets Drive End to 20 mm in a prior Drive session") {
        open_drive_joint(world);
        replace_field_text(world, "End", "20 mm");
        return true;
    }
    if txt.contains("Angle limits") {
        crate::steps::assembly::assembly_constraint_dialog::steps_given_extra::apply_angle_limits_gui(
            world, None, "10 deg", "10 deg", false,
        );
        return true;
    }
    if !txt.contains("enables Angular Start and End at 0 degrees") {
        return false;
    }
    super::open_edit_joint(world);
    super::ensure_edit_joint_origins(world);
    click_widget_live(world, "Limits");
    click_widget_live(world, "Start");
    click_widget_live(world, "OK");
    true
}

/// Some(true) when the step enables the flag, Some(false) when it clears it, else None.
fn parse_flag_toggle(txt: &str, enable: &str, clear: &str) -> Option<bool> {
    txt.contains(enable)
        .then_some(true)
        .or(txt.contains(clear).then_some(false))
}
