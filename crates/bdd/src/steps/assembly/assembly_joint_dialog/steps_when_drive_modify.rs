// SPDX-License-Identifier: GPL-2.0-only
//! When step bindings for Joint Drive, Modify, Conflict, Diagnose, and Undo (#4302).

use super::{
    fast_click as click_widget_live, open_drive_joint, open_edit_joint, open_modify_joint,
    preview_joint_drive_wire, replace_field_text,
};
use crate::{steps::assembly::helpers::wait_for_widget, world::BddWorld};
use cucumber::when;

#[when(
    regex = r#"^the user (?:chooses|opens) Drive from (?:the joint(?: browser)? context menu|that joint in the model browser|the (?:Slider )?joint in the Relationships browser)$"#
)]
fn when_open_drive(world: &mut BddWorld) {
    open_drive_joint(world);
}

#[when("reopens Drive for the same joint")]
fn when_reopen_drive(world: &mut BddWorld) {
    open_drive_joint(world);
}

#[when("the user opens Drive and selects the Linear parameter")]
fn when_open_drive_select_linear(world: &mut BddWorld) {
    open_drive_joint(world);
    click_widget_live(world, "Parameter");
    click_widget_live(world, "Linear");
}

#[when("the user selects Linear as the drive parameter")]
fn when_select_linear_drive_param(world: &mut BddWorld) {
    click_widget_live(world, "Parameter");
    click_widget_live(world, "Linear");
}

#[when("the user expands the Drive window")]
fn when_expand_drive(world: &mut BddWorld) {
    let expander = if world.assembly.active_dialog.as_deref() == Some("Drive Joint") {
        "More >>"
    } else {
        ">>"
    };
    click_widget_live(world, expander);
}

#[when("the user selects total number of steps")]
fn when_select_total_steps(world: &mut BddWorld) {
    click_widget_live(world, "Total number of steps");
}

#[when("the user selects Start/End/Start under Repetitions")]
fn when_select_start_end_start(world: &mut BddWorld) {
    click_widget_live(world, "Start/End/Start");
}

#[when(
    regex = r#"^the user (?:plays forward from Start to End|starts forward playback|plays in the opposite direction|plays the (?:angular|linear) drive forward)$"#
)]
fn when_drive_play_forward(world: &mut BddWorld) {
    preview_joint_drive_wire(world, "natural", 0.0, 10.0, 1.0);
    click_widget_live(world, "Play Forward");
}

#[when(regex = r#"^the user (?:plays in reverse|plays the (?:angular|linear) drive backward)$"#)]
fn when_drive_play_backward(world: &mut BddWorld) {
    preview_joint_drive_wire(world, "natural", 10.0, 0.0, 1.0);
    click_widget_live(world, "Play Reverse");
}

#[when("the user selects Linear and plays forward from 0 mm to 10 mm")]
fn when_drive_linear_forward(world: &mut BddWorld) {
    click_widget_live(world, "Parameter");
    click_widget_live(world, "Linear");
    preview_joint_drive_wire(world, "linear", 0.0, 10.0, 1.0);
    click_widget_live(world, "Play Forward");
}

#[when("the user selects Angular and plays forward to its End")]
fn when_drive_angular_forward(world: &mut BddWorld) {
    for attempt in 0..2 {
        click_widget_live(world, "Parameter");
        std::thread::sleep(std::time::Duration::from_millis(60));
        if let Ok(nodes) = world.query_widgets()
            && let Some(pt) = nodes
                .iter()
                .find(|n| n.name.eq_ignore_ascii_case("Angular") && n.role.contains("list"))
                .and_then(|n| n.center())
        {
            world.click_at(pt).expect("select Angular parameter");
            break;
        }
        if attempt == 1 {
            click_widget_live(world, "Angular");
        }
    }
    click_widget_live(world, "Play Forward");
}

#[when("the user sets the Drive End to 20 mm and plays forward")]
fn when_drive_set_end_20_play(world: &mut BddWorld) {
    let found = super::wait_for_all_widgets(world, &["End", "Play Forward"]);
    super::type_into_center(world, found[0].center().expect("End"), "End", "20 mm");
    preview_joint_drive_wire(world, "linear", 10.0, 20.0, 1.0);
    world
        .click_at(found[1].center().expect("Play Forward"))
        .expect("click Play Forward");
}

#[when("the user changes Drive End to 25 mm and cancels without playing")]
fn when_drive_set_end_25_cancel(world: &mut BddWorld) {
    let found = super::wait_for_all_widgets(world, &["End", "Cancel"]);
    super::type_into_center(world, found[0].center().expect("End"), "End", "25 mm");
    world
        .click_at(found[1].center().expect("Cancel"))
        .expect("click Cancel");
    world.assembly.active_dialog = None;
}

#[when("the user changes Drive End to minus 60 degrees and plays in reverse again")]
fn when_drive_set_end_neg60_reverse(world: &mut BddWorld) {
    let found = super::wait_for_all_widgets(world, &["End", "Play Reverse"]);
    super::type_into_center(world, found[0].center().expect("End"), "End", "-60 deg");
    preview_joint_drive_wire(world, "angular", 0.0, -60.0, 5.0);
    world
        .click_at(found[1].center().expect("Play Reverse"))
        .expect("click Play Reverse");
}

#[when("the user opens Drive and plays forward")]
fn when_open_drive_play_forward(world: &mut BddWorld) {
    open_drive_joint(world);
    when_drive_play_forward(world);
}

#[when("the user opens Drive and plays in reverse")]
fn when_open_drive_play_reverse(world: &mut BddWorld) {
    open_drive_joint(world);
    when_drive_play_backward(world);
}

#[when("the user opens Drive and changes Drive End to minus 25 degrees")]
fn when_open_drive_set_end_neg25(world: &mut BddWorld) {
    open_drive_joint(world);
    replace_field_text(world, "End", "-25 deg");
}

#[when("plays in reverse and accepts at Position minus 25 degrees")]
fn when_drive_reverse_and_accept(world: &mut BddWorld) {
    preview_joint_drive_wire(world, "angular", 0.0, -25.0, 5.0);
    click_widget_live(world, "Play Reverse");
    click_widget_live(world, "OK");
    world.assembly.active_dialog = None;
}

#[when("the user accepts Drive and reopens the joint's Limits tab")]
fn when_drive_accept_reopen_limits(world: &mut BddWorld) {
    click_widget_live(world, "OK");
    world.assembly.active_dialog = None;
    open_edit_joint(world);
    click_widget_live(world, "Limits");
}

#[when(regex = r#"^the user cancels Drive and reopens the joint's Limits(?: tab)?$"#)]
fn when_drive_cancel_reopen_limits(world: &mut BddWorld) {
    click_widget_live(world, "Cancel");
    world.assembly.active_dialog = None;
    open_edit_joint(world);
    click_widget_live(world, "Limits");
}

#[when("the user cancels Drive and reopens the joint context menu")]
fn when_drive_cancel_reopen_menu(world: &mut BddWorld) {
    click_widget_live(world, "Cancel");
    world.assembly.active_dialog = None;
    super::right_click_latest_joint(world);
}

#[when(
    regex = r#"^the user (?:chooses|opens) Modify(?: from (?:the joint's browser context menu|its browser context menu|the joint browser menu|the joint context menu))?$"#
)]
fn when_open_modify(world: &mut BddWorld) {
    open_modify_joint(world);
}

#[when("the user opens the joint's in-place Modify controls")]
fn when_open_in_place_modify(world: &mut BddWorld) {
    open_modify_joint(world);
}

#[when("opens the floating toolbar options menu")]
fn when_open_modify_options(world: &mut BddWorld) {
    click_widget_live(world, "Options");
}

#[when(
    regex = r#"^(?:the user changes Linear to 2 mm|the user enters 4 mm in the toolbar's Linear field|replaces the Linear value with 6 mm|the user replaces the text with "7 mm \+ 3 mm"|replaces the Linear value with the unrecognized expression "nonsense")$"#
)]
fn when_modify_set_linear_expr(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    let val = if s.contains("nonsense") {
        "nonsense"
    } else if s.contains("2 mm") {
        "2 mm"
    } else if s.contains("4 mm") {
        "4 mm"
    } else if s.contains("6 mm") {
        "6 mm"
    } else {
        "7 mm + 3 mm"
    };
    replace_field_text(world, "Linear", val);
}

#[when(
    regex = r#"^the user chooses Modify and enters (?:(3|4) mm in the Linear field|Linear (14) mm)$"#
)]
fn when_open_modify_set_linear(world: &mut BddWorld, a: String, b: String) {
    open_modify_joint(world);
    let val = if !a.is_empty() { a } else { b };
    replace_field_text(world, "Linear", &format!("{val} mm"));
}

#[when("enters 4 mm in Linear and 30 degrees in Angular")]
fn when_modify_linear_4_angular_30(world: &mut BddWorld) {
    let found = super::wait_for_all_widgets(world, &["Linear", "Angular"]);
    super::type_into_center(world, found[0].center().expect("Linear"), "Linear", "4 mm");
    super::type_into_center(
        world,
        found[1].center().expect("Angular"),
        "Angular",
        "30 deg",
    );
}

#[when(
    regex = r#"^(?:the user replaces the Angular value with (0|30) degrees|replaces the Angular value with 30 degrees|enters minus 15 degrees for Angular|the user replaces Angular with minus 60 degrees)$"#
)]
fn when_modify_set_angular(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    let val = if s.contains("minus 60") {
        "-60 deg"
    } else if s.contains("minus 15") {
        "-15 deg"
    } else if s.contains("30") {
        "30 deg"
    } else {
        "0 deg"
    };
    replace_field_text(world, "Angular", val);
}

#[when("the user replaces the Angular value with 30 degrees and cancels Modify")]
fn when_modify_angular_30_cancel(world: &mut BddWorld) {
    let found = super::wait_for_all_widgets(world, &["Angular", "Cancel"]);
    super::type_into_center(
        world,
        found[0].center().expect("Angular"),
        "Angular",
        "30 deg",
    );
    world
        .click_at(found[1].center().expect("Cancel"))
        .expect("click Cancel");
    world.assembly.active_dialog = None;
}

#[when(
    regex = r#"^(?:the user chooses Modify and accepts Angular minus (15|20) degrees|chooses Modify and accepts Angular minus (15) degrees)$"#
)]
fn when_open_modify_accept_angular(world: &mut BddWorld, a: String, b: String) {
    open_modify_joint(world);
    let val = if !a.is_empty() { a } else { b };
    let found = super::wait_for_all_widgets(world, &["Angular", "Accept"]);
    super::type_into_center(
        world,
        found[0].center().expect("Angular"),
        "Angular",
        &format!("-{val} deg"),
    );
    world
        .click_at(found[1].center().expect("Accept"))
        .expect("click Accept");
    world.assembly.active_dialog = None;
}

#[when("the user replaces Angular with minus 15 degrees and accepts")]
fn when_modify_angular_neg15_accept(world: &mut BddWorld) {
    let found = super::wait_for_all_widgets(world, &["Angular", "Accept"]);
    super::type_into_center(
        world,
        found[0].center().expect("Angular"),
        "Angular",
        "-15 deg",
    );
    world
        .click_at(found[1].center().expect("Accept"))
        .expect("click Accept");
    world.assembly.active_dialog = None;
}

#[when(
    regex = r#"^(?:the user replaces the gap with 5 mm and accepts|the user enters 5 mm and accepts|modifies the Planar gap to 5 mm and accepts)$"#
)]
fn when_modify_gap_5_accept(world: &mut BddWorld) {
    if world.assembly.active_dialog.as_deref() != Some("Modify Joint") {
        open_modify_joint(world);
    }
    let found = super::wait_for_all_widgets(world, &["Gap", "Accept"]);
    super::type_into_center(world, found[0].center().expect("Gap"), "Gap", "5 mm");
    world
        .click_at(found[1].center().expect("Accept"))
        .expect("click Accept");
    world.assembly.active_dialog = None;
}

#[when("the user enters 12 mm and accepts the modification")]
fn when_modify_linear_12_accept(world: &mut BddWorld) {
    let found = super::wait_for_all_widgets(world, &["Linear", "Accept"]);
    super::type_into_center(world, found[0].center().expect("Linear"), "Linear", "12 mm");
    world
        .click_at(found[1].center().expect("Accept"))
        .expect("click Accept");
    world.assembly.active_dialog = None;
}

#[when("the user accepts the in-place modification")]
fn when_modify_accept(world: &mut BddWorld) {
    click_widget_live(world, "Accept");
    world.assembly.active_dialog = None;
}

#[when(
    regex = r#"^(?:the user )?accepts (?:the (?:in-place )?modification|Modify) and (?:opens Edit Joint on Limits|reopens the joint's Limits tab)$"#
)]
fn when_modify_accept_open_limits(world: &mut BddWorld) {
    click_widget_live(world, "Accept");
    world.assembly.active_dialog = None;
    open_edit_joint(world);
    click_widget_live(world, "Limits");
}

#[when("the user chooses the toolbar's cancel control")]
fn when_modify_cancel(world: &mut BddWorld) {
    click_widget_live(world, "Cancel");
    world.assembly.active_dialog = None;
}

#[when("the user cancels Modify and reopens the joint's Limits tab")]
fn when_modify_cancel_reopen_limits(world: &mut BddWorld) {
    click_widget_live(world, "Cancel");
    world.assembly.active_dialog = None;
    open_edit_joint(world);
    click_widget_live(world, "Limits");
}

#[when("the user chooses OK again and then chooses Cancel the operation in the warning")]
fn when_ok_again_then_cancel_conflict(world: &mut BddWorld) {
    click_widget_live(world, "OK");
    click_widget_live(world, "Cancel the operation");
    world.assembly.active_dialog = None;
}

#[when("the user chooses Cancel the operation and reopens the joint's Limits tab")]
fn when_cancel_conflict_reopen_limits(world: &mut BddWorld) {
    click_widget_live(world, "Cancel the operation");
    world.assembly.active_dialog = None;
    open_edit_joint(world);
    click_widget_live(world, "Limits");
}

#[when("the user chooses Undo this operation")]
fn when_conflict_undo_op(world: &mut BddWorld) {
    click_widget_live(world, "Undo this operation");
}

#[when("the user chooses Diagnose the relationship")]
fn when_conflict_diagnose(world: &mut BddWorld) {
    click_widget_live(world, "Diagnose the relationship");
    wait_for_widget(world, "Relationship Conflict Analysis");
    world.assembly.active_dialog = Some("Relationship Conflict Analysis".into());
}

#[when(
    "the user clears Suppress on the joint and chooses Diagnose the relationship in the solve conflict dialog"
)]
fn when_unsuppress_and_diagnose(world: &mut BddWorld) {
    super::right_click_latest_joint(world);
    click_widget_live(world, "Suppress");
    when_conflict_diagnose(world);
}

#[when("the user checks Display only conflicting relationships")]
fn when_diagnose_only_conflicting(world: &mut BddWorld) {
    click_widget_live(world, "Display only conflicting relationships");
}

#[when("the user cancels the analysis")]
fn when_diagnose_cancel(world: &mut BddWorld) {
    super::invalidate_a11y_cache();
    let diag = wait_for_widget(world, "Relationship Conflict Analysis");
    let nodes = world.query_widgets().expect("query widgets for Cancel");
    let inside_diag = diag.bounds.and_then(|[dx, dy, dw, dh]| {
        nodes.iter().find_map(|n| {
            if !n.name.eq_ignore_ascii_case("Cancel") {
                return None;
            }
            let [cx, cy] = n.center()?;
            let in_x = cx >= dx && cx <= dx.saturating_add(dw);
            let in_y = cy >= dy && cy <= dy.saturating_add(dh);
            (in_x && in_y).then_some([cx, cy])
        })
    });
    if let Some(pt) = inside_diag {
        world.click_at(pt).expect("click diagnose Cancel");
    } else {
        click_widget_live(world, "Cancel");
    }
    world.assembly.active_dialog = None;
}

#[when(
    regex = r#"^the user (?:selects Cylindrical|chooses Planar) and (?:picks|selects) (?:an origin on each occurrence|the grounded occurrence's top-face local \(0, 0, 8\) mm corner and the movable occurrence's (?:top|bottom)-face local \((?:40, 0, 8|0, 0, 0)\) mm corner)$"#
)]
fn when_select_conflict_joint_and_pick_both(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let kind = conflict_joint_kind(&step.value);
    let occs = crate::steps::assembly::helpers::list_occurrences(world);
    let p2 = format!("YZ Plane ({})", occs[1].name);
    let p1 = format!("YZ Plane ({})", occs[0].name);
    if world.find_widget(&p2).is_err() {
        super::expand_assembly_browser(world);
    }
    super::collapse_assembly_origin(world);
    super::steps_when::select_joint_type_gui(world, kind);
    click_widget_live(world, &p2);
    std::thread::sleep(std::time::Duration::from_millis(50));
    click_widget_live(world, &p1);
    accept_joint_confirmation_or_ok(world);
}

/// Maps the conflict step wording to the joint type it selects.
fn conflict_joint_kind(step_text: &str) -> &'static str {
    if step_text.contains("Cylindrical") {
        "Cylindrical"
    } else {
        "Planar"
    }
}

/// Waits up to 800 ms for either the conflict confirmation (answered Yes) or an enabled OK.
fn accept_joint_confirmation_or_ok(world: &mut BddWorld) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(800);
    while std::time::Instant::now() < deadline {
        if world.find_widget("Joint Confirmation").is_ok() {
            click_widget_live(world, "Yes");
            return;
        }
        if world.find_widget("OK").is_ok_and(|n| n.enabled) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

#[when(regex = r#"^the user (?:undoes the edit|invokes Undo)$"#)]
fn when_undo_joint(world: &mut BddWorld) {
    click_widget_live(world, "Undo");
    world.assembly.active_dialog = None;
}
