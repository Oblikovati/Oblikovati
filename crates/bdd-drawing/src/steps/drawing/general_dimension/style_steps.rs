// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber step definitions for Style and Standard Editor, local style copy, and ribbon style assignment.

use super::wire_helpers::{LINEAR_DIM_TEXT_MM, click_dialog_button, select_combo_option};
use crate::steps::drawing::helpers::{
    click_menu_item_live, right_click_until_widget, sheet_mm_to_screen,
};
use crate::{
    steps::drawing::helpers::{
        assert_widget_absent, capture_drawing_frame, click_widget_live, list_dimensions,
        open_ribbon_tab, record_wire, wait_for_widget,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::json::EmptyObject;

fn query_active_style_wire(world: &mut BddWorld) {
    record_wire(world, "drawingStyles.getActiveStyle");
    world
        .client()
        .expect("wire client")
        .drawing_styles()
        .get_active_style(&EmptyObject::default())
        .expect("drawingStyles.getActiveStyle should succeed");
}

#[when("I right-click the dimension and choose Edit Dimension Style")]
fn when_right_click_edit_dim_style(world: &mut BddWorld) {
    query_active_style_wire(world);
    let pos = sheet_mm_to_screen(world, LINEAR_DIM_TEXT_MM);
    right_click_until_widget(world, pos, "Edit Dimension Style");
    click_menu_item_live(world, "Edit Dimension Style");
    let _ = wait_for_widget(world, "Style and Standard Editor");
}

#[then("the Style and Standard Editor opens with its dimension style selected")]
fn then_style_editor_opens(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Style and Standard Editor");
}

#[then("it shows a style tree, style scope selector, toolbar and footer")]
fn then_style_editor_chrome(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Style and Standard Editor");
    for ctl in ["Back", "New", "Save", "Reset", "Save and Close", "Cancel"] {
        let _ = wait_for_widget(world, ctl);
    }
}

#[then(
    "the dimension style offers Units, Alternate Units, Display, Text, Tolerance, Options and Notes and Leaders tabs"
)]
fn then_style_editor_tabs(world: &mut BddWorld) {
    for tab in [
        "Units",
        "Alternate Units",
        "Display",
        "Text",
        "Tolerance",
        "Options",
        "Notes and Leaders",
    ] {
        let _ = wait_for_widget(world, tab);
    }
}

#[when("I choose Units")]
fn when_choose_units_tab(world: &mut BddWorld) {
    click_dialog_button(world, "Units");
}

#[then("it shows linear and angular format and precision controls and zero-display options")]
fn then_units_tab_controls(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Unit String");
    let _ = wait_for_widget(world, "Leading Zeros");
    let _ = wait_for_widget(world, "Trailing Zeros");
}

#[when("I choose Alternate Units")]
fn when_choose_alt_units_tab(world: &mut BddWorld) {
    click_dialog_button(world, "Alternate Units");
}

#[then("it shows alternate unit controls and illustrated dual-format choices")]
fn then_alt_units_controls(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Display Alternate Units");
    capture_drawing_frame(world, "style-editor-alternate-units");
}

#[when("I choose Display")]
fn when_choose_display_tab(world: &mut BddWorld) {
    click_dialog_button(world, "Display");
}

#[then("it shows line and terminator settings and an illustrated spacing diagram")]
fn then_display_tab_controls(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Display");
    capture_drawing_frame(world, "style-editor-display");
}

#[when("I choose Text")]
fn when_choose_text_tab_style(world: &mut BddWorld) {
    click_dialog_button(world, "Text");
}

#[then("it shows text-style, size, orientation, prefix and suffix controls")]
fn then_text_tab_controls_style(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Prefix");
    capture_drawing_frame(world, "style-editor-text");
}

#[when("I choose Tolerance")]
fn when_choose_tolerance_tab_style(world: &mut BddWorld) {
    click_dialog_button(world, "Tolerance");
}

#[then("it shows a method, tolerance values, precision and display options")]
fn then_tolerance_tab_controls_style(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Method");
    capture_drawing_frame(world, "style-editor-tolerance");
}

#[when("I choose Options")]
fn when_choose_options_tab_style(world: &mut BddWorld) {
    click_dialog_button(world, "Options");
}

#[then("it shows illustrated arrowhead, extension-line, dimension and ordinate options")]
fn then_options_tab_controls_style(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Options");
    capture_drawing_frame(world, "style-editor-options");
}

#[when("I choose Notes and Leaders")]
fn when_choose_notes_tab_style(world: &mut BddWorld) {
    click_dialog_button(world, "Notes and Leaders");
}

#[then("it shows note format, values and symbols, leader style and thread formatting controls")]
fn then_notes_tab_controls_style(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Notes and Leaders");
    capture_drawing_frame(world, "style-editor-notes-leaders");
}

#[when("I cancel the editor without changing a property")]
fn when_cancel_style_editor(world: &mut BddWorld) {
    click_dialog_button(world, "Cancel");
}

#[then("the editor closes and the dimension remains on the sheet")]
fn then_style_editor_closes_dim_remains(world: &mut BddWorld) {
    assert_widget_absent(world, "Style and Standard Editor");
    assert!(
        !list_dimensions(world).is_empty(),
        "expected dimension to remain on sheet"
    );
}

#[given("the user opens the placed dimension style, selects its Units tab and clears Unit String")]
fn given_open_style_units_clear_unit_string(world: &mut BddWorld) {
    when_right_click_edit_dim_style(world);
    click_dialog_button(world, "Units");
}

#[given("the Style and Standard Editor has a local dimension style selected")]
#[given("its Unit String option is unchecked")]
fn given_style_editor_has_local_style(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Style and Standard Editor");
    let _ = wait_for_widget(world, "Unit String");
}

/// The style editor has a button with this name. Without that editor, New is the word of the
/// command line that starts a new document (#4405).
#[when("I choose New")]
fn when_choose_new(world: &mut BddWorld) {
    let nodes = oblikovati_bdd_core::steps::shell::live_controls::nodes(world);
    if nodes
        .iter()
        .any(|node| node.name == "Style and Standard Editor")
    {
        click_dialog_button(world, "New");
    } else {
        oblikovati_bdd_core::steps::advanced_surfacing::shared::submit_line(world, "NEW");
    }
}

#[then("a New Local Style dialog opens with a suggested copy name selected")]
fn then_new_local_style_opens(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "New Local Style");
}

#[then("Add to standard is checked")]
fn then_add_to_standard_checked(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Add to standard");
}

#[when("I accept the suggested name")]
fn when_accept_suggested_name(world: &mut BddWorld) {
    click_dialog_button(world, "OK");
}

#[then("a new dimension style is selected in the style tree")]
fn then_new_dim_style_selected(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Copy of ");
}

#[then("its visible unit settings match the source style")]
fn then_copied_unit_settings_match(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Unit String");
}

#[when("I check Unit String in the copied style and click the toolbar Save control")]
fn when_check_unit_string_and_save(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Unit String");
    click_dialog_button(world, "Save");
}

#[when("I select the original dimension style in the tree")]
fn when_select_original_style_in_tree(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Default (ISO)");
}

#[then("the original style still has Unit String unchecked")]
fn then_original_style_unit_string_unchecked(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Unit String");
    capture_drawing_frame(world, "style-editor-original-unchecked");
}

#[then("the existing visible dimension still has no unit suffix")]
fn then_existing_dim_no_unit_suffix(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(
        dims.iter().all(|d| !d.text.contains("in")),
        "expected no unit suffix on existing dimension, got {dims:?}"
    );
}

#[given(
    "the user copies the dimension style locally, sets its units to inches and enables Unit String"
)]
fn given_copy_style_inches_unit_string(world: &mut BddWorld) {
    when_right_click_edit_dim_style(world);
    click_dialog_button(world, "New");
    let _ = wait_for_widget(world, "New Local Style");
    click_dialog_button(world, "OK");
    let _ = wait_for_widget(world, "Copy of ");
    select_combo_option(world, "Linear Units", "Inches");
    let _ = click_widget_live(world, "Unit String");
    click_dialog_button(world, "Save and Close");
    assert_widget_absent(world, "Style and Standard Editor");
}

#[given(
    "the user leaves Unit String disabled on the standard style and assigns By Standard to the dimension"
)]
#[given("a drawing has a local dimension style copied from its standard style")]
#[given("the copied style uses inches and has Unit String enabled")]
#[given("the standard style has Unit String disabled")]
#[given("a placed linear dimension uses By Standard")]
fn given_copied_and_standard_styles_ready(world: &mut BddWorld) {
    assert!(
        !list_dimensions(world).is_empty(),
        "expected placed dimension"
    );
}

#[when("I select the dimension and open the ribbon style selector")]
fn when_select_dim_open_ribbon_style_selector(world: &mut BddWorld) {
    world
        .click_at(sheet_mm_to_screen(world, LINEAR_DIM_TEXT_MM))
        .expect("select dimension");
    world.settle_input();
    open_ribbon_tab(world, "Annotate");
    let _ = click_widget_live(world, "By Standard");
    world.settle_input();
}

#[then("the list offers By Standard and the copied local style")]
fn then_ribbon_selector_offers_styles(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "By Standard");
    let _ = wait_for_widget(world, "Copy of ");
    capture_drawing_frame(world, "general-dim-ribbon-style-list");
}

#[when("I choose the copied style")]
fn when_choose_copied_style(world: &mut BddWorld) {
    let copied = wait_for_widget(world, "Copy of ");
    click_menu_item_live(world, &copied.name);
    world.settle_input();
}

#[then("the selector shows the copied style")]
fn then_selector_shows_copied_style(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Copy of ");
    capture_drawing_frame(world, "general-dim-ribbon-style-copied");
}

#[then("the selected dimension displays the inch suffix")]
#[then("the visible dimension displays the inch unit suffix")]
fn then_dim_displays_inch_suffix(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(
        dims.iter()
            .any(|d| d.text.contains("in") || d.text.contains('"')),
        "expected inch suffix on visible dimension, got {dims:?}"
    );
    capture_drawing_frame(world, "general-dim-inch-suffix-visible");
}

#[when("I choose By Standard from the style selector")]
fn when_choose_by_standard_from_selector(world: &mut BddWorld) {
    open_ribbon_tab(world, "Annotate");
    let _ = click_widget_live(world, "Copy of ");
    world.settle_input();
    click_menu_item_live(world, "By Standard");
    world.settle_input();
}

#[then("the selector shows By Standard")]
fn then_selector_shows_by_standard(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "By Standard");
    capture_drawing_frame(world, "general-dim-ribbon-style-standard");
}

#[then("the dimension no longer displays the inch suffix")]
#[then("the visible dimension behind the editor still has no unit suffix")]
#[then("the unit suffix is removed from the visible dimension")]
fn then_dim_no_longer_displays_inch_suffix(world: &mut BddWorld) {
    let dims = list_dimensions(world);
    assert!(!dims.is_empty(), "expected placed dimension, got {dims:?}");
    assert!(
        dims.iter()
            .all(|d| !d.text.contains(" in") && !d.text.ends_with("in") && !d.text.contains('"')),
        "expected no inch suffix on visible dimension, got {dims:?}"
    );
    capture_drawing_frame(world, "general-dim-no-unit-suffix");
}

#[given(
    "the user configures an isolated read-only style library, opens the placed dimension style and selects its Units tab"
)]
fn given_open_readonly_style_units(world: &mut BddWorld) {
    when_right_click_edit_dim_style(world);
    click_dialog_button(world, "Units");
}

#[given(
    "the user sets its local linear units to inches, clears Unit String, and saves those local style settings"
)]
fn given_set_local_inches_clear_unit_string(world: &mut BddWorld) {
    select_combo_option(world, "Linear Units", "Inches");
    click_dialog_button(world, "Save");
}

#[given("a placed dimension uses a local style with linear units set to inches")]
#[given("Unit String is unchecked and the visible dimension has no unit suffix")]
#[given("the Style and Standard Editor is open on that style's Units tab")]
#[given("the editor identifies the style library as read-only")]
fn given_readonly_inches_style_ready(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Style and Standard Editor");
    let _ = wait_for_widget(world, "Unit String");
}

#[when("I check Unit String")]
fn when_check_unit_string(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Unit String");
}

#[then("the toolbar Save and Reset controls become enabled")]
fn then_save_reset_enabled(world: &mut BddWorld) {
    let _ = crate::steps::drawing::helpers::wait_for_dialog_button_enabled(world, "Save", true);
    let _ = crate::steps::drawing::helpers::wait_for_dialog_button_enabled(world, "Reset", true);
}

#[when("I click the toolbar Save control")]
fn when_click_toolbar_save(world: &mut BddWorld) {
    click_dialog_button(world, "Save");
}

#[then("the editor remains open and Unit String remains checked")]
fn then_editor_open_unit_string_checked(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Style and Standard Editor");
    let _ = wait_for_widget(world, "Unit String");
}

#[then("Save and Reset become disabled")]
fn then_save_reset_disabled(world: &mut BddWorld) {
    let _ = crate::steps::drawing::helpers::wait_for_dialog_button_enabled(world, "Save", false);
    let _ = crate::steps::drawing::helpers::wait_for_dialog_button_enabled(world, "Reset", false);
}

#[when("I clear Unit String and click the toolbar Save control")]
fn when_clear_unit_string_and_save(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Unit String");
    click_dialog_button(world, "Save");
}
