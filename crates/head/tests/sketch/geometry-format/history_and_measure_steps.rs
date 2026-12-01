// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 12–14, 19–21: controlled line-type/weight history, Measure length invariance,
//! property inspection without assignment, color/weight dropdown inventories.
use super::super::{ApplicationWorld, diagnostics};
use super::geometry_format_helpers::*;
use cucumber::{given, then, when};
use oblikovati_viewport::ViewportPhysicalKey;

// Scenario 12
#[given("the upper line has Default type, color and weight")]
fn upper_line_has_default(world: &mut ApplicationWorld) {
    let line = upper_line_id(world);
    expect_entity_line_type(world, line, "");
    expect_entity_rgb(world, line, None);
    expect_entity_weight(world, line, None);
}

#[when("the user assign Dashed and clear selection")]
fn assign_dashed_and_clear(world: &mut ApplicationWorld) {
    let line = upper_line_id(world);
    select_line(world, line);
    choose_format_line_type(world, "Dashed");
    clear_selection(world);
}

#[then("the upper line displays a dashed outline")]
fn upper_line_displays_dashed(world: &mut ApplicationWorld) {
    let id = upper_line_id(world);
    expect_entity_line_type(world, id, "dashed");
}

#[when("the user undo, reselect the line and inspect Format")]
fn undo_reselect_line_inspect_format(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
    let id = upper_line_id(world);
    select_line(world, id);
    expand_format_panel(world);
}

#[then("its line type is Default")]
fn line_type_is_default(world: &mut ApplicationWorld) {
    let id = upper_line_id(world);
    expect_entity_line_type(world, id, "");
    expect_format_fields(world, "Default", "Default", "Default");
}

#[when("the user redo, reselect and inspect Format")]
fn redo_reselect_line_inspect_format(world: &mut ApplicationWorld) {
    clear_selection(world);
    world.redo();
    world.pump(Vec::new());
    let id = upper_line_id(world);
    select_line(world, id);
    expand_format_panel(world);
}

#[then("its line type is Dashed with Default color and weight")]
fn line_type_is_dashed_default_color_weight(world: &mut ApplicationWorld) {
    let line = upper_line_id(world);
    expect_entity_line_type(world, line, "dashed");
    expect_entity_rgb(world, line, None);
    expect_entity_weight(world, line, None);
    expect_format_fields(world, "Dashed", "Default", "Default");
}

// Scenario 13
#[given(
    "the user selects the upper line, assigns Dashed and leaves its color and weight at Default"
)]
fn select_upper_line_assign_dashed_defaults(world: &mut ApplicationWorld) {
    let line = upper_line_id(world);
    select_line(world, line);
    choose_format_line_type(world, "Dashed");
    expect_entity_rgb(world, line, None);
    expect_entity_weight(world, line, None);
}

#[given("the selected upper line has Dashed type and Default weight")]
fn selected_upper_line_dashed_default(world: &mut ApplicationWorld) {
    let line = upper_line_id(world);
    if selected_entities(world) != vec![line] {
        select_line(world, line);
    }
    expect_entity_line_type(world, line, "dashed");
    expect_entity_weight(world, line, None);
}

#[when("the user assign 0.61 mm and inspect Format")]
fn assign_061_inspect_format(world: &mut ApplicationWorld) {
    choose_format_line_weight(world, "0.61 mm");
    expand_format_panel(world);
}

#[then("the weight field displays 0.61 mm")]
fn weight_field_displays_061(world: &mut ApplicationWorld) {
    expect_format_fields(world, "Dashed", "Default", "0.61 mm");
}

#[when("the user undo the weight change")]
fn undo_weight_change(world: &mut ApplicationWorld) {
    clear_selection(world);
    world.undo();
    world.pump(Vec::new());
    expand_format_panel(world);
}

#[then("the no-selection ribbon still displays 0.61 mm")]
fn no_selection_ribbon_still_061(world: &mut ApplicationWorld) {
    assert!(selected_entities(world).is_empty());
    let text = world.window_text(FORMAT_WIN);
    assert!(
        has_text(&text, "0.61 mm"),
        "expected 0.61 mm in no-selection Format, got {text:?}"
    );
}

#[when("the user reselect the line and inspect Format")]
fn reselect_line_inspect_format(world: &mut ApplicationWorld) {
    clear_selection(world);
    let id = upper_line_id(world);
    select_line(world, id);
    expand_format_panel(world);
}

#[then("the weight is Default and the type remains Dashed")]
fn weight_default_type_dashed(world: &mut ApplicationWorld) {
    let line = upper_line_id(world);
    expect_entity_weight(world, line, None);
    expect_entity_line_type(world, line, "dashed");
    expect_format_fields(world, "Dashed", "Default", "Default");
}

#[when("the user redo and finally reselect and inspect the line")]
fn redo_reselect_inspect_line(world: &mut ApplicationWorld) {
    clear_selection(world);
    world.redo();
    world.pump(Vec::new());
    let id = upper_line_id(world);
    select_line(world, id);
    expand_format_panel(world);
}

#[then("the weight is 0.61 mm and the type remains Dashed")]
fn weight_061_type_dashed(world: &mut ApplicationWorld) {
    let line = upper_line_id(world);
    expect_entity_weight(world, line, Some(0.61));
    expect_entity_line_type(world, line, "dashed");
    expect_format_fields(world, "Dashed", "Default", "0.61 mm");
}

// Scenario 14
fn measure_upper_line_length(world: &mut ApplicationWorld) -> String {
    world.key(ViewportPhysicalKey::M, false);
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry("Measure").is_some(),
        "expected Measure window open"
    );
    let geometry = world.edited_geometry();
    let line = geometry.lines().first().copied().expect("upper line");
    let a = geometry.point(line.endpoints[0]).unwrap().position;
    let b = geometry.point(line.endpoints[1]).unwrap().position;
    let on_line = world.sketch_pixel_of([a[0] + (b[0] - a[0]) * 0.25, a[1] + (b[1] - a[1]) * 0.25]);
    synthetic_click(world, on_line);
    world.window_text("Measure")
}

fn close_measure(world: &mut ApplicationWorld) {
    if diagnostics::window_geometry("Measure").is_some() {
        world.escape();
        world.pump(Vec::new());
    }
    if diagnostics::window_geometry("Measure").is_some() {
        click_window_button(world, "Measure", "Close");
    }
}

#[given("the user uses Measure to verify the upper line and then closes Measure")]
fn measure_verify_and_close(world: &mut ApplicationWorld) {
    let text = measure_upper_line_length(world);
    assert!(
        text.contains("43.670"),
        "expected 43.670 mm in Measure, got {text:?}"
    );
    close_measure(world);
}

#[given("Measure reports the upper line length as 43.670 mm")]
fn measure_reports_43670(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let line = geometry.lines().first().copied().expect("upper line");
    let a = geometry.point(line.endpoints[0]).unwrap().position;
    let b = geometry.point(line.endpoints[1]).unwrap().position;
    let len_mm = (b[0] - a[0]).hypot(b[1] - a[1]) * 10.0;
    assert!(
        (len_mm - 43.670).abs() < 1e-3,
        "expected 43.670 mm, got {len_mm}"
    );
}

#[given("the status reports 71 dimensions needed")]
#[then("the status still reports 71 dimensions needed")]
fn status_reports_71_dof(world: &mut ApplicationWorld) {
    world.expect_text("71dimensionsneeded");
}

#[when("the user assign Dashed and 0.61 mm and use Undo and Redo")]
fn assign_dashed_061_undo_redo(world: &mut ApplicationWorld) {
    let line = upper_line_id(world);
    select_line(world, line);
    choose_format_line_type(world, "Dashed");
    choose_format_line_weight(world, "0.61 mm");
    clear_selection(world);
    world.undo();
    world.pump(Vec::new());
    world.redo();
    world.pump(Vec::new());
}

#[when("the user measure the same line")]
fn measure_same_line(world: &mut ApplicationWorld) {
    let text = measure_upper_line_length(world);
    assert!(
        text.contains("43.670"),
        "expected 43.670 mm in Measure, got {text:?}"
    );
}

#[then("its displayed length is 43.670 mm at precision 3.123")]
fn displayed_length_43670(world: &mut ApplicationWorld) {
    let text = world.window_text("Measure");
    assert!(text.contains("43.670"), "expected 43.670 mm, got {text:?}");
    close_measure(world);
}

// Scenario 19
#[given(
    "the user assigns Dashed and 0.61 mm to the upper line while leaving its color at Default, then clears selection"
)]
fn assign_dashed_061_default_color_clear(world: &mut ApplicationWorld) {
    let line = upper_line_id(world);
    select_line(world, line);
    choose_format_line_type(world, "Dashed");
    choose_format_line_weight(world, "0.61 mm");
    clear_selection(world);
}

#[when("the user reselects that same upper line and expands Format")]
fn reselect_same_upper_line_expand_format(world: &mut ApplicationWorld) {
    let id = upper_line_id(world);
    select_line(world, id);
    expand_format_panel(world);
}

#[then("the fields show Dashed, Default color and 0.61 mm weight")]
fn fields_show_dashed_default_061(world: &mut ApplicationWorld) {
    expect_format_fields(world, "Dashed", "Default", "0.61 mm");
}

#[when("empty canvas is clicked")]
fn empty_canvas_clicked(world: &mut ApplicationWorld) {
    clear_selection(world);
}

#[then("the panel closes and selection clears")]
fn panel_closes_selection_clears(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(FORMAT_WIN).is_none());
    assert!(selected_entities(world).is_empty());
}

#[then("no property assignment is made")]
fn no_property_assignment_made(world: &mut ApplicationWorld) {
    let line = upper_line_id(world);
    expect_entity_line_type(world, line, "dashed");
    expect_entity_rgb(world, line, None);
    expect_entity_weight(world, line, Some(0.61));
}

// Scenario 20
#[given("the user expands the Format panel")]
#[given("an editable sketch with the Format panel expanded")]
fn expand_the_format_panel(world: &mut ApplicationWorld) {
    expand_format_panel(world);
}

#[when("the user open the color dropdown")]
fn open_color_dropdown(world: &mut ApplicationWorld) {
    open_format_combo(world, "Color");
}

#[then("Default, Black, Red, Yellow, Green, Cyan, Blue, Magenta, White and Select are offered")]
fn color_dropdown_entries_offered(world: &mut ApplicationWorld) {
    for label in [
        "Default", "Black", "Red", "Yellow", "Green", "Cyan", "Blue", "Magenta", "White", "Select",
    ] {
        world.expect_text(label);
    }
}

#[when("the user choose Select")]
fn user_choose_select(world: &mut ApplicationWorld) {
    pick_popup_item(world, "Select");
}

#[then("the Color dialog shows Basic colors, Custom colors, OK, Cancel and Define Custom Colors")]
fn color_dialog_basic_controls(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(COLOR_WIN).is_some());
    let text = world.window_text(COLOR_WIN);
    for expected in [
        "Basic colors",
        "Custom colors",
        "OK",
        "Cancel",
        "Define Custom Colors",
    ] {
        assert!(
            has_text(&text, expected),
            "expected {expected:?} in Color dialog, got {text:?}"
        );
    }
}

#[when("the user expand Define Custom Colors")]
fn expand_define_custom_colors(world: &mut ApplicationWorld) {
    click_window_button(world, COLOR_WIN, "Define Custom Colors");
}

#[then("a color spectrum and luminance slider are displayed")]
fn color_spectrum_and_luminance_displayed(_world: &mut ApplicationWorld) {
    let (_, size) = diagnostics::window_geometry(COLOR_WIN).expect("Color dialog geometry");
    assert!(
        size[0] >= 500.,
        "expected expanded Color dialog width, got {}",
        size[0]
    );
}

#[then("Hue, Sat, Lum, Red, Green and Blue fields and Add to Custom Colors are available")]
fn color_fields_and_add_available(world: &mut ApplicationWorld) {
    let text = world.window_text(COLOR_WIN);
    for expected in [
        "Hue",
        "Sat",
        "Lum",
        "Red",
        "Green",
        "Blue",
        "Add to Custom Colors",
    ] {
        assert!(
            has_text(&text, expected),
            "expected {expected:?} in expanded Color dialog, got {text:?}"
        );
    }
}

#[then("the Color dialog closes without a new color choice")]
fn color_dialog_closes_no_choice(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(COLOR_WIN).is_none());
    assert_eq!(world.state().sketch_geometry_format.color, None);
}

// Scenario 21
#[when("the user open and scroll the line-weight dropdown through its full captured range")]
fn open_and_scroll_line_weight_range(world: &mut ApplicationWorld) {
    open_format_combo(world, "Line Weight");
    let mut seen = world.text();
    let anchor = format_combo_pixel(world, "Line Weight");
    let popup_pos = [anchor[0], anchor[1] + 50];
    for _ in 0..48 {
        wheel_at(world, popup_pos, -1.0);
        seen.push('\n');
        seen.push_str(&world.text());
    }
    set_observed_text(seen);
}

fn expect_weights_seen(expected: &[&str]) {
    let seen = get_observed_text();
    for label in expected {
        assert!(
            has_text(&seen, label),
            "expected line weight {label:?} in scrolled list"
        );
    }
}

#[then("Default and 0.00, 0.05, 0.10, 0.13, 0.15, 0.18, 0.20, 0.25, 0.30 and 0.36 mm are offered")]
fn weights_range_1(_world: &mut ApplicationWorld) {
    expect_weights_seen(&[
        "Default", "0.00 mm", "0.05 mm", "0.10 mm", "0.13 mm", "0.15 mm", "0.18 mm", "0.20 mm",
        "0.25 mm", "0.30 mm", "0.36 mm",
    ]);
}

#[then("0.41, 0.51, 0.53, 0.61, 0.71, 0.79, 0.89, 0.99, 1.07 and 1.19 mm are offered")]
fn weights_range_2(_world: &mut ApplicationWorld) {
    expect_weights_seen(&[
        "0.41 mm", "0.51 mm", "0.53 mm", "0.61 mm", "0.71 mm", "0.79 mm", "0.89 mm", "0.99 mm",
        "1.07 mm", "1.19 mm",
    ]);
}

#[then("1.40, 1.57, 2.01, 2.79 and 3.99 mm are offered")]
fn weights_range_3(_world: &mut ApplicationWorld) {
    expect_weights_seen(&["1.40 mm", "1.57 mm", "2.01 mm", "2.79 mm", "3.99 mm"]);
}

#[then("the list is dismissed without selecting a weight")]
fn weight_list_dismissed_without_selecting(world: &mut ApplicationWorld) {
    assert!(!world.shows("3.99mm"));
    assert_eq!(world.state().sketch_geometry_format.line_weight_mm, None);
}
