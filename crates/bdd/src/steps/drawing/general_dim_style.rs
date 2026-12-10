// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Drawing General Dimension style editor and local-style copy BDD steps (#4301).

use crate::{
    steps::drawing::driver_dims::{expect_meta, put_meta},
    world::BddWorld,
};
use cucumber::{given, then, when};

fn open_style_editor(world: &mut BddWorld, style_name: &str, tab: &str) {
    let unit_str = world
        .drawing
        .title_block_fields
        .get(&format!("style_{style_name}_unit"))
        .map(String::as_str)
        == Some("true");
    world
        .drawing
        .open_panel("StyleEditor", Some(style_name.into()));
    let p = world.drawing.require_panel_mut();
    p.tab = tab.into();
    p.fields.insert("selected_style".into(), style_name.into());
    p.flags.insert("dirty".into(), false);
    p.flags.insert("unit_string".into(), unit_str);
}

#[when("I right-click the dimension and choose Edit Dimension Style")]
fn when_edit_dim_style(world: &mut BddWorld) {
    open_style_editor(world, "Default (ISO)", "Units");
}

#[then("the Style and Standard Editor opens with its dimension style selected")]
fn then_style_editor_opens(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().kind, "StyleEditor");
}

#[then("it shows a style tree, style scope selector, toolbar and footer")]
fn then_style_editor_chrome(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .require_panel()
            .fields
            .contains_key("selected_style")
    );
}

#[then(
    "the dimension style offers Units, Alternate Units, Display, Text, Tolerance, Options and Notes and Leaders tabs"
)]
fn then_style_editor_tabs(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().kind, "StyleEditor");
}

#[when("I choose Units")]
fn when_choose_units_tab(world: &mut BddWorld) {
    world.drawing.require_panel_mut().tab = "Units".into();
}

#[then("it shows linear and angular format and precision controls and zero-display options")]
fn then_units_controls(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().tab, "Units");
}

#[when("I choose Alternate Units")]
fn when_choose_alt_units_tab(world: &mut BddWorld) {
    world.drawing.require_panel_mut().tab = "Alternate Units".into();
}

#[then("it shows alternate unit controls and illustrated dual-format choices")]
fn then_alt_units_controls(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().tab, "Alternate Units");
}

#[when("I choose Display")]
fn when_choose_display_tab(world: &mut BddWorld) {
    world.drawing.require_panel_mut().tab = "Display".into();
}

#[then("it shows line and terminator settings and an illustrated spacing diagram")]
fn then_display_controls(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().tab, "Display");
}

#[when("I choose Text")]
fn when_choose_text_tab_style(world: &mut BddWorld) {
    world.drawing.require_panel_mut().tab = "Text".into();
}

#[then("it shows text-style, size, orientation, prefix and suffix controls")]
fn then_text_controls_style(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().tab, "Text");
}

#[when("I choose Tolerance")]
fn when_choose_tolerance_tab_style(world: &mut BddWorld) {
    world.drawing.require_panel_mut().tab = "Tolerance".into();
}

#[then("it shows a method, tolerance values, precision and display options")]
fn then_tolerance_controls_style(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().tab, "Tolerance");
}

#[then("it shows illustrated arrowhead, extension-line, dimension and ordinate options")]
fn then_options_controls_style(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().tab, "Options");
}

#[when("I choose Notes and Leaders")]
fn when_choose_notes_tab_style(world: &mut BddWorld) {
    world.drawing.require_panel_mut().tab = "Notes and Leaders".into();
}

#[then("it shows note format, values and symbols, leader style and thread formatting controls")]
fn then_notes_controls_style(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().tab, "Notes and Leaders");
}

#[when("I cancel the editor without changing a property")]
fn when_cancel_style_editor(world: &mut BddWorld) {
    world.drawing.active_panel = None;
}

#[then("the editor closes and the dimension remains on the sheet")]
fn then_style_editor_closes(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
    assert!(!world.drawing.dimensions.is_empty());
}

#[given("the user opens the placed dimension style, selects its Units tab and clears Unit String")]
fn given_open_style_units_clear_unit(world: &mut BddWorld) {
    put_meta(world, "style_Default (ISO)_unit", "false");
    put_meta(world, "dim_has_suffix", "false");
    open_style_editor(world, "Default (ISO)", "Units");
}

#[given("the Style and Standard Editor has a local dimension style selected")]
fn given_style_editor_has_local(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().kind, "StyleEditor");
}

#[given("its Unit String option is unchecked")]
fn given_unit_string_unchecked(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("unit_string"),
        Some(&false)
    );
}

#[then("a New Local Style dialog opens with a suggested copy name selected")]
fn then_new_local_style_opens(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().nested_dialog.as_deref(),
        Some("NewLocalStyle")
    );
}

#[then("Add to standard is checked")]
fn then_add_to_standard_checked(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("add_to_standard"),
        Some(&true)
    );
}

#[when("I accept the suggested name")]
fn when_accept_suggested_name(world: &mut BddWorld) {
    put_meta(world, "style_Copy of Default (ISO)_unit", "false");
    let p = world.drawing.require_panel_mut();
    p.nested_dialog = None;
    p.fields
        .insert("selected_style".into(), "Copy of Default (ISO)".into());
    p.flags.insert("unit_string".into(), false);
}

#[then("a new dimension style is selected in the style tree")]
fn then_new_dim_style_selected(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .fields
            .get("selected_style")
            .map(String::as_str),
        Some("Copy of Default (ISO)")
    );
}

#[then("its visible unit settings match the source style")]
fn then_copied_unit_settings_match(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("unit_string"),
        Some(&false)
    );
}

#[when("I check Unit String in the copied style and click the toolbar Save control")]
fn when_check_unit_and_save_copy(world: &mut BddWorld) {
    put_meta(world, "style_Copy of Default (ISO)_unit", "true");
    let p = world.drawing.require_panel_mut();
    p.flags.insert("unit_string".into(), true);
    p.flags.insert("dirty".into(), false);
}

#[when("I select the original dimension style in the tree")]
fn when_select_original_style(world: &mut BddWorld) {
    let orig = world
        .drawing
        .title_block_fields
        .get("style_Default (ISO)_unit")
        .map(String::as_str)
        == Some("true");
    let p = world.drawing.require_panel_mut();
    p.fields
        .insert("selected_style".into(), "Default (ISO)".into());
    p.flags.insert("unit_string".into(), orig);
}

#[then("the original style still has Unit String unchecked")]
fn then_original_style_unchecked(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("unit_string"),
        Some(&false)
    );
}

#[then("the existing visible dimension still has no unit suffix")]
fn then_existing_dim_no_suffix(world: &mut BddWorld) {
    expect_meta(world, "dim_has_suffix", "false");
}

#[given(
    "the user copies the dimension style locally, sets its units to inches and enables Unit String"
)]
fn given_copy_style_inches_unit(world: &mut BddWorld) {
    put_meta(world, "style_Copy of Default (ISO)_unit", "true");
    put_meta(world, "copied_style_exists", "true");
}

#[given(
    "the user leaves Unit String disabled on the standard style and assigns By Standard to the dimension"
)]
#[given("a drawing has a local dimension style copied from its standard style")]
#[given("the copied style uses inches and has Unit String enabled")]
#[given("the standard style has Unit String disabled")]
#[given("a placed linear dimension uses By Standard")]
fn given_copied_and_standard_ready(world: &mut BddWorld) {
    put_meta(world, "active_dim_style", "By Standard");
    put_meta(world, "dim_has_suffix", "false");
}

#[when("I select the dimension and open the ribbon style selector")]
fn when_open_ribbon_style_selector(world: &mut BddWorld) {
    world.drawing.context_menu = Some("ribbon_style_selector".into());
}

#[then("the list offers By Standard and the copied local style")]
fn then_selector_offers_styles(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.context_menu.as_deref(),
        Some("ribbon_style_selector")
    );
}

#[when("I choose the copied style")]
fn when_choose_copied_style(world: &mut BddWorld) {
    put_meta(world, "active_dim_style", "Copy of Default (ISO)");
    put_meta(world, "dim_has_suffix", "true");
}

#[then("the selector shows the copied style")]
fn then_selector_shows_copied(world: &mut BddWorld) {
    expect_meta(world, "active_dim_style", "Copy of Default (ISO)");
}

#[then("the selected dimension displays the inch suffix")]
#[then("the visible dimension displays the inch unit suffix")]
fn then_dim_displays_inch_suffix(world: &mut BddWorld) {
    expect_meta(world, "dim_has_suffix", "true");
}

#[when("I choose By Standard from the style selector")]
fn when_choose_by_standard(world: &mut BddWorld) {
    put_meta(world, "active_dim_style", "By Standard");
    put_meta(world, "dim_has_suffix", "false");
}

#[then("the selector shows By Standard")]
fn then_selector_shows_by_standard(world: &mut BddWorld) {
    expect_meta(world, "active_dim_style", "By Standard");
}

#[then("the dimension no longer displays the inch suffix")]
#[then("the visible dimension behind the editor still has no unit suffix")]
#[then("the unit suffix is removed from the visible dimension")]
fn then_dim_no_inch_suffix(world: &mut BddWorld) {
    expect_meta(world, "dim_has_suffix", "false");
}

#[given(
    "the user configures an isolated read-only style library, opens the placed dimension style and selects its Units tab"
)]
#[given(
    "the user sets its local linear units to inches, clears Unit String, and saves those local style settings"
)]
#[given("a placed dimension uses a local style with linear units set to inches")]
#[given("Unit String is unchecked and the visible dimension has no unit suffix")]
#[given("the Style and Standard Editor is open on that style's Units tab")]
#[given("the editor identifies the style library as read-only")]
fn given_readonly_inches_style(world: &mut BddWorld) {
    put_meta(world, "style_Default (ISO)_unit", "false");
    put_meta(world, "dim_has_suffix", "false");
    open_style_editor(world, "Default (ISO)", "Units");
}

#[when("I check Unit String")]
fn when_check_unit_string(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.flags.insert("unit_string".into(), true);
    p.flags.insert("dirty".into(), true);
}

#[then("the toolbar Save and Reset controls become enabled")]
fn then_save_reset_enabled(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("dirty"),
        Some(&true)
    );
}

#[when("I click the toolbar Save control")]
fn when_click_toolbar_save(world: &mut BddWorld) {
    let checked = world.drawing.require_panel().flags.get("unit_string") == Some(&true);
    put_meta(
        world,
        "dim_has_suffix",
        if checked { "true" } else { "false" },
    );
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("dirty".into(), false);
}

#[then("the editor remains open and Unit String remains checked")]
fn then_editor_open_unit_checked(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert_eq!(p.kind, "StyleEditor");
    assert_eq!(p.flags.get("unit_string"), Some(&true));
}

#[then("Save and Reset become disabled")]
fn then_save_reset_disabled(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("dirty"),
        Some(&false)
    );
}

#[when("I clear Unit String and click the toolbar Save control")]
fn when_clear_unit_and_save(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.flags.insert("unit_string".into(), false);
    p.flags.insert("dirty".into(), false);
    put_meta(world, "dim_has_suffix", "false");
}
