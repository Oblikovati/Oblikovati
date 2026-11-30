// SPDX-License-Identifier: GPL-2.0-only
//! Line-fixture scenarios for `features/sketch/dimension-driven/scenario.feature` (01, 04, 12, 13, 14).
use super::super::super::{ApplicationWorld, diagnostics};
use super::fixture::{
    annotation_by_name_pixel, exit_to_ready, expect_line_unchanged, hover, left_click,
    line_endpoints, line_pick_pixel, line_place_pixel, press_shift_f10, right_click, with_state,
};
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

fn select_line_and_choose_aligned(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let pick = line_pick_pixel(world);
    left_click(world, pick);
    world.pump(Vec::new());
    let preview = line_place_pixel(world, [-0.9, 0.9]);
    hover(world, preview);
    world.pump(Vec::new());
    right_click(world, preview);
    world.pump(Vec::new());
    let aligned = diagnostics::pointer_pixels(world.run("Aligned").center());
    left_click(world, aligned);
    world.pump(Vec::new());
}

fn convert_line_8_to_driven(world: &mut ApplicationWorld) {
    with_state(|s| s.recorded_line = Some(line_endpoints(world)));
    let pos = annotation_by_name_pixel(world, "d0");
    right_click(world, pos);
    world.pump(Vec::new());
    let item = diagnostics::pointer_pixels(world.run("Driven Dimension").center());
    left_click(world, item);
    world.pump(Vec::new());
    world.expect_annotation("(8)");
}

#[given("the line has driving component dimensions 20 and 50")]
fn line_has_20_and_50(world: &mut ApplicationWorld) {
    world.expect_annotation("20");
    world.expect_annotation("50");
}

#[when("the user start General Dimension, select its curve and explicitly choose Aligned")]
fn start_general_dimension_and_aligned(world: &mut ApplicationWorld) {
    select_line_and_choose_aligned(world);
}

#[when("place the length annotation")]
fn place_length_annotation(world: &mut ApplicationWorld) {
    let place = line_place_pixel(world, [1.8, 0.0]);
    hover(world, place);
    world.pump(Vec::new());
    left_click(world, place);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("Create Linear Dimension warns that adding this dimension will over-constrain the sketch")]
fn over_constrain_warning_shown(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry("Create Linear Dimension").is_some(),
        "expected Create Linear Dimension modal, draft={:?}",
        world.state().dimension_draft
    );
    let text: String = world
        .window_text("Create Linear Dimension")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    assert!(
        text.contains("over-constrainthesketch"),
        "expected over-constrain warning, got {text:?}"
    );
}

#[then("the dialog offers Cancel and Accept to create a Driven Dimension")]
fn dialog_offers_cancel_and_accept(world: &mut ApplicationWorld) {
    let text: String = world
        .window_text("Create Linear Dimension")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    assert!(text.contains("Cancel"), "expected Cancel in {text:?}");
    assert!(text.contains("Accept"), "expected Accept in {text:?}");
    assert!(
        text.contains("DrivenDimension"),
        "expected Driven Dimension in {text:?}"
    );
}

#[when("the user click Accept")]
fn click_accept(world: &mut ApplicationWorld) {
    let button = diagnostics::pointer_pixels(
        world
            .run_in_window("Create Linear Dimension", "Accept")
            .center(),
    );
    left_click(world, button);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the annotation displays (53.852) while 20 and 50 remain visible")]
fn displays_53_852_with_20_and_50(world: &mut ApplicationWorld) {
    world.expect_annotation("(53.852)");
    world.expect_annotation("20");
    world.expect_annotation("50");
}

#[given("the user converts the driving 8 mm aligned annotation to driven in this session")]
fn setup_convert_8_to_driven(world: &mut ApplicationWorld) {
    world.expect_annotation("8");
    convert_line_8_to_driven(world);
}

#[when("the user undo its conversion")]
fn undo_conversion(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
}

#[then("its parentheses disappear")]
fn parentheses_disappear(world: &mut ApplicationWorld) {
    world.expect_annotation("8");
    world.expect_no_annotation("(8)");
}

#[when("the user redo its conversion")]
fn redo_conversion(world: &mut ApplicationWorld) {
    world.redo();
    world.pump(Vec::new());
}

#[then("(8) returns without visible line movement")]
fn driven_8_returns_without_movement(world: &mut ApplicationWorld) {
    world.expect_annotation("(8)");
    expect_line_unchanged(world);
}

#[given(
    "the user creates the redundant aligned dimension by accepting the driven option and exits General Dimension in this session"
)]
fn setup_create_redundant_driven(world: &mut ApplicationWorld) {
    select_line_and_choose_aligned(world);
    place_length_annotation(world);
    over_constrain_warning_shown(world);
    click_accept(world);
    exit_to_ready(world);
    displays_53_852_with_20_and_50(world);
}

#[then("the new annotation disappears while the line and component dimensions 20 and 50 remain")]
fn redundant_disappears_on_undo(world: &mut ApplicationWorld) {
    world.expect_no_annotation("(53.852)");
    world.expect_annotation("20");
    world.expect_annotation("50");
    assert_eq!(world.edited_geometry().lines().len(), 1);
}

#[then("the (53.852) annotation returns")]
fn driven_53_852_returns(world: &mut ApplicationWorld) {
    world.expect_annotation("(53.852)");
}

#[given("the sloping line already has a driving aligned annotation of 8 mm")]
#[given("the sloping line retains its driving aligned annotation of 8 mm")]
fn sloping_line_has_8(world: &mut ApplicationWorld) {
    with_state(|s| s.recorded_line = Some(line_endpoints(world)));
    world.expect_annotation("8");
}

#[when("General Dimension places another dimension without explicitly choosing Aligned")]
fn place_horizontal_without_aligned(world: &mut ApplicationWorld) {
    world.key(ViewportPhysicalKey::D, false);
    world.pump(Vec::new());
    let pick = line_pick_pixel(world);
    left_click(world, pick);
    world.pump(Vec::new());
    let place = line_place_pixel(world, [0.0, -0.55]);
    hover(world, place);
    world.pump(Vec::new());
    left_click(world, place);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the editor opens for a horizontal dimension at 6.5750132 mm")]
fn editor_opens_for_horizontal_component(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry("Edit Dimension").is_some(),
        "expected Edit Dimension window to open for horizontal component"
    );
    let text = world.window_text("Edit Dimension");
    assert!(
        text.contains("6.575"),
        "expected horizontal dimension near 6.575 mm in Edit Dimension, got {text:?}"
    );
}

#[when("Escape closes the editor and a second Escape exits General Dimension")]
fn double_escape_from_editor(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    world.escape();
    world.pump(Vec::new());
    world.expect_ready();
}

#[then("the new annotation remains visible")]
fn new_horizontal_remains(world: &mut ApplicationWorld) {
    world.expect_annotation("6.575");
}

#[when("Undo is pressed")]
fn press_undo_button(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
}

#[then("the new annotation disappears")]
fn new_horizontal_disappears(world: &mut ApplicationWorld) {
    world.expect_no_annotation("6.575");
    world.expect_annotation("8");
}

#[when(
    "General Dimension selects the same line, explicitly chooses Aligned and places another dimension"
)]
fn place_duplicate_aligned(world: &mut ApplicationWorld) {
    select_line_and_choose_aligned(world);
    let place = line_place_pixel(world, [-0.4, 0.8]);
    left_click(world, place);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("Create Linear Dimension reports Sketch dimension already exists and offers Cancel")]
fn duplicate_aligned_warning(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry("Create Linear Dimension").is_some(),
        "expected Create Linear Dimension duplicate modal"
    );
    let text: String = world
        .window_text("Create Linear Dimension")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    assert!(
        text.contains("Sketchdimensionalreadyexists") && text.contains("Cancel"),
        "expected duplicate warning with Cancel, got {text:?}"
    );
}

#[when("Cancel is clicked and Escape is pressed twice")]
fn cancel_duplicate_and_double_escape(world: &mut ApplicationWorld) {
    let cancel = diagnostics::pointer_pixels(
        world
            .run_in_window("Create Linear Dimension", "Cancel")
            .center(),
    );
    left_click(world, cancel);
    world.pump(Vec::new());
    world.escape();
    world.pump(Vec::new());
    world.escape();
    world.pump(Vec::new());
}

#[when("Shift+F10 opens selection priority choices")]
fn open_selection_priority_choices(world: &mut ApplicationWorld) {
    press_shift_f10(world);
    world.expect_text("Annotation Priority");
}

#[when("Annotation Priority is selected")]
fn select_annotation_priority(world: &mut ApplicationWorld) {
    let item = diagnostics::pointer_pixels(world.run("Annotation Priority").center());
    left_click(world, item);
    world.pump(Vec::new());
    assert_eq!(
        world.state().sketch_selection_priority,
        oblikovati_gui::GuiSketchSelectionPriority::Annotation
    );
}

#[when("the annotation is selected and its right-click marking menu is opened")]
fn select_annotation_and_open_menu(world: &mut ApplicationWorld) {
    let pos = annotation_by_name_pixel(world, "d0");
    left_click(world, pos);
    world.pump(Vec::new());
    right_click(world, pos);
    world.pump(Vec::new());
}

#[then("Driven Dimension is offered")]
fn driven_dimension_is_offered(world: &mut ApplicationWorld) {
    world.expect_text("Driven Dimension");
}

#[when("Driven Dimension is chosen")]
fn choose_driven_dimension(world: &mut ApplicationWorld) {
    let item = diagnostics::pointer_pixels(world.run("Driven Dimension").center());
    left_click(world, item);
    world.pump(Vec::new());
}

#[then("the annotation changes from 8 to (8) without visible line movement")]
fn annotation_changes_to_driven_8(world: &mut ApplicationWorld) {
    world.expect_annotation("(8)");
    world.expect_no_annotation("8");
    expect_line_unchanged(world);
}
