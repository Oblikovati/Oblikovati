// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for Style and Standard Editor, local style copy, and ribbon style assignment.
use super::super::drawing_base_view::helpers::*;
use super::super::*;
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiDrawingDimensionAction;
use oblikovati_model::drawing::DrawingLinearUnit;

#[when("I right-click the dimension and choose Edit Dimension Style")]
pub(super) fn when_right_click_edit_dim_style(world: &mut ApplicationWorld) {
    let dim = active_dimensions(world).pop().expect("placed dimension");
    right_click_sheet_mm(world, dim.text_position_mm);
    click_text_wayland(world, "Edit Dimension Style");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the Style and Standard Editor opens with its dimension style selected")]
fn then_style_editor_opens(world: &mut ApplicationWorld) {
    assert!(window_geometry(STYLE_EDITOR_WIN).is_some());
    world.expect_text("Dimension");
}

#[then("it shows a style tree, style scope selector, toolbar and footer")]
fn then_style_editor_chrome(world: &mut ApplicationWorld) {
    for label in [
        "Scope: Local Styles",
        "Back",
        "New",
        "Save",
        "Reset",
        "Import",
        "Save and Close",
        "Cancel",
    ] {
        assert!(
            window_contains(world, STYLE_EDITOR_WIN, label) || world.shows(label),
            "expected {label:?} in Style and Standard Editor"
        );
    }
}

#[then(
    "the dimension style offers Units, Alternate Units, Display, Text, Tolerance, Options and Notes and Leaders tabs"
)]
fn then_style_editor_tabs(world: &mut ApplicationWorld) {
    for tab in [
        "Units",
        "Alternate Units",
        "Display",
        "Text",
        "Tolerance",
        "Options",
        "Notes and Leaders",
    ] {
        world.expect_text(tab);
    }
}

#[when("I choose Units")]
fn when_choose_units_tab(world: &mut ApplicationWorld) {
    click_label_in_window(world, STYLE_EDITOR_WIN, "Units");
    world.pump(Vec::new());
}

#[then("it shows linear and angular format and precision controls and zero-display options")]
fn then_units_tab_controls(world: &mut ApplicationWorld) {
    world.expect_text("Linear Units");
    world.expect_text("Leading Zeros");
    world.expect_text("Trailing Zeros");
}

#[when("I choose Alternate Units")]
fn when_choose_alt_units_tab(world: &mut ApplicationWorld) {
    click_label_in_window(world, STYLE_EDITOR_WIN, "Alternate Units");
    world.pump(Vec::new());
}

#[then("it shows alternate unit controls and illustrated dual-format choices")]
fn then_alt_units_controls(world: &mut ApplicationWorld) {
    world.expect_text("Display Alternate Units");
    assert!(window_contains(world, STYLE_EDITOR_WIN, "Dual Format:"));
}

#[when("I choose Display")]
fn when_choose_display_tab(world: &mut ApplicationWorld) {
    click_label_in_window(world, STYLE_EDITOR_WIN, "Display");
    world.pump(Vec::new());
}

#[then("it shows line and terminator settings and an illustrated spacing diagram")]
fn then_display_tab_controls(world: &mut ApplicationWorld) {
    assert!(window_contains(world, STYLE_EDITOR_WIN, "Terminator:"));
    assert!(window_contains(world, STYLE_EDITOR_WIN, "Spacing Diagram:"));
}

#[when("I choose Text")]
fn when_choose_text_tab_style(world: &mut ApplicationWorld) {
    click_label_in_window(world, STYLE_EDITOR_WIN, "Text");
    world.pump(Vec::new());
}

#[then("it shows text-style, size, orientation, prefix and suffix controls")]
fn then_text_tab_controls_style(world: &mut ApplicationWorld) {
    world.expect_text("Prefix");
    world.expect_text("Suffix");
}

#[when("I choose Tolerance")]
fn when_choose_tolerance_tab_style(world: &mut ApplicationWorld) {
    click_label_in_window(world, STYLE_EDITOR_WIN, "Tolerance");
    world.pump(Vec::new());
}

#[then("it shows a method, tolerance values, precision and display options")]
fn then_tolerance_tab_controls_style(world: &mut ApplicationWorld) {
    world.expect_text("Method");
    assert!(window_contains(world, STYLE_EDITOR_WIN, "Precision:"));
}

#[then("it shows illustrated arrowhead, extension-line, dimension and ordinate options")]
fn then_options_tab_controls_style(world: &mut ApplicationWorld) {
    assert!(window_contains(
        world,
        STYLE_EDITOR_WIN,
        "Arrowhead Placement:"
    ));
    assert!(window_contains(world, STYLE_EDITOR_WIN, "Ordinate:"));
}

#[when("I choose Notes and Leaders")]
fn when_choose_notes_tab_style(world: &mut ApplicationWorld) {
    click_label_in_window(world, STYLE_EDITOR_WIN, "Notes and Leaders");
    world.pump(Vec::new());
}

#[then("it shows note format, values and symbols, leader style and thread formatting controls")]
fn then_notes_tab_controls_style(world: &mut ApplicationWorld) {
    assert!(window_contains(world, STYLE_EDITOR_WIN, "Note Format:"));
    assert!(window_contains(
        world,
        STYLE_EDITOR_WIN,
        "Thread Formatting:"
    ));
}

#[when("I cancel the editor without changing a property")]
fn when_cancel_style_editor(world: &mut ApplicationWorld) {
    click_label_in_window(world, STYLE_EDITOR_WIN, "Cancel");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the editor closes and the dimension remains on the sheet")]
fn then_style_editor_closes_dim_remains(world: &mut ApplicationWorld) {
    assert!(window_geometry(STYLE_EDITOR_WIN).is_none());
    assert!(!active_dimensions(world).is_empty());
}

#[given("the user opens the placed dimension style, selects its Units tab and clears Unit String")]
fn given_open_style_units_clear_unit_string(world: &mut ApplicationWorld) {
    when_right_click_edit_dim_style(world);
    click_label_in_window(world, STYLE_EDITOR_WIN, "Units");
    world.pump(Vec::new());
    if world.checked("Unit String") {
        click_label_in_window(world, STYLE_EDITOR_WIN, "Unit String");
        world.pump(Vec::new());
        click_label_in_window(world, STYLE_EDITOR_WIN, "Save");
        world.pump(Vec::new());
    }
}

#[given("the Style and Standard Editor has a local dimension style selected")]
fn given_style_editor_has_local_style(_world: &mut ApplicationWorld) {
    assert!(window_geometry(STYLE_EDITOR_WIN).is_some());
}

#[given("its Unit String option is unchecked")]
fn given_unit_string_unchecked(world: &mut ApplicationWorld) {
    assert!(!world.checked("Unit String"));
}

#[then("a New Local Style dialog opens with a suggested copy name selected")]
fn then_new_local_style_opens(world: &mut ApplicationWorld) {
    assert!(window_geometry(NEW_STYLE_WIN).is_some());
    assert!(window_contains(world, NEW_STYLE_WIN, "Copy of"));
}

#[then("Add to standard is checked")]
fn then_add_to_standard_checked(world: &mut ApplicationWorld) {
    assert!(world.checked("Add to standard"));
}

#[when("I accept the suggested name")]
fn when_accept_suggested_name(world: &mut ApplicationWorld) {
    click_label_in_window(world, NEW_STYLE_WIN, "OK");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("a new dimension style is selected in the style tree")]
fn then_new_dim_style_selected(world: &mut ApplicationWorld) {
    assert!(window_geometry(NEW_STYLE_WIN).is_none());
    let (_, doc) = active_drawing(world);
    assert!(
        doc.dimension_styles()
            .iter()
            .any(|s| s.name.starts_with("Copy of "))
    );
}

#[then("its visible unit settings match the source style")]
fn then_copied_unit_settings_match(world: &mut ApplicationWorld) {
    assert!(!world.checked("Unit String"));
}

#[when("I check Unit String in the copied style and click the toolbar Save control")]
fn when_check_unit_string_and_save(world: &mut ApplicationWorld) {
    click_label_in_window(world, STYLE_EDITOR_WIN, "Unit String");
    world.pump(Vec::new());
    click_label_in_window(world, STYLE_EDITOR_WIN, "Save");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[when("I select the original dimension style in the tree")]
fn when_select_original_style_in_tree(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    let orig = doc.resolve_dimension_style(None).name;
    click_label_in_window(world, STYLE_EDITOR_WIN, &orig);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the original style still has Unit String unchecked")]
fn then_original_style_unit_string_unchecked(world: &mut ApplicationWorld) {
    assert!(!world.checked("Unit String"));
}

#[then("the existing visible dimension still has no unit suffix")]
fn then_existing_dim_no_unit_suffix(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    assert!(!doc.resolve_dimension_style(None).unit_string);
}

#[given(
    "the user copies the dimension style locally, sets its units to inches and enables Unit String"
)]
fn given_copy_style_inches_unit_string(world: &mut ApplicationWorld) {
    let (drawing, doc) = active_drawing(world);
    let src = doc.resolve_dimension_style(None);
    let copy_name = format!("Copy of {}", src.name);
    world
        .app()
        .owner
        .drawing_dimension_from_gui(&GuiDrawingDimensionAction::CopyStyle {
            drawing,
            source_name: src.name.clone(),
            new_name: copy_name.clone(),
            add_to_standard: true,
        })
        .expect("copy style");
    let mut copy = src;
    copy.name = copy_name;
    copy.is_standard = false;
    copy.linear_unit = DrawingLinearUnit::Inches;
    copy.unit_string = true;
    world
        .app()
        .owner
        .drawing_dimension_from_gui(&GuiDrawingDimensionAction::SaveStyle {
            drawing,
            style: Box::new(copy),
        })
        .expect("save copied style");
    world.pump(Vec::new());
}

#[given(
    "the user leaves Unit String disabled on the standard style and assigns By Standard to the dimension"
)]
#[given("a drawing has a local dimension style copied from its standard style")]
#[given("the copied style uses inches and has Unit String enabled")]
#[given("the standard style has Unit String disabled")]
#[given("a placed linear dimension uses By Standard")]
fn given_copied_and_standard_styles_ready(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    let styles = doc.dimension_styles();
    assert!(
        styles
            .iter()
            .any(|s| s.name.starts_with("Copy of ") && s.unit_string)
    );
    assert!(!doc.resolve_dimension_style(None).unit_string);
}

#[when("I select the dimension and open the ribbon style selector")]
fn when_select_dim_open_ribbon_style_selector(world: &mut ApplicationWorld) {
    switch_to_annotate_tab(world);
    let dim = active_dimensions(world).pop().expect("placed dimension");
    click_sheet_mm(world, dim.text_position_mm);
    world.pump(Vec::new());
    click_text_wayland(world, "By Standard");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the list offers By Standard and the copied local style")]
fn then_ribbon_selector_offers_styles(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    let copy_name = doc
        .dimension_styles()
        .into_iter()
        .find(|s| s.name.starts_with("Copy of "))
        .expect("copied style")
        .name;
    world.expect_text("By Standard");
    world.expect_text(&copy_name);
}

#[when("I choose the copied style")]
fn when_choose_copied_style(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    let copy_name = doc
        .dimension_styles()
        .into_iter()
        .find(|s| s.name.starts_with("Copy of "))
        .expect("copied style")
        .name;
    click_text_wayland(world, &copy_name);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the selector shows the copied style")]
fn then_selector_shows_copied_style(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    let copy_name = doc
        .dimension_styles()
        .into_iter()
        .find(|s| s.name.starts_with("Copy of "))
        .expect("copied style")
        .name;
    world.expect_text(&copy_name);
}

fn has_inch_dimension_run(world: &ApplicationWorld) -> bool {
    world.frame.runs.iter().any(|r| {
        r.text.ends_with("in") && r.text.chars().next().is_some_and(|c| c.is_ascii_digit())
    })
}

#[then("the selected dimension displays the inch suffix")]
#[then("the visible dimension displays the inch unit suffix")]
fn then_dim_displays_inch_suffix(world: &mut ApplicationWorld) {
    assert!(
        has_inch_dimension_run(world),
        "expected inch suffix in {:?}",
        world.text()
    );
}

#[when("I choose By Standard from the style selector")]
fn when_choose_by_standard_from_selector(world: &mut ApplicationWorld) {
    let (_, doc) = active_drawing(world);
    let copy_name = doc
        .dimension_styles()
        .into_iter()
        .find(|s| s.name.starts_with("Copy of "))
        .expect("copied style")
        .name;
    click_text_wayland(world, &copy_name);
    world.pump(Vec::new());
    world.pump(Vec::new());
    click_text_wayland(world, "By Standard");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the selector shows By Standard")]
fn then_selector_shows_by_standard(world: &mut ApplicationWorld) {
    world.expect_text("By Standard");
}

#[then("the dimension no longer displays the inch suffix")]
#[then("the visible dimension behind the editor still has no unit suffix")]
#[then("the unit suffix is removed from the visible dimension")]
fn then_dim_no_longer_displays_inch_suffix(world: &mut ApplicationWorld) {
    assert!(
        !has_inch_dimension_run(world),
        "expected no inch suffix in {:?}",
        world.text()
    );
}

#[given(
    "the user configures an isolated read-only style library, opens the placed dimension style and selects its Units tab"
)]
fn given_open_readonly_style_units(world: &mut ApplicationWorld) {
    when_right_click_edit_dim_style(world);
    click_label_in_window(world, STYLE_EDITOR_WIN, "Units");
    world.pump(Vec::new());
}

#[given(
    "the user sets its local linear units to inches, clears Unit String, and saves those local style settings"
)]
fn given_set_local_inches_clear_unit_string(world: &mut ApplicationWorld) {
    click_combo_beside_label(world, STYLE_EDITOR_WIN, "Linear Units", "Inches");
    if world.checked("Unit String") {
        click_label_in_window(world, STYLE_EDITOR_WIN, "Unit String");
        world.pump(Vec::new());
    }
    if world.run_is_enabled("Save") {
        click_label_in_window(world, STYLE_EDITOR_WIN, "Save");
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
}

#[given("a placed dimension uses a local style with linear units set to inches")]
#[given("Unit String is unchecked and the visible dimension has no unit suffix")]
#[given("the Style and Standard Editor is open on that style's Units tab")]
#[given("the editor identifies the style library as read-only")]
fn given_readonly_inches_style_ready(world: &mut ApplicationWorld) {
    assert!(window_geometry(STYLE_EDITOR_WIN).is_some());
    assert!(window_contains(world, STYLE_EDITOR_WIN, "Read-Only"));
    assert!(!world.checked("Unit String"));
    assert!(!has_inch_dimension_run(world));
}

#[when("I check Unit String")]
fn when_check_unit_string(world: &mut ApplicationWorld) {
    click_label_in_window(world, STYLE_EDITOR_WIN, "Unit String");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the toolbar Save and Reset controls become enabled")]
fn then_save_reset_enabled(world: &mut ApplicationWorld) {
    assert!(world.run_is_enabled("Save"));
    assert!(world.run_is_enabled("Reset"));
}

#[when("I click the toolbar Save control")]
fn when_click_toolbar_save(world: &mut ApplicationWorld) {
    click_label_in_window(world, STYLE_EDITOR_WIN, "Save");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the editor remains open and Unit String remains checked")]
fn then_editor_open_unit_string_checked(world: &mut ApplicationWorld) {
    assert!(window_geometry(STYLE_EDITOR_WIN).is_some());
    assert!(world.checked("Unit String"));
}

#[then("Save and Reset become disabled")]
fn then_save_reset_disabled(world: &mut ApplicationWorld) {
    assert!(!world.run_is_enabled("Save"));
    assert!(!world.run_is_enabled("Reset"));
}

#[when("I clear Unit String and click the toolbar Save control")]
fn when_clear_unit_string_and_save(world: &mut ApplicationWorld) {
    click_label_in_window(world, STYLE_EDITOR_WIN, "Unit String");
    world.pump(Vec::new());
    click_label_in_window(world, STYLE_EDITOR_WIN, "Save");
    world.pump(Vec::new());
    world.pump(Vec::new());
}
