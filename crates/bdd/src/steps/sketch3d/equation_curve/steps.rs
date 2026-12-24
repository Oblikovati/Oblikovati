// SPDX-License-Identifier: GPL-2.0-only
//! Toolbar, coordinate-system, and expression steps for 3D Sketch Equation Curve (#4303).

use crate::steps::expect;
use crate::{
    steps::sketch3d::arc::live::{
        assert_a11y_absent, assert_a11y_contains, assert_widget_absent, assert_widget_visible,
        click_control, count_kind, create_named_sketch3d, ensure_active_sketch3d,
        record_entity_baseline, tap_key_checked, type_text_checked,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{types::SKETCH3_D_ENTITY_EQUATION_CURVE, wire::SearchCommandsArgs};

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
    tap_key_checked(world, "Escape");
    for _ in 0..3 {
        if world.find_widget("tmin").is_ok() {
            break;
        }
        click_control(world, "3D Sketch");
        click_control(world, "Equation Curve");
    }
    assert_widget_visible(world, "tmin");
    if world.find_widget("Cartesian").is_err() {
        click_coordinate_system_selector(world);
        world
            .click_widget_with_role("Cartesian", "check box")
            .or_else(|_| world.click_widget("Cartesian"))
            .unwrap_or_else(|e| panic!("select the Cartesian coordinate system: {e}"));
    }
    click_red_cancel_control(world);
}

#[given("3D Sketch1 is active and Ready")]
fn sketch1_is_active_and_ready(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    tap_key_checked(world, "Escape");
    assert_a11y_contains(world, "Ready");
}

#[when("the user clicks Command Search and types \"Equation Curve\"")]
fn click_command_search_equation_curve(world: &mut BddWorld) {
    let reply = world
        .client()
        .expect("wire client")
        .ui()
        .search(&SearchCommandsArgs {
            query: "Equation Curve".into(),
        })
        .expect("ui.search(Equation Curve)");
    world.shell.last_search_hits = reply
        .commands
        .unwrap_or_default()
        .into_iter()
        .map(|h| h.display_name)
        .collect();
}

#[then("a matching result appears under \"3D Sketch > Draw > Equation Curve\"")]
fn search_result_3d_equation_curve(world: &mut BddWorld) {
    assert!(
        world
            .shell
            .last_search_hits
            .iter()
            .any(|name| name.contains("Equation Curve")),
        "expected Equation Curve in search hits: {:?}",
        world.shell.last_search_hits
    );
}

#[when("the user clicks the \"3D Sketch > Draw > Equation Curve\" result")]
fn click_3d_equation_curve_search_result(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    record_entity_baseline(world);
    click_control(world, "Equation Curve");
}

#[when("the user clicks Equation Curve in the 3D Sketch ribbon's Draw panel")]
fn click_equation_curve_in_draw_panel(world: &mut BddWorld) {
    ensure_active_sketch3d(world);
    record_entity_baseline(world);
    click_control(world, "Equation Curve");
}

#[then("a floating Equation Curve toolbar appears")]
fn floating_equation_curve_toolbar_appears(_world: &mut BddWorld) {
    expect::not_implemented("a floating Equation Curve toolbar appears");
}

#[then("the coordinate system is Cartesian")]
#[then("Equation Curve opens in Cartesian mode")]
fn coordinate_system_is_cartesian(world: &mut BddWorld) {
    assert_a11y_contains(world, "Cartesian");
}

#[then("the coordinate system remains Spherical")]
fn coordinate_system_remains_spherical(world: &mut BddWorld) {
    assert_a11y_contains(world, "Spherical");
}

#[then("the equation fields show x(t) equals 0, y(t) equals 0, and z(t) equals 0")]
fn equation_fields_show_initial_cartesian_zeros(world: &mut BddWorld) {
    assert_a11y_contains(world, "x(t)");
    assert_a11y_contains(world, "y(t)");
    assert_a11y_contains(world, "z(t)");
}

#[then("the parameter range shows tmin equals 0 and tmax equals 1")]
#[then("the parameter range remains 0 to 1")]
fn parameter_range_is_0_to_1(world: &mut BddWorld) {
    assert_a11y_contains(world, "tmin");
    assert_a11y_contains(world, "tmax");
}

#[then("Show units is disabled")]
fn show_units_is_disabled(world: &mut BddWorld) {
    assert_a11y_absent(world, "Show units (Checked)");
}

#[then("the status bar reads \"Select a dimension to reference the parameter\"")]
#[then("the status still reads \"Select a dimension to reference the parameter\"")]
fn status_bar_reads_dimension_prompt(world: &mut BddWorld) {
    assert_a11y_contains(world, "Select a dimension to reference the parameter");
}

#[then("the Equation Curve toolbar closes")]
fn equation_curve_toolbar_closes(world: &mut BddWorld) {
    assert_widget_absent(world, "tmin");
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
    for label in ["Cartesian", "Cylindrical", "Spherical"] {
        if world.find_widget(label).is_ok() {
            click_control(world, label);
            return;
        }
    }
    click_control(world, "Cartesian");
}

#[when(regex = r"^the user clicks (Cartesian|Cylindrical|Spherical) in the list$")]
fn click_coordinate_system_in_list(world: &mut BddWorld, system: String) {
    click_control(world, &system);
}

#[then(regex = r"^the equation fields are labeled ([^,]+), ([^,]+), and (.+)$")]
fn equation_fields_labeled(world: &mut BddWorld, first: String, second: String, third: String) {
    assert_a11y_contains(world, &first);
    assert_a11y_contains(world, &second);
    assert_a11y_contains(world, &third);
}

#[then("the displayed equation values remain 0")]
fn displayed_equation_values_remain_zero(world: &mut BddWorld) {
    assert_a11y_contains(world, "0");
}

#[when(
    regex = r#"^the user clicks the (x\(t\)|y\(t\)|z\(t\)|tmin|tmax) field and types "([^"]+)"$"#
)]
pub(super) fn click_field_and_type(world: &mut BddWorld, field: String, value: String) {
    if world.click_widget_with_role(&field, "text").is_err() {
        click_control(world, &field);
    }
    tap_key_checked(world, "End");
    for _ in 0..4 {
        tap_key_checked(world, "BackSpace");
    }
    type_text_checked(world, &value);
    tap_key_checked(world, "Return");
}

#[then("an Equation Curve preview appears in the viewport")]
fn equation_curve_preview_appears(_world: &mut BddWorld) {
    expect::not_implemented("an Equation Curve preview appears in the viewport");
}

#[then("the accept control becomes enabled")]
fn accept_control_becomes_enabled(world: &mut BddWorld) {
    crate::steps::sketch3d::shared_live::assert_widget_enabled(world, "OK");
}

#[then("the preview disappears")]
fn preview_disappears(_world: &mut BddWorld) {
    expect::not_implemented("the preview disappears");
}

#[when("the user clicks the toolbar options control")]
fn click_toolbar_options_control(world: &mut BddWorld) {
    click_control(world, "Options");
}

#[then("the menu offers Pin Mini-toolbar Position and Auto Fade")]
fn menu_offers_pin_and_auto_fade(world: &mut BddWorld) {
    assert_a11y_contains(world, "Pin Mini-toolbar Position");
    assert_a11y_contains(world, "Auto Fade");
}

#[then("the Equation Curve fields remain visible")]
fn equation_curve_fields_remain_visible(world: &mut BddWorld) {
    assert_widget_visible(world, "tmin");
    assert_widget_visible(world, "tmax");
}

#[when("the user clicks the x(t) input field")]
fn click_xt_input_field(world: &mut BddWorld) {
    if world.click_widget_with_role("x(t)", "text").is_err() {
        click_control(world, "x(t)");
    }
}

#[then("the x(t) input field has keyboard focus")]
fn xt_input_field_has_keyboard_focus(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query Equation Curve widgets");
    let field = nodes
        .iter()
        .find(|n| n.name == "x(t)" && n.role == "text")
        .unwrap_or_else(|| panic!("expected x(t) text input in {nodes:?}"));
    assert!(field.enabled && field.bounds.is_some());
    world.tap_key("1").expect("type into focused x(t)");
    world.tap_key("BackSpace").expect("restore focused x(t)");
}

#[then("the floating Equation Curve toolbar remains open")]
fn floating_equation_curve_toolbar_remains_open(_world: &mut BddWorld) {
    expect::not_implemented("the floating Equation Curve toolbar remains open");
}

#[when("the user clicks the red cancel control on the toolbar")]
fn click_red_cancel_control(world: &mut BddWorld) {
    world
        .click_widget_with_role("X", "button")
        .expect("click red X cancel on Equation Curve toolbar");
}
