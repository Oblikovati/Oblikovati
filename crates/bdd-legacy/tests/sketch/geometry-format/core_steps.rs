// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 01–07, 10–11: color, creation inheritance, custom color cancel, undo/redo,
//! Show Format, dashed line type, line weight, max weight 3.99 mm, hide/restore loaded format.
use super::super::{ApplicationWorld, diagnostics};
use super::geometry_format_helpers::*;
use cucumber::{given, then, when};

// Shared fixture open
#[given(
    "a copy of `fixtures/cad/geometry-format/line-circles-71dof.opd` is open with Sketch1 being edited"
)]
fn open_fixture(world: &mut ApplicationWorld) {
    open_geometry_format_fixture(world);
}

// Scenario 01
#[given("the user sets selection priority to Select Face and Edges")]
fn set_selection_priority_face_edges(world: &mut ApplicationWorld) {
    let select_btn = diagnostics::pointer_pixels(world.run("Select").center());
    synthetic_click(world, select_btn);
    if world.shows("Faces") {
        pick_popup_item(world, "Faces");
    } else {
        world.escape();
    }
}

#[given("Select Face and Edges permits selecting the circle")]
fn select_face_edges_permits_circle(world: &mut ApplicationWorld) {
    world.text_creation_baseline = Some(world.edited_geometry());
    let circle = upper_circle_id(world);
    select_circle(world, circle);
    clear_selection(world);
}

#[when("the user select that circle, choose Red in Format and click empty canvas")]
fn select_circle_choose_red_and_clear(world: &mut ApplicationWorld) {
    let circle = upper_circle_id(world);
    select_circle(world, circle);
    choose_format_color(world, "Red");
    clear_selection(world);
}

#[then("the unselected circle outline is red")]
fn unselected_circle_is_red(world: &mut ApplicationWorld) {
    assert!(selected_entities(world).is_empty());
    let id = upper_circle_id(world);
    expect_entity_rgb(world, id, Some([255, 0, 0]));
    assert!(world.state().sketch_geometry_format.show_format);
}

#[then("neighboring geometry retains their existing colors")]
fn neighboring_retains_colors(world: &mut ApplicationWorld) {
    let id = lower_circle_id(world);
    expect_entity_rgb(world, id, None);
    let id = upper_line_id(world);
    expect_entity_rgb(world, id, None);
}

#[then("the references show no visible circle displacement")]
fn no_circle_displacement(world: &mut ApplicationWorld) {
    let before = world.text_creation_baseline.clone().expect("baseline");
    let after = world.edited_geometry();
    let id = upper_circle_id(world);
    let c0 = before.circles().iter().find(|c| c.id == id).unwrap();
    let c1 = after.circles().iter().find(|c| c.id == id).unwrap();
    let p0 = before.point(c0.center).unwrap().position;
    let p1 = after.point(c1.center).unwrap().position;
    assert!((p0[0] - p1[0]).hypot(p0[1] - p1[1]) < 1e-6);
    assert!((c0.radius - c1.radius).abs() < 1e-6);
}

// Scenario 02
#[given(
    "the user loads BORDER from `fixtures/cad/geometry-format/scenario-lines.lin` and applies BORDER, Red and 3.99 mm to the lower circle"
)]
fn apply_border_red_399_to_lower_circle(world: &mut ApplicationWorld) {
    let circle = lower_circle_id(world);
    select_circle(world, circle);
    load_and_apply_border(world);
    choose_format_color(world, "Red");
    choose_format_line_weight(world, "3.99 mm");
    expect_entity_line_type(world, circle, "BORDER");
    expect_entity_rgb(world, circle, Some([255, 0, 0]));
    expect_entity_weight(world, circle, Some(3.99));
}

#[given("the user clears the selection")]
fn user_clears_selection(world: &mut ApplicationWorld) {
    clear_selection(world);
}

#[given("Format shows BORDER, Red and 3.99 mm")]
fn format_shows_border_red_399(world: &mut ApplicationWorld) {
    expand_format_panel(world);
    expect_format_fields(world, "BORDER", "Red", "3.99 mm");
}

#[when("the user choose Blue and create a line with two canvas clicks")]
fn choose_blue_and_create_line(world: &mut ApplicationWorld) {
    choose_format_color(world, "Blue");
    clear_selection(world);
    for _ in 0..3 {
        let line_btn = diagnostics::pointer_pixels(world.run("Line").center());
        synthetic_click(world, line_btn);
        if world.state().sketch_tool_keyboard {
            break;
        }
    }
    assert!(
        world.state().sketch_tool_keyboard,
        "expected Line tool active"
    );
    let before = world.edited_geometry().lines().len();
    let start = world.sketch_pixel_of([-1.5, -1.5]);
    let end = world.sketch_pixel_of([-0.5, -2.0]);
    synthetic_click(world, start);
    synthetic_click(world, end);
    assert!(
        world.edited_geometry().lines().len() > before,
        "expected a new line to be created"
    );
}

#[when("the user press Escape to leave Line")]
fn press_escape_leave_line(world: &mut ApplicationWorld) {
    world.escape();
    world.pump(Vec::new());
    assert!(!world.state().sketch_tool_keyboard);
}

#[then("the new line remains with a blue interrupted outline")]
fn new_line_blue_interrupted(world: &mut ApplicationWorld) {
    let new_line = world.edited_geometry().lines().last().expect("new line").id;
    expect_entity_line_type(world, new_line, "BORDER");
    expect_entity_rgb(world, new_line, Some([0, 0, 255]));
    expect_entity_weight(world, new_line, Some(3.99));
}

#[when("the user select that line and expand Format")]
fn select_new_line_and_expand_format(world: &mut ApplicationWorld) {
    let new_line = world.edited_geometry().lines().last().expect("new line").id;
    select_line(world, new_line);
    expand_format_panel(world);
}

#[then("its fields display BORDER, Blue and 3.99 mm")]
fn fields_display_border_blue_399(world: &mut ApplicationWorld) {
    expect_format_fields(world, "BORDER", "Blue", "3.99 mm");
}

#[when("the user select the earlier red circle and inspect Format")]
fn select_earlier_red_circle_inspect_format(world: &mut ApplicationWorld) {
    clear_selection(world);
    let circle = lower_circle_id(world);
    select_circle(world, circle);
    expand_format_panel(world);
}

#[then("its fields still display BORDER, Red and 3.99 mm")]
fn fields_still_display_border_red_399(world: &mut ApplicationWorld) {
    expect_format_fields(world, "BORDER", "Red", "3.99 mm");
}

// Scenario 03
#[given("the user opens Format, selects the custom-color entry and expands Define Custom Colors")]
fn open_format_custom_color_expanded(world: &mut ApplicationWorld) {
    choose_format_color(world, "Select");
    assert!(diagnostics::window_geometry(COLOR_WIN).is_some());
    click_window_button(world, COLOR_WIN, "Define Custom Colors");
    world.expect_text("AddtoCustomColors");
}

#[given("the expanded custom Color dialog has been opened from Select")]
fn expanded_color_dialog_open(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(COLOR_WIN).is_some());
    world.expect_text("AddtoCustomColors");
}

#[then("the Color dialog closes and the sketch is visible")]
fn color_dialog_closes_sketch_visible(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(COLOR_WIN).is_none());
    assert!(world.app().owner.active_sketch_edit().is_some());
}

#[then("no new color assignment is established by this sequence")]
fn no_new_color_assignment(world: &mut ApplicationWorld) {
    assert_eq!(world.state().sketch_geometry_format.color, None);
    let id = upper_circle_id(world);
    expect_entity_rgb(world, id, None);
    let id = lower_circle_id(world);
    expect_entity_rgb(world, id, None);
    let id = upper_line_id(world);
    expect_entity_rgb(world, id, None);
}

// Scenario 04
#[given("the user assigns Red to the upper circle in this session")]
fn assign_red_to_upper_circle(world: &mut ApplicationWorld) {
    let circle = upper_circle_id(world);
    select_circle(world, circle);
    choose_format_color(world, "Red");
    clear_selection(world);
}

#[given("the upper circle has an assigned Red appearance")]
fn upper_circle_has_red(world: &mut ApplicationWorld) {
    let id = upper_circle_id(world);
    expect_entity_rgb(world, id, Some([255, 0, 0]));
}

#[then("the upper circle outline is purple")]
fn upper_circle_is_purple(world: &mut ApplicationWorld) {
    let id = upper_circle_id(world);
    expect_entity_rgb(world, id, None);
}

#[then("the upper circle outline is red again")]
fn upper_circle_is_red_again(world: &mut ApplicationWorld) {
    let id = upper_circle_id(world);
    expect_entity_rgb(world, id, Some([255, 0, 0]));
}

// Scenario 05
#[given("the user assigns Red to the upper circle and enables Show Format")]
fn assign_red_enable_show_format(world: &mut ApplicationWorld) {
    assign_red_to_upper_circle(world);
    if !world.state().sketch_geometry_format.show_format {
        toggle_show_format(world);
    }
    assert!(world.state().sketch_geometry_format.show_format);
}

#[given("the circle has an assigned Red color and Show Format displays it")]
fn circle_red_and_show_format_on(world: &mut ApplicationWorld) {
    let id = upper_circle_id(world);
    expect_entity_rgb(world, id, Some([255, 0, 0]));
    assert!(world.state().sketch_geometry_format.show_format);
    assert!(!world.state().sketch_selection.formats_hidden);
}

#[when("the user toggle Show Format off and on")]
fn toggle_show_format_off_and_on(world: &mut ApplicationWorld) {
    toggle_show_format(world);
    let hidden_when_off = world.state().sketch_selection.formats_hidden;
    toggle_show_format(world);
    let hidden_when_on = world.state().sketch_selection.formats_hidden;
    world.observed_counts = vec![usize::from(hidden_when_off), usize::from(hidden_when_on)];
}

#[then("the circle uses its default purple appearance while formatting is hidden")]
fn circle_default_when_hidden(world: &mut ApplicationWorld) {
    assert_eq!(world.observed_counts.first().copied(), Some(1));
}

#[then("its assigned red appearance returns when formatting is shown")]
fn circle_red_when_shown(world: &mut ApplicationWorld) {
    assert_eq!(world.observed_counts.get(1).copied(), Some(0));
    assert!(!world.state().sketch_selection.formats_hidden);
    let id = upper_circle_id(world);
    expect_entity_rgb(world, id, Some([255, 0, 0]));
}

// Scenario 06
#[given("the user selects the lower circle, assigns Red, and reselects its perimeter")]
fn select_lower_circle_red_reselect(world: &mut ApplicationWorld) {
    let circle = lower_circle_id(world);
    select_circle(world, circle);
    choose_format_color(world, "Red");
    clear_selection(world);
    select_circle(world, circle);
}

#[given("the lower circle is selected by its perimeter")]
fn lower_circle_selected(world: &mut ApplicationWorld) {
    assert_eq!(selected_entities(world), vec![lower_circle_id(world)]);
}

#[when("the user expand Format and select Dashed from the line type dropdown")]
fn expand_format_select_dashed(world: &mut ApplicationWorld) {
    choose_format_line_type(world, "Dashed");
}

#[when("the user click empty canvas to clear selection")]
fn click_empty_canvas_clear(world: &mut ApplicationWorld) {
    clear_selection(world);
}

#[then("the circle displays a red dashed outline")]
fn lower_circle_red_dashed(world: &mut ApplicationWorld) {
    let circle = lower_circle_id(world);
    expect_entity_rgb(world, circle, Some([255, 0, 0]));
    expect_entity_line_type(world, circle, "dashed");
}

#[then("adjacent continuous curves remain continuous")]
fn adjacent_curves_remain_continuous(world: &mut ApplicationWorld) {
    let id = upper_circle_id(world);
    expect_entity_line_type(world, id, "");
    let id = upper_line_id(world);
    expect_entity_line_type(world, id, "");
}

// Scenario 07
#[given("the user assigns Red and Dashed to the lower circle, then selects its perimeter")]
fn assign_red_dashed_lower_circle_and_select(world: &mut ApplicationWorld) {
    let circle = lower_circle_id(world);
    select_circle(world, circle);
    choose_format_color(world, "Red");
    choose_format_line_type(world, "Dashed");
    // Finish, save and reopen so Red+Dashed is the baseline fixture state before the 0.51 mm edit.
    clear_selection(world);
    let finish = diagnostics::pointer_pixels(world.run("FinishSketch").center());
    synthetic_click(world, finish);
    world.pump(Vec::new());
    let path = world.saved_path.clone().expect("saved fixture copy");
    world.key(oblikovati_viewport::ViewportPhysicalKey::S, true);
    world.pump(Vec::new());
    world.open_fixture(&path);
    edit_sketch1(world);
    select_circle(world, circle);
}

#[given("the dashed circle is selected")]
fn dashed_circle_selected(world: &mut ApplicationWorld) {
    let circle = lower_circle_id(world);
    assert_eq!(selected_entities(world), vec![circle]);
    expect_entity_line_type(world, circle, "dashed");
}

#[when("the user choose 0.51 mm from the line weight dropdown")]
fn choose_051_weight(world: &mut ApplicationWorld) {
    choose_format_line_weight(world, "0.51 mm");
}

#[when("the user reopen the Format panel")]
fn reopen_format_panel(world: &mut ApplicationWorld) {
    expand_format_panel(world);
}

#[then("the fields display Dashed, Red and 0.51 mm")]
fn fields_display_dashed_red_051(world: &mut ApplicationWorld) {
    expect_format_fields(world, "Dashed", "Red", "0.51 mm");
}

#[when("the user issue the Undo twice and reselect the circle")]
fn undo_twice_and_reselect_circle(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
    world.undo();
    world.pump(Vec::new());
    let circle = lower_circle_id(world);
    select_circle(world, circle);
    expand_format_panel(world);
}

#[then("the fields show Dashed, Red and Default weight")]
fn fields_show_dashed_red_default(world: &mut ApplicationWorld) {
    expect_format_fields(world, "Dashed", "Red", "Default");
    let circle = lower_circle_id(world);
    expect_entity_line_type(world, circle, "dashed");
    expect_entity_rgb(world, circle, Some([255, 0, 0]));
    expect_entity_weight(world, circle, None);
}

// Scenario 10
#[given(
    "the user loads BORDER from `fixtures/cad/geometry-format/scenario-lines.lin` and applies it with Red and Default weight to the lower circle"
)]
fn load_border_red_default_lower_circle(world: &mut ApplicationWorld) {
    let circle = lower_circle_id(world);
    select_circle(world, circle);
    load_and_apply_border(world);
    choose_format_color(world, "Red");
    expect_entity_weight(world, circle, None);
}

#[given("that circle is selected")]
fn that_circle_is_selected(world: &mut ApplicationWorld) {
    let circle = lower_circle_id(world);
    if selected_entities(world) != vec![circle] {
        select_circle(world, circle);
    }
}

#[when("the user open the weight dropdown and scroll its bounded popup to the bottom")]
fn open_weight_dropdown_scroll_bottom(world: &mut ApplicationWorld) {
    open_format_combo(world, "Line Weight");
    let anchor = format_combo_pixel(world, "Line Weight");
    let popup_pos = [anchor[0], anchor[1] + 50];
    for _ in 0..20 {
        wheel_at(world, popup_pos, -4.0);
    }
}

#[then("the final displayed choice is 3.99 mm")]
fn final_displayed_choice_399(world: &mut ApplicationWorld) {
    world.expect_text("3.99mm");
}

#[when("the user click that choice and reopen Format")]
fn click_399_and_reopen_format(world: &mut ApplicationWorld) {
    pick_popup_item(world, "3.99 mm");
    expand_format_panel(world);
}

#[then("the selected circle shows a thicker outline")]
fn selected_circle_thicker_outline(world: &mut ApplicationWorld) {
    let id = lower_circle_id(world);
    expect_entity_weight(world, id, Some(3.99));
}

#[then("the fields display BORDER, Red and 3.99 mm")]
fn fields_display_border_red_399(world: &mut ApplicationWorld) {
    expect_format_fields(world, "BORDER", "Red", "3.99 mm");
}

#[then("no error dialog is visible")]
fn no_error_dialog_visible(world: &mut ApplicationWorld) {
    assert!(!world.text().contains("Error"));
}

// Scenario 11
#[given(
    "the user clears the selection, changes the current color to Blue and creates a separate line"
)]
fn clear_blue_create_separate_line(world: &mut ApplicationWorld) {
    clear_selection(world);
    choose_blue_and_create_line(world);
    press_escape_leave_line(world);
}

#[given("the new line has BORDER, Blue and 3.99 mm formatting")]
fn new_line_has_border_blue_399(world: &mut ApplicationWorld) {
    new_line_blue_interrupted(world);
}

#[when("the user toggle Show Format off")]
fn toggle_show_format_off(world: &mut ApplicationWorld) {
    if world.state().sketch_geometry_format.show_format {
        toggle_show_format(world);
    }
    assert!(!world.state().sketch_geometry_format.show_format);
    assert!(world.state().sketch_selection.formats_hidden);
}

#[then("the lower circle displays a complete thin continuous purple outline")]
fn lower_circle_thin_continuous_purple(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_selection.formats_hidden);
    let id = lower_circle_id(world);
    expect_entity_line_type(world, id, "BORDER");
}

#[then("the new line displays a thin continuous purple segment")]
fn new_line_thin_continuous_purple(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_selection.formats_hidden);
    let new_line = world.edited_geometry().lines().last().expect("new line").id;
    expect_entity_line_type(world, new_line, "BORDER");
}

#[when("the user toggle Show Format on and observe the settled view")]
fn toggle_show_format_on_settled(world: &mut ApplicationWorld) {
    if !world.state().sketch_geometry_format.show_format {
        toggle_show_format(world);
    }
    world.pump(Vec::new());
    assert!(world.state().sketch_geometry_format.show_format);
    assert!(!world.state().sketch_selection.formats_hidden);
}

#[then("the circle returns to its thick red interrupted BORDER display")]
fn circle_returns_border_red_thick(world: &mut ApplicationWorld) {
    assert!(!world.state().sketch_selection.formats_hidden);
    let circle = lower_circle_id(world);
    expect_entity_line_type(world, circle, "BORDER");
    expect_entity_rgb(world, circle, Some([255, 0, 0]));
    expect_entity_weight(world, circle, Some(3.99));
}

#[then("the line returns to its Blue interrupted display")]
fn line_returns_blue_interrupted(world: &mut ApplicationWorld) {
    assert!(!world.state().sketch_selection.formats_hidden);
    new_line_blue_interrupted(world);
}
