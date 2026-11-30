// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for all 9 canonical Part Author iMate scenarios (#3918).
pub(in super::super) mod setup;

use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiIMateAssemblyType, GuiIMateCategory, GuiIMateSolution};
use setup::{
    IMATE_WINDOW, add_matching_name, assert_assembly_state, click_imate_ribbon,
    click_panel_control, click_visible_side_face, create_imate_on_side_face, expand_dialog,
    has_selected_entity, open_edit_imate1, open_matching_list, replace_input_below_label,
};

#[given("Create iMate is displayed")]
fn create_imate_is_displayed(world: &mut ApplicationWorld) {
    click_imate_ribbon(world);
    assert!(!has_selected_entity(world));
    assert!(!world.run_is_enabled("OK"));
    assert!(!world.run_is_enabled("Apply"));
}

#[when("the visible side face is selected")]
fn visible_side_face_is_selected(world: &mut ApplicationWorld) {
    click_visible_side_face(world);
}

#[then("OK and Apply become available")]
fn ok_and_apply_become_available(world: &mut ApplicationWorld) {
    assert!(world.run_is_enabled("OK"), "expected OK enabled");
    assert!(world.run_is_enabled("Apply"), "expected Apply enabled");
}

#[then("an iMates folder containing iMate:1 appears in the model browser.")]
fn imates_folder_contains_imate1(world: &mut ApplicationWorld) {
    let model = super::super::world::squeezed(&world.window_text("Model"));
    assert!(
        model.contains("iMates") && model.contains("iMate:1"),
        "expected iMates folder containing iMate:1, saw {model}"
    );
}

#[given("the user creates iMate:1 by selecting a planar side face in Create iMate and accepting")]
fn user_creates_imate1(world: &mut ApplicationWorld) {
    create_imate_on_side_face(world);
}

#[when("its edit dialog is opened and its offset is changed to 2 mm and accepted")]
fn edit_offset_to_2_mm_and_accept(world: &mut ApplicationWorld) {
    open_edit_imate1(world);
    replace_input_below_label(world, "Offset", "2 mm");
    click_panel_control(world, "OK");
    assert!(
        super::super::diagnostics::window_geometry(IMATE_WINDOW).is_none(),
        "expected Edit iMate to close after OK"
    );
}

#[then("reopening the edit dialog displays 2 mm.")]
fn reopening_displays_2_mm(world: &mut ApplicationWorld) {
    open_edit_imate1(world);
    let preview = world.state().imate_preview.expect("expected iMate preview");
    assert_eq!(preview.request.offset.trim(), "2 mm");
    let text = super::super::world::squeezed(&world.window_text(IMATE_WINDOW));
    assert!(
        text.contains("2mm"),
        "expected 2 mm displayed in Edit iMate, saw {text}"
    );
}

#[given("Create iMate is open with a planar side face selected")]
fn create_imate_open_with_side_face(world: &mut ApplicationWorld) {
    click_imate_ribbon(world);
    click_visible_side_face(world);
}

#[when("the dialog is expanded")]
fn dialog_is_expanded(world: &mut ApplicationWorld) {
    expand_dialog(world);
}

#[then("Name, Limits and Matching List controls are displayed")]
fn name_limits_matching_list_displayed(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(IMATE_WINDOW));
    assert!(
        text.contains("Name") && text.contains("Limits") && text.contains("MatchingList"),
        "expected Name, Limits, and Matching List controls, saw {text}"
    );
}

#[then("selecting Matching List displays an empty list with add and ordering controls.")]
fn matching_list_empty_with_controls(world: &mut ApplicationWorld) {
    open_matching_list(world);
    let text = super::super::world::squeezed(&world.window_text(IMATE_WINDOW));
    assert!(
        text.contains("(empty)")
            && text.contains("Add")
            && text.contains("MoveUp")
            && text.contains("MoveDown"),
        "expected empty matching list with add and ordering controls, saw {text}"
    );
}

#[given("Edit iMate is open")]
fn edit_imate_is_open(world: &mut ApplicationWorld) {
    open_edit_imate1(world);
}

#[when("Motion is selected")]
fn motion_is_selected(world: &mut ApplicationWorld) {
    click_panel_control(world, "Motion");
}

#[then("the dialog displays motion type icons, a Ratio field and Solution icons.")]
fn motion_controls_displayed(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(IMATE_WINDOW));
    assert!(
        text.contains("Rotation")
            && text.contains("Rotation-Translation")
            && text.contains("Ratio")
            && text.contains("Forward")
            && text.contains("Reverse"),
        "expected Motion type icons, Ratio field, and Solution icons, saw {text}"
    );
    let preview = world.state().imate_preview.expect("expected iMate preview");
    assert_eq!(preview.request.category, GuiIMateCategory::Motion);
}

#[given("the user edits iMate:1 to offset 2 mm, accepts and reopens it")]
fn edit_imate1_offset_2mm_accept_reopen(world: &mut ApplicationWorld) {
    open_edit_imate1(world);
    replace_input_below_label(world, "Offset", "2 mm");
    click_panel_control(world, "OK");
    open_edit_imate1(world);
}

#[when("Maximum and Minimum are checked")]
fn max_and_min_checked(world: &mut ApplicationWorld) {
    expand_dialog(world);
    click_panel_control(world, "Maximum");
    click_panel_control(world, "Minimum");
}

#[then("their fields become enabled and each displays 2.000 mm.")]
fn limit_fields_enabled_and_display_2_000_mm(world: &mut ApplicationWorld) {
    let preview = world.state().imate_preview.expect("expected iMate preview");
    assert!(preview.request.max_limit_enabled);
    assert!(preview.request.min_limit_enabled);
    assert_eq!(preview.request.max_limit, "2.000 mm");
    assert_eq!(preview.request.min_limit, "2.000 mm");
    let text = super::super::world::squeezed(&world.window_text(IMATE_WINDOW));
    assert!(
        text.matches("2.000mm").count() >= 2,
        "expected both limit fields displaying 2.000 mm, saw {text}"
    );
}

#[given("the user opens Edit iMate and its empty Matching List")]
fn open_edit_imate_and_empty_matching_list(world: &mut ApplicationWorld) {
    open_edit_imate1(world);
    open_matching_list(world);
    let text = super::super::world::squeezed(&world.window_text(IMATE_WINDOW));
    assert!(text.contains("(empty)"), "expected empty matching list");
}

#[when("the add button is clicked and CaptureMate is typed and committed")]
fn add_capture_mate(world: &mut ApplicationWorld) {
    add_matching_name(world, "CaptureMate");
}

#[then("CaptureMate appears in the list.")]
fn capture_mate_appears_in_list(world: &mut ApplicationWorld) {
    let preview = world.state().imate_preview.expect("expected iMate preview");
    assert_eq!(preview.request.matching_list, vec!["CaptureMate"]);
    let text = super::super::world::squeezed(&world.window_text(IMATE_WINDOW));
    assert!(
        text.contains("CaptureMate"),
        "expected CaptureMate in list, saw {text}"
    );
}

#[given("Edit iMate is open on Assembly")]
fn edit_imate_open_on_assembly(world: &mut ApplicationWorld) {
    open_edit_imate1(world);
    assert_assembly_state(
        world,
        GuiIMateCategory::Assembly,
        GuiIMateAssemblyType::Mate,
        GuiIMateSolution::Mate,
    );
}

#[when("the second type is selected")]
fn second_assembly_type_selected(world: &mut ApplicationWorld) {
    click_panel_control(world, "Angle");
}

#[then("an Angle field appears")]
fn angle_field_appears(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(IMATE_WINDOW));
    assert!(
        text.contains("Angle") && text.contains("DirectedAngle"),
        "expected Angle field and solution choices, saw {text}"
    );
    assert_assembly_state(
        world,
        GuiIMateCategory::Assembly,
        GuiIMateAssemblyType::Angle,
        GuiIMateSolution::DirectedAngle,
    );
}

#[when("the third or fourth type is selected")]
fn third_or_fourth_type_selected(world: &mut ApplicationWorld) {
    click_panel_control(world, "Tangent");
}

#[then("the Solution icons change and the dialog requests a selection.")]
fn solution_changes_and_requests_selection(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(IMATE_WINDOW));
    assert!(
        text.contains("Inside") && text.contains("Outside") && text.contains("SelectGeometry"),
        "expected Tangent Solution icons and selection request, saw {text}"
    );
    assert!(!has_selected_entity(world));
    assert!(!world.run_is_enabled("OK"));
}

#[given("iMate:1 is open for editing")]
fn imate1_open_for_editing(world: &mut ApplicationWorld) {
    open_edit_imate1(world);
}

#[when("CaptureMate is added to Matching List and Suppress is checked and accepted")]
fn add_capture_mate_suppress_and_accept(world: &mut ApplicationWorld) {
    add_matching_name(world, "CaptureMate");
    click_panel_control(world, "Suppress");
    click_panel_control(world, "OK");
}

#[then("iMate:1 is grayed in the browser")]
fn imate1_is_grayed_in_browser(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected model browser");
    let row = browser
        .features
        .iter()
        .find(|f| f.name == "iMate:1")
        .expect("expected iMate:1 in browser");
    assert!(row.suppressed, "expected iMate:1 suppressed in browser");
}

#[then("reopening shows Suppress checked and CaptureMate in the list")]
fn reopening_shows_suppress_and_capture_mate(world: &mut ApplicationWorld) {
    open_edit_imate1(world);
    open_matching_list(world);
    let preview = world.state().imate_preview.expect("expected iMate preview");
    assert!(preview.request.suppressed);
    assert_eq!(preview.request.matching_list, vec!["CaptureMate"]);
    let text = super::super::world::squeezed(&world.window_text(IMATE_WINDOW));
    assert!(text.contains("CaptureMate"));
}

#[when("Suppress is cleared and accepted")]
fn suppress_cleared_and_accepted(world: &mut ApplicationWorld) {
    click_panel_control(world, "Suppress");
    click_panel_control(world, "OK");
}

#[then("the browser entry returns to its normal appearance.")]
fn browser_entry_normal_appearance(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected model browser");
    let row = browser
        .features
        .iter()
        .find(|f| f.name == "iMate:1")
        .expect("expected iMate:1 in browser");
    assert!(!row.suppressed, "expected iMate:1 unsuppressed in browser");
}

#[given(
    "the user opens Edit iMate, enables limits, adds CaptureMate to Matching List and selects an alternate type"
)]
fn exploratory_edits_in_edit_imate(world: &mut ApplicationWorld) {
    open_edit_imate1(world);
    expand_dialog(world);
    click_panel_control(world, "Maximum");
    click_panel_control(world, "Minimum");
    add_matching_name(world, "CaptureMate");
    click_panel_control(world, "Angle");
}

#[when("Cancel is clicked and the iMate is reopened")]
fn cancel_clicked_and_reopened(world: &mut ApplicationWorld) {
    click_panel_control(world, "Cancel");
    assert!(
        super::super::diagnostics::window_geometry(IMATE_WINDOW).is_none(),
        "expected Edit iMate to close after Cancel"
    );
    open_edit_imate1(world);
}

#[then("the original type is selected, the limits are unchecked and the matching list is empty.")]
fn original_state_retained_after_cancel(world: &mut ApplicationWorld) {
    assert_assembly_state(
        world,
        GuiIMateCategory::Assembly,
        GuiIMateAssemblyType::Mate,
        GuiIMateSolution::Mate,
    );
    let preview = world.state().imate_preview.expect("expected iMate preview");
    assert!(!preview.request.max_limit_enabled);
    assert!(!preview.request.min_limit_enabled);
    assert!(preview.request.matching_list.is_empty());
}
