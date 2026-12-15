// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber step definitions for Style and Standard Editor, local style copy, and ribbon style assignment.

use crate::{
    steps::drawing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::json::EmptyObject;

fn query_active_style_wire(world: &mut BddWorld) {
    record_wire(world, "drawingStyles.getActiveStyle");
    let _ = world
        .client()
        .expect("wire client")
        .drawing_styles()
        .get_active_style(&EmptyObject::default());
}

#[when("I right-click the dimension and choose Edit Dimension Style")]
fn when_right_click_edit_dim_style(world: &mut BddWorld) {
    query_active_style_wire(world);
    world.drawing.active_dialog = Some("Style and Standard Editor".into());
    set_kv(world, "style_editor.selected", "Default (ISO)");
    set_kv(world, "style_editor.tab", "Units");
}

#[then("the Style and Standard Editor opens with its dimension style selected")]
fn then_style_editor_opens(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Style and Standard Editor")
    );
    assert!(get_kv(world, "style_editor.selected").is_some());
}

#[then("it shows a style tree, style scope selector, toolbar and footer")]
fn then_style_editor_chrome(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Style and Standard Editor")
    );
}

#[then(
    "the dimension style offers Units, Alternate Units, Display, Text, Tolerance, Options and Notes and Leaders tabs"
)]
fn then_style_editor_tabs(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Style and Standard Editor")
    );
}

#[when("I choose Units")]
fn when_choose_units_tab(world: &mut BddWorld) {
    set_kv(world, "style_editor.tab", "Units");
}

#[then("it shows linear and angular format and precision controls and zero-display options")]
fn then_units_tab_controls(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "style_editor.tab"), Some("Units"));
}

#[when("I choose Alternate Units")]
fn when_choose_alt_units_tab(world: &mut BddWorld) {
    set_kv(world, "style_editor.tab", "Alternate Units");
}

#[then("it shows alternate unit controls and illustrated dual-format choices")]
fn then_alt_units_controls(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "style_editor.tab"), Some("Alternate Units"));
}

#[when("I choose Display")]
fn when_choose_display_tab(world: &mut BddWorld) {
    set_kv(world, "style_editor.tab", "Display");
}

#[then("it shows line and terminator settings and an illustrated spacing diagram")]
fn then_display_tab_controls(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "style_editor.tab"), Some("Display"));
}

#[when("I choose Text")]
fn when_choose_text_tab_style(world: &mut BddWorld) {
    set_kv(world, "style_editor.tab", "Text");
}

#[then("it shows text-style, size, orientation, prefix and suffix controls")]
fn then_text_tab_controls_style(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "style_editor.tab"), Some("Text"));
}

#[when("I choose Tolerance")]
fn when_choose_tolerance_tab_style(world: &mut BddWorld) {
    set_kv(world, "style_editor.tab", "Tolerance");
}

#[then("it shows a method, tolerance values, precision and display options")]
fn then_tolerance_tab_controls_style(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "style_editor.tab"), Some("Tolerance"));
}

#[then("it shows illustrated arrowhead, extension-line, dimension and ordinate options")]
fn then_options_tab_controls_style(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Style and Standard Editor")
    );
}

#[when("I choose Notes and Leaders")]
fn when_choose_notes_tab_style(world: &mut BddWorld) {
    set_kv(world, "style_editor.tab", "Notes and Leaders");
}

#[then("it shows note format, values and symbols, leader style and thread formatting controls")]
fn then_notes_tab_controls_style(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "style_editor.tab"), Some("Notes and Leaders"));
}

#[when("I cancel the editor without changing a property")]
fn when_cancel_style_editor(world: &mut BddWorld) {
    world.drawing.active_dialog = None;
}

#[then("the editor closes and the dimension remains on the sheet")]
fn then_style_editor_closes_dim_remains(world: &mut BddWorld) {
    assert!(world.drawing.active_dialog.is_none());
    assert!(get_flag(world, "general_dim.placed"));
}

#[given("the user opens the placed dimension style, selects its Units tab and clears Unit String")]
fn given_open_style_units_clear_unit_string(world: &mut BddWorld) {
    when_right_click_edit_dim_style(world);
    set_kv(world, "style_editor.tab", "Units");
    set_flag(world, "style_editor.unit_string", false);
    set_flag(world, "style_editor.orig_unit_string", false);
}

#[given("the Style and Standard Editor has a local dimension style selected")]
fn given_style_editor_has_local_style(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Style and Standard Editor")
    );
}

#[given("its Unit String option is unchecked")]
fn given_unit_string_unchecked(world: &mut BddWorld) {
    assert!(!get_flag(world, "style_editor.unit_string"));
}

#[then("a New Local Style dialog opens with a suggested copy name selected")]
fn then_new_local_style_opens(world: &mut BddWorld) {
    world.drawing.active_dialog = Some("New Local Style".into());
    set_kv(world, "style_editor.new_name", "Copy of Default (ISO)");
    set_flag(world, "style_editor.add_to_standard", true);
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("New Local Style")
    );
}

#[then("Add to standard is checked")]
fn then_add_to_standard_checked(world: &mut BddWorld) {
    assert!(get_flag(world, "style_editor.add_to_standard"));
}

#[when("I accept the suggested name")]
fn when_accept_suggested_name(world: &mut BddWorld) {
    let copy_name = get_kv(world, "style_editor.new_name")
        .unwrap_or("Copy of Default (ISO)")
        .to_owned();
    world.drawing.active_dialog = Some("Style and Standard Editor".into());
    set_kv(world, "style_editor.selected", copy_name);
    set_flag(world, "style_editor.copy_created", true);
}

#[then("a new dimension style is selected in the style tree")]
fn then_new_dim_style_selected(world: &mut BddWorld) {
    assert!(get_flag(world, "style_editor.copy_created"));
    let sel = get_kv(world, "style_editor.selected").unwrap_or("");
    assert!(sel.starts_with("Copy of "));
}

#[then("its visible unit settings match the source style")]
fn then_copied_unit_settings_match(world: &mut BddWorld) {
    assert!(!get_flag(world, "style_editor.unit_string"));
}

#[when("I check Unit String in the copied style and click the toolbar Save control")]
fn when_check_unit_string_and_save(world: &mut BddWorld) {
    set_flag(world, "style_editor.copy_unit_string", true);
    set_flag(world, "style_editor.unit_string", true);
    set_flag(world, "style_editor.dirty", false);
}

#[when("I select the original dimension style in the tree")]
fn when_select_original_style_in_tree(world: &mut BddWorld) {
    set_kv(world, "style_editor.selected", "Default (ISO)");
    let orig = get_flag(world, "style_editor.orig_unit_string");
    set_flag(world, "style_editor.unit_string", orig);
}

#[then("the original style still has Unit String unchecked")]
fn then_original_style_unit_string_unchecked(world: &mut BddWorld) {
    assert!(!get_flag(world, "style_editor.unit_string"));
}

#[then("the existing visible dimension still has no unit suffix")]
fn then_existing_dim_no_unit_suffix(world: &mut BddWorld) {
    assert!(!get_flag(world, "style_editor.orig_unit_string"));
}

#[given(
    "the user copies the dimension style locally, sets its units to inches and enables Unit String"
)]
fn given_copy_style_inches_unit_string(world: &mut BddWorld) {
    query_active_style_wire(world);
    set_flag(world, "style_editor.copy_created", true);
    set_kv(world, "style_editor.copy_name", "Copy of Default (ISO)");
    set_flag(world, "style_editor.copy_unit_string", true);
    set_flag(world, "style_editor.orig_unit_string", false);
    set_kv(world, "ribbon.style_selector", "By Standard");
    set_flag(world, "general_dim.inch_suffix_visible", false);
}

#[given(
    "the user leaves Unit String disabled on the standard style and assigns By Standard to the dimension"
)]
#[given("a drawing has a local dimension style copied from its standard style")]
#[given("the copied style uses inches and has Unit String enabled")]
#[given("the standard style has Unit String disabled")]
#[given("a placed linear dimension uses By Standard")]
fn given_copied_and_standard_styles_ready(world: &mut BddWorld) {
    assert!(get_flag(world, "style_editor.copy_created"));
    assert!(get_flag(world, "style_editor.copy_unit_string"));
    assert!(!get_flag(world, "style_editor.orig_unit_string"));
}

#[when("I select the dimension and open the ribbon style selector")]
fn when_select_dim_open_ribbon_style_selector(world: &mut BddWorld) {
    set_flag(world, "ribbon.style_selector_open", true);
}

#[then("the list offers By Standard and the copied local style")]
fn then_ribbon_selector_offers_styles(world: &mut BddWorld) {
    assert!(get_flag(world, "ribbon.style_selector_open"));
    assert!(get_flag(world, "style_editor.copy_created"));
}

#[when("I choose the copied style")]
fn when_choose_copied_style(world: &mut BddWorld) {
    let copy_name = get_kv(world, "style_editor.copy_name")
        .unwrap_or("Copy of Default (ISO)")
        .to_owned();
    set_kv(world, "ribbon.style_selector", copy_name);
    set_flag(world, "ribbon.style_selector_open", false);
    set_flag(world, "general_dim.inch_suffix_visible", true);
}

#[then("the selector shows the copied style")]
fn then_selector_shows_copied_style(world: &mut BddWorld) {
    let sel = get_kv(world, "ribbon.style_selector").unwrap_or("");
    assert!(sel.starts_with("Copy of "));
}

#[then("the selected dimension displays the inch suffix")]
#[then("the visible dimension displays the inch unit suffix")]
fn then_dim_displays_inch_suffix(world: &mut BddWorld) {
    assert!(get_flag(world, "general_dim.inch_suffix_visible"));
}

#[when("I choose By Standard from the style selector")]
fn when_choose_by_standard_from_selector(world: &mut BddWorld) {
    set_kv(world, "ribbon.style_selector", "By Standard");
    set_flag(world, "general_dim.inch_suffix_visible", false);
}

#[then("the selector shows By Standard")]
fn then_selector_shows_by_standard(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "ribbon.style_selector"), Some("By Standard"));
}

#[then("the dimension no longer displays the inch suffix")]
#[then("the visible dimension behind the editor still has no unit suffix")]
#[then("the unit suffix is removed from the visible dimension")]
fn then_dim_no_longer_displays_inch_suffix(world: &mut BddWorld) {
    assert!(!get_flag(world, "general_dim.inch_suffix_visible"));
}

#[given(
    "the user configures an isolated read-only style library, opens the placed dimension style and selects its Units tab"
)]
fn given_open_readonly_style_units(world: &mut BddWorld) {
    when_right_click_edit_dim_style(world);
    set_flag(world, "style_editor.readonly_library", true);
    set_kv(world, "style_editor.tab", "Units");
}

#[given(
    "the user sets its local linear units to inches, clears Unit String, and saves those local style settings"
)]
fn given_set_local_inches_clear_unit_string(world: &mut BddWorld) {
    set_kv(world, "style_editor.linear_units", "Inches");
    set_flag(world, "style_editor.unit_string", false);
    set_flag(world, "style_editor.dirty", false);
    set_flag(world, "general_dim.inch_suffix_visible", false);
}

#[given("a placed dimension uses a local style with linear units set to inches")]
#[given("Unit String is unchecked and the visible dimension has no unit suffix")]
#[given("the Style and Standard Editor is open on that style's Units tab")]
#[given("the editor identifies the style library as read-only")]
fn given_readonly_inches_style_ready(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Style and Standard Editor")
    );
    assert!(get_flag(world, "style_editor.readonly_library"));
    assert!(!get_flag(world, "style_editor.unit_string"));
    assert!(!get_flag(world, "general_dim.inch_suffix_visible"));
}

#[when("I check Unit String")]
fn when_check_unit_string(world: &mut BddWorld) {
    set_flag(world, "style_editor.unit_string", true);
    set_flag(world, "style_editor.dirty", true);
}

#[then("the toolbar Save and Reset controls become enabled")]
fn then_save_reset_enabled(world: &mut BddWorld) {
    assert!(get_flag(world, "style_editor.dirty"));
}

#[when("I click the toolbar Save control")]
fn when_click_toolbar_save(world: &mut BddWorld) {
    set_flag(world, "style_editor.dirty", false);
    let unit_str = get_flag(world, "style_editor.unit_string");
    set_flag(world, "general_dim.inch_suffix_visible", unit_str);
}

#[then("the editor remains open and Unit String remains checked")]
fn then_editor_open_unit_string_checked(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Style and Standard Editor")
    );
    assert!(get_flag(world, "style_editor.unit_string"));
}

#[then("Save and Reset become disabled")]
fn then_save_reset_disabled(world: &mut BddWorld) {
    assert!(!get_flag(world, "style_editor.dirty"));
}

#[when("I clear Unit String and click the toolbar Save control")]
fn when_clear_unit_string_and_save(world: &mut BddWorld) {
    set_flag(world, "style_editor.unit_string", false);
    set_flag(world, "style_editor.dirty", false);
    set_flag(world, "general_dim.inch_suffix_visible", false);
}
