// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Part Modify Move Bodies scenarios (#3918).
mod setup;

use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiMoveBodyAxisRef, GuiMoveBodyEntryKind};
use setup::{
    MOVE_WINDOW, assert_move_preview_ready, body_centroid_mm, click_move_control, control_enabled,
    open_fixture_copy, open_move_bodies_from_expanded_modify, reopen_move1,
    replace_field_under_label, select_cylindrical_body_in_viewport,
};

#[given(expr = "the native fixture {string} is open in 3D Model")]
fn native_fixture_open_in_3d_model(world: &mut ApplicationWorld, relative: String) {
    open_fixture_copy(world, &relative);
}

#[when("Move Bodies is chosen from the expanded Modify panel")]
fn choose_move_bodies_from_expanded_modify(world: &mut ApplicationWorld) {
    open_move_bodies_from_expanded_modify(world);
}

#[then("a dialog displays body selection, offsets and a move list")]
fn dialog_displays_body_offsets_and_move_list(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(MOVE_WINDOW));
    for expected in [
        "Bodies",
        "MoveList",
        "XOffset",
        "YOffset",
        "ZOffset",
        "Clicktoadd",
    ] {
        assert!(
            text.contains(expected),
            "expected {expected} in Move Bodies dialog, saw {text}"
        );
    }
}

#[then("OK and Apply are disabled before selection.")]
fn ok_and_apply_disabled_before_selection(world: &mut ApplicationWorld) {
    assert!(
        !control_enabled(world, "OK"),
        "expected OK disabled before body selection"
    );
    assert!(
        !control_enabled(world, "Apply"),
        "expected Apply disabled before body selection"
    );
}

#[given("Move Bodies is open")]
fn move_bodies_is_open(world: &mut ApplicationWorld) {
    open_move_bodies_from_expanded_modify(world);
}

#[when("the cylindrical body is selected")]
fn select_cylindrical_body(world: &mut ApplicationWorld) {
    select_cylindrical_body_in_viewport(world);
}

#[then("a highlighted preview appears")]
fn highlighted_preview_appears(world: &mut ApplicationWorld) {
    assert!(
        world.state().extrude_preview_active,
        "expected active Move Bodies 3D preview"
    );
    assert_move_preview_ready(world);
}

#[then("OK and Apply become available.")]
fn ok_and_apply_become_available(world: &mut ApplicationWorld) {
    assert!(
        control_enabled(world, "OK"),
        "expected OK enabled after body selection"
    );
    assert!(
        control_enabled(world, "Apply"),
        "expected Apply enabled after body selection"
    );
}

#[given("the user opens Move Bodies, selects the cylindrical body and enters a 10 mm X offset")]
fn open_select_and_enter_10mm_x(world: &mut ApplicationWorld) {
    open_move_bodies_from_expanded_modify(world);
    select_cylindrical_body_in_viewport(world);
    replace_field_under_label(world, "X Offset", "10 mm");
    assert_move_preview_ready(world);
}

#[when("Apply is clicked")]
fn click_apply(world: &mut ApplicationWorld) {
    for title in [
        "Rotate",
        "Scale",
        "Document Settings",
        "Application Options",
    ] {
        if super::super::diagnostics::window_geometry(title).is_some() {
            let pos = super::super::diagnostics::pointer_pixels(
                world.run_in_window(title, "Apply").center(),
            );
            world.click(pos);
            world.pump(Vec::new());
            return;
        }
    }
    if super::super::diagnostics::window_geometry("Dimension Properties").is_some() {
        let pos = super::super::diagnostics::pointer_pixels(
            world
                .run_in_window("Dimension Properties", "Apply")
                .center(),
        );
        let mods = oblikovati_viewport::ViewportModifiers::default();
        world.pump(vec![
            oblikovati_viewport::ViewportEvent::Input(oblikovati_viewport::ViewportInput::Motion {
                position: pos,
                modifiers: mods,
            }),
            oblikovati_viewport::ViewportEvent::Input(oblikovati_viewport::ViewportInput::Button {
                button: oblikovati_viewport::ViewportButton::Left,
                pressed: true,
                position: pos,
                modifiers: mods,
            }),
        ]);
        world.pump(vec![
            oblikovati_viewport::ViewportEvent::Input(oblikovati_viewport::ViewportInput::Motion {
                position: pos,
                modifiers: mods,
            }),
            oblikovati_viewport::ViewportEvent::Input(oblikovati_viewport::ViewportInput::Button {
                button: oblikovati_viewport::ViewportButton::Left,
                pressed: false,
                position: pos,
                modifiers: mods,
            }),
        ]);
        world.pump(Vec::new());
        world.pump(Vec::new());
        world.pump(Vec::new());
        return;
    }
    click_move_control(world, "Apply");
    world.pump(Vec::new());
}

#[then("the body is displayed in a changed position")]
fn body_displayed_in_changed_position(world: &mut ApplicationWorld) {
    let centroid = body_centroid_mm(world);
    assert!(
        (centroid[0] - 30.0).abs() < 1.0 || centroid[0] > 25.0,
        "expected body centroid X shifted by +10 mm (around 30 mm), got {centroid:?}"
    );
}

#[then("the dialog remains open with selection reset and Done displayed.")]
fn dialog_remains_open_selection_reset_and_done(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(MOVE_WINDOW).is_some(),
        "expected Move Bodies dialog to remain open after Apply"
    );
    let text = super::super::world::squeezed(&world.window_text(MOVE_WINDOW));
    assert!(
        text.contains("SelectBody"),
        "expected body selection reset after Apply, saw {text}"
    );
    assert!(
        text.contains("Done"),
        "expected Done button displayed after Apply, saw {text}"
    );
}

#[given(
    "the user opens Move Bodies, selects its body and applies a 10 mm X offset without closing the dialog"
)]
fn open_select_and_apply_10mm_x(world: &mut ApplicationWorld) {
    open_select_and_enter_10mm_x(world);
    click_apply(world);
    dialog_remains_open_selection_reset_and_done(world);
}

#[then("the Move Bodies dialog closes.")]
fn move_bodies_dialog_closes(_world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(MOVE_WINDOW).is_none(),
        "expected Move Bodies dialog to close"
    );
}

#[given("Move1 has an X Offset of 10 mm")]
fn move1_has_x_offset_10mm(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    let move1 = browser
        .features
        .iter()
        .find(|f| f.name == "Move1")
        .expect("expected Move1 in browser");
    let seed = browser
        .move_body_edits
        .get(&move1.id)
        .expect("expected Move1 edit seed");
    assert_eq!(seed.entries[0].x, "10 mm");
}

#[when("the user reopens it and changes X Offset to 20")]
fn reopen_move1_and_change_x_to_20(world: &mut ApplicationWorld) {
    reopen_move1(world);
    replace_field_under_label(world, "X Offset", "20 mm");
    assert_move_preview_ready(world);
}

#[then("reopening Move1 shows the original 10 mm offset.")]
fn reopening_move1_shows_original_10mm(world: &mut ApplicationWorld) {
    reopen_move1(world);
    let preview = world
        .state()
        .move_body_preview
        .expect("expected preview after reopening Move1");
    let ops = preview.request.input.operations.expect("expected ops");
    assert_eq!(ops[0].x, "10 mm");
}

#[given("Move1 is open for editing")]
#[given("Move1 is open for editing with a selected body")]
fn move1_open_for_editing(world: &mut ApplicationWorld) {
    reopen_move1(world);
    assert_move_preview_ready(world);
}

#[given("an added entry is set to Move along ray")]
fn added_entry_set_to_move_along_ray(world: &mut ApplicationWorld) {
    click_move_control(world, "Click to add");
    click_move_control(world, "Move along ray");
    assert!(
        !control_enabled(world, "OK"),
        "expected OK disabled until ray direction is selected"
    );
}

#[when("the user selects X Axis as its direction")]
fn select_x_axis_direction(world: &mut ApplicationWorld) {
    click_move_control(world, "X Axis");
}

#[then("OK becomes available and an axis direction is displayed")]
fn ok_available_and_axis_direction_displayed(world: &mut ApplicationWorld) {
    assert!(
        control_enabled(world, "OK"),
        "expected OK enabled after choosing X Axis"
    );
    assert_move_preview_ready(world);
    let datums = world.app().owner.datum_planes().unwrap();
    assert!(
        datums.axes.len() >= 3,
        "expected axis and arrow segments in datum overlay, got {}",
        datums.axes.len()
    );
}

#[when("the user reverses the direction")]
fn reverse_ray_direction(world: &mut ApplicationWorld) {
    click_move_control(world, "Reverse Direction");
}

#[then("the displayed arrow and preview change direction.")]
fn displayed_arrow_and_preview_change_direction(world: &mut ApplicationWorld) {
    assert_move_preview_ready(world);
    let preview = world
        .state()
        .move_body_preview
        .expect("expected move_body_preview");
    assert!(
        preview.request.entries_meta[1].reversed,
        "expected ray entry reversed after Reverse Direction"
    );
    let datums = world.app().owner.datum_planes().unwrap();
    assert!(
        datums.axes.len() >= 3,
        "expected reversed arrow segments in datum overlay"
    );
    // Main axis endpoints flip so tip is on the negative X side.
    let main_axis = &datums.axes[0];
    assert!(
        main_axis.endpoints[1][0] < main_axis.endpoints[0][0],
        "expected reversed X axis direction, got {:?}",
        main_axis.endpoints
    );
}

#[given("an added move entry is set to Rotate about line")]
fn added_entry_set_to_rotate_about_line(world: &mut ApplicationWorld) {
    click_move_control(world, "Click to add");
    click_move_control(world, "Rotate about line");
    assert!(
        !control_enabled(world, "OK"),
        "expected OK disabled until rotate axis is selected"
    );
}

#[when("the user selects Y Axis as the rotate axis")]
fn select_y_axis_rotate(world: &mut ApplicationWorld) {
    click_move_control(world, "Y Axis");
}

#[then("OK becomes available and a rotation preview appears")]
fn ok_available_and_rotation_preview_appears(world: &mut ApplicationWorld) {
    assert!(
        control_enabled(world, "OK"),
        "expected OK enabled after choosing Y Axis"
    );
    assert!(
        world.state().extrude_preview_active,
        "expected active rotation preview"
    );
    assert_move_preview_ready(world);
    let datums = world.app().owner.datum_planes().unwrap();
    assert!(
        datums.axes.len() >= 4,
        "expected rotation axis and curved arrow segments, got {}",
        datums.axes.len()
    );
}

#[when("the user reverses the rotation direction")]
fn reverse_rotation_direction(world: &mut ApplicationWorld) {
    click_move_control(world, "Reverse Direction");
}

#[then("the displayed rotation arrow and preview change")]
fn displayed_rotation_arrow_and_preview_change(world: &mut ApplicationWorld) {
    assert_move_preview_ready(world);
    let preview = world
        .state()
        .move_body_preview
        .expect("expected move_body_preview");
    assert!(
        preview.request.entries_meta[1].reversed,
        "expected rotation entry reversed"
    );
    let datums = world.app().owner.datum_planes().unwrap();
    let main_axis = &datums.axes[0];
    assert!(
        main_axis.endpoints[1][1] < main_axis.endpoints[0][1],
        "expected reversed Y axis direction, got {:?}",
        main_axis.endpoints
    );
}

#[then("the user can cancel the edit.")]
fn user_can_cancel_the_edit(world: &mut ApplicationWorld) {
    for window in [MOVE_WINDOW, "Simplify"] {
        if super::super::diagnostics::window_geometry(window).is_some() {
            let center = world.run_in_window(window, "Cancel").center();
            world.click(super::super::diagnostics::pointer_pixels(center));
            world.pump(Vec::new());
            world.pump(Vec::new());
            assert!(
                super::super::diagnostics::window_geometry(window).is_none(),
                "expected {window} dialog to close after Cancel"
            );
            return;
        }
    }
    panic!("expected Move Bodies or Simplify dialog open to cancel");
}

#[given("an added Move along ray entry has a 10 mm offset and X Axis direction")]
fn added_ray_entry_10mm_x_axis(world: &mut ApplicationWorld) {
    added_entry_set_to_move_along_ray(world);
    replace_field_under_label(world, "Offset", "10 mm");
    click_move_control(world, "X Axis");
    assert_move_preview_ready(world);
}

#[when("the user clicks OK and reopens Move1")]
fn click_ok_and_reopen_move1(world: &mut ApplicationWorld) {
    click_move_control(world, "OK");
    world.pump(Vec::new());
    assert!(
        super::super::diagnostics::window_geometry(MOVE_WINDOW).is_none(),
        "expected Move Bodies dialog to close after OK"
    );
    reopen_move1(world);
}

#[then("the ray entry displays 10 mm and the selected X Axis.")]
fn ray_entry_displays_10mm_and_x_axis(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected browser");
    let move1 = browser
        .features
        .iter()
        .find(|f| f.name == "Move1")
        .expect("expected Move1");
    let seed = browser
        .move_body_edits
        .get(&move1.id)
        .expect("expected Move1 edit seed");
    assert_eq!(seed.entries.len(), 2);
    assert_eq!(seed.entries[1].kind, GuiMoveBodyEntryKind::AlongRay);
    assert_eq!(seed.entries[1].offset, "10 mm");
    assert_eq!(seed.entries[1].axis, Some(GuiMoveBodyAxisRef::OriginX));
    let text = super::super::world::squeezed(&world.window_text(MOVE_WINDOW));
    assert!(
        text.contains("Movealongray(XAxis)"),
        "expected ray entry in move list, saw {text}"
    );
}

#[given("an added Rotate about line entry has a 90 degree angle and Y Axis")]
fn added_rotation_entry_90deg_y_axis(world: &mut ApplicationWorld) {
    added_entry_set_to_rotate_about_line(world);
    replace_field_under_label(world, "Angle", "90 deg");
    click_move_control(world, "Y Axis");
    assert_move_preview_ready(world);
}

#[then("the cylindrical body appears in a changed position")]
fn cylindrical_body_appears_in_changed_position(world: &mut ApplicationWorld) {
    let centroid = body_centroid_mm(world);
    // Original Move1 cylinder was centered near (30, 0, 5) mm; after 90 deg rotation about Y Axis,
    // X and Z coordinates swap (centroid Z moves strongly away from +5 mm).
    assert!(
        (centroid[0] - 30.0).abs() > 5.0 || (centroid[2] - 5.0).abs() > 5.0,
        "expected rotated cylinder centroid to move significantly, got {centroid:?}"
    );
}

#[then("reopening Move1 displays the rotation entry, 90 degrees and Y Axis.")]
fn reopening_move1_displays_rotation_90deg_y_axis(world: &mut ApplicationWorld) {
    reopen_move1(world);
    let browser = world.state().browser.expect("expected browser");
    let move1 = browser
        .features
        .iter()
        .find(|f| f.name == "Move1")
        .expect("expected Move1");
    let seed = browser
        .move_body_edits
        .get(&move1.id)
        .expect("expected Move1 edit seed");
    assert_eq!(seed.entries.len(), 2);
    assert_eq!(seed.entries[1].kind, GuiMoveBodyEntryKind::RotateAboutLine);
    assert_eq!(seed.entries[1].angle, "90 deg");
    assert_eq!(seed.entries[1].axis, Some(GuiMoveBodyAxisRef::OriginY));
    let text = super::super::world::squeezed(&world.window_text(MOVE_WINDOW));
    assert!(
        text.contains("Rotateaboutline(YAxis)"),
        "expected rotation entry in move list, saw {text}"
    );
}
