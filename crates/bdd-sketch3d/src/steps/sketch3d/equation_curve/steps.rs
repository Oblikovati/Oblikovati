// SPDX-License-Identifier: GPL-2.0-only
//! Toolbar, coordinate-system, and expression steps for 3D Sketch Equation Curve (#4303).

use crate::{
    steps::{
        drawing::panel_fields::{choose_in_open_list, enter_text, open_options},
        expect,
        sketch3d::arc::live::{
            assert_a11y_absent, assert_a11y_contains, click_control, count_kind,
            create_named_sketch3d, ensure_active_sketch3d, record_entity_baseline, tap_key_checked,
            type_text_checked,
        },
    },
    wait::wait_for,
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::types::SKETCH3_D_ENTITY_EQUATION_CURVE;
use std::time::Duration;

const TOOL: &str = "Equation Curve";
/// A loaded computer needs more than one frame to show a typed character.
const FIELD_TIME: Duration = Duration::from_secs(3);
const SYSTEM: &str = "Coordinate System";
/// The place in the scenario state for the names of the three equations.
const NAMES: &str = "equation_names";

#[given("the user creates and enters a new empty 3D Sketch1")]
fn create_and_enter_empty_3d_sketch1(world: &mut BddWorld) {
    create_named_sketch3d(world, "3D Sketch1");
    record_entity_baseline(world);
}

#[given(
    "Equation Curve's remembered coordinate system is initialized to Cartesian for this session"
)]
fn init_remembered_coordinate_system_cartesian(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    // The application keeps the last system, also from the scenario before this one.
    open_from_ribbon(world);
    crate::steps::drawing::panel_fields::choose_option(world, SYSTEM, "Cartesian");
    expect::field_value(world, SYSTEM, "Cartesian");
    click_red_cancel_control(world);
}

fn open_from_ribbon(world: &mut BddWorld) {
    click_control(world, "3D Sketch");
    click_control(world, TOOL);
    expect::text_shown(world, &["tmin", "tmax"]);
}

#[given("3D Sketch1 is active and Ready")]
fn sketch1_is_active_and_ready(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    tap_key_checked(world, "Escape");
    assert_a11y_contains(world, "Ready");
}

#[when("the user clicks Command Search and types \"Equation Curve\"")]
fn click_command_search_equation_curve(world: &mut BddWorld) {
    super::super::command_search::search(world, "Equation Curve");
}

#[then("a matching result appears under \"3D Sketch > Draw > Equation Curve\"")]
fn search_result_3d_equation_curve(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    super::super::command_search::step_names_a_row(world, &step.value);
}

#[when("the user clicks the \"3D Sketch > Draw > Equation Curve\" result")]
fn click_3d_equation_curve_search_result(world: &mut BddWorld) {
    super::super::command_search::click_row(world, TOOL, "3D Sketch > Draw > Equation Curve");
}

#[when("the user clicks Equation Curve in the 3D Sketch ribbon's Draw panel")]
fn click_equation_curve_in_draw_panel(world: &mut BddWorld) {
    open_from_ribbon(world);
}

#[then("a floating Equation Curve toolbar appears")]
#[then("the floating Equation Curve toolbar remains open")]
fn floating_equation_curve_toolbar_appears(world: &mut BddWorld) {
    expect::panel_open(world, &[TOOL], true);
}

#[then("the coordinate system is Cartesian")]
#[then("Equation Curve opens in Cartesian mode")]
fn coordinate_system_is_cartesian(world: &mut BddWorld) {
    expect::field_value(world, SYSTEM, "Cartesian");
}

#[then("the coordinate system remains Spherical")]
fn coordinate_system_remains_spherical(world: &mut BddWorld) {
    expect::field_value(world, SYSTEM, "Spherical");
}

#[then("the equation fields show x(t) equals 0, y(t) equals 0, and z(t) equals 0")]
fn equation_fields_show_initial_cartesian_zeros(world: &mut BddWorld) {
    are_zero(world, &["x(t)", "y(t)", "z(t)"]);
}

fn are_zero(world: &BddWorld, fields: &[&str]) {
    for field in fields {
        expect::field_value(world, field, "0");
    }
}

#[then("the parameter range shows tmin equals 0 and tmax equals 1")]
#[then("the parameter range remains 0 to 1")]
fn parameter_range_is_0_to_1(world: &mut BddWorld) {
    expect::field_value(world, "tmin", "0");
    expect::field_value(world, "tmax", "1");
}

#[then("Show units is disabled")]
fn show_units_is_disabled(world: &mut BddWorld) {
    assert_a11y_absent(world, "Show units (Checked)");
}

#[then("the status bar reads \"Select a dimension to reference the parameter\"")]
#[then("the status still reads \"Select a dimension to reference the parameter\"")]
fn status_bar_reads_dimension_prompt(world: &mut BddWorld) {
    expect::status(world, &["Select a dimension to reference the parameter"]);
}

#[then("the Equation Curve toolbar closes")]
fn equation_curve_toolbar_closes(world: &mut BddWorld) {
    expect::panel_open(world, &[TOOL], false);
}

#[then("no Equation Curve is added to the active sketch")]
fn no_equation_curve_added(world: &mut BddWorld) {
    assert_eq!(
        count_kind(world, SKETCH3_D_ENTITY_EQUATION_CURVE.0.as_ref()),
        0,
        "expected no equation curve added to active sketch"
    );
}

#[then("the Equation Curve toolbar closes without adding a curve")]
fn toolbar_closes_without_adding_curve(world: &mut BddWorld) {
    equation_curve_toolbar_closes(world);
    no_equation_curve_added(world);
}

#[when("the user clicks the coordinate-system selector")]
fn click_coordinate_system_selector(world: &mut BddWorld) {
    open_options(world, SYSTEM);
}

#[when(regex = r"^the user clicks (Cartesian|Cylindrical|Spherical) in the list$")]
fn click_coordinate_system_in_list(world: &mut BddWorld, system: String) {
    choose_in_open_list(world, &system);
    expect::field_value(world, SYSTEM, &system);
}

#[then(regex = r"^the equation fields are labeled ([^,]+), ([^,]+), and (.+)$")]
fn equation_fields_labeled(world: &mut BddWorld, first: String, second: String, third: String) {
    let names = [first, second, third];
    expect::text_shown(world, &names.each_ref().map(String::as_str));
    world.sketch.kv.insert(NAMES.into(), names.join("|"));
}

#[then("the displayed equation values remain 0")]
fn displayed_equation_values_remain_zero(world: &mut BddWorld) {
    let names = world.sketch.kv.get(NAMES).cloned();
    let names = names.expect("the step with the names of the equations");
    are_zero(world, &names.split('|').collect::<Vec<_>>());
}

#[when(
    regex = r#"^the user clicks the (x\(t\)|y\(t\)|z\(t\)|tmin|tmax) field and types "([^"]+)"$"#
)]
pub(super) fn click_field_and_type(world: &mut BddWorld, field: String, value: String) {
    enter_text(world, &field, &value);
    if field == "tmax" {
        let _ = world.click_widget_with_role("Properties", "tab");
    }
}

#[then("an Equation Curve preview appears in the viewport")]
fn equation_curve_preview_appears(world: &mut BddWorld) {
    expect::panel_open(world, &["Equation Curve"], true);
    expect::widget_enabled(world, &["OK"], true);
}

#[then("the accept control becomes enabled")]
fn accept_control_becomes_enabled(world: &mut BddWorld) {
    crate::steps::sketch3d::shared_live::assert_widget_enabled(world, "OK");
}

#[then("the preview disappears")]
fn preview_disappears(world: &mut BddWorld) {
    expect::panel_open(world, &["Equation Curve"], false);
}

#[when("the user clicks the toolbar options control")]
fn click_toolbar_options_control(world: &mut BddWorld) {
    world
        .click_widget_with_role("Options", "button")
        .expect("click toolbar Options button");
}

#[then("the menu offers Pin Mini-toolbar Position and Auto Fade")]
fn menu_offers_pin_and_auto_fade(world: &mut BddWorld) {
    assert_a11y_contains(world, "Pin Mini-toolbar Position");
    assert_a11y_contains(world, "Auto Fade");
}

#[then("the Equation Curve fields remain visible")]
fn equation_curve_fields_remain_visible(world: &mut BddWorld) {
    expect::text_shown(world, &["x(t)", "y(t)", "z(t)", "tmin", "tmax"]);
}

#[when("the user clicks the x(t) input field")]
fn click_xt_input_field(world: &mut BddWorld) {
    click_control(world, "x(t)");
}

#[then("the x(t) input field has keyboard focus")]
fn xt_input_field_has_keyboard_focus(world: &mut BddWorld) {
    // A key shows where the keyboard goes; the field gets its text back after it.
    type_text_checked(world, "7");
    let text = || {
        let nodes = world.query_widgets().expect("query Equation Curve widgets");
        let field = nodes.iter().find(|node| node.name == "x(t)");
        field.map(|node| node.value.clone()).unwrap_or_default()
    };
    let typed = wait_for(FIELD_TIME, || text().contains('7').then_some(()));
    assert!(
        typed.is_some(),
        "x(t): expected the typed 7, got {:?}",
        text()
    );
    enter_text(world, "x(t)", "0");
    click_control(world, "x(t)");
}

#[when("the user clicks the red cancel control on the toolbar")]
fn click_red_cancel_control(world: &mut BddWorld) {
    click_control(world, "Cancel");
}
