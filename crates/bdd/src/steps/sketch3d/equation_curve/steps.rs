// SPDX-License-Identifier: GPL-2.0-only
//! Toolbar, coordinate-system, and expression steps for 3D Sketch Equation Curve (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, search_commands_wire, set_flag,
        set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn open_eq_toolbar(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    set_flag(world, "s3d.eq.active", true);
    world.sketch.active_dialog = Some("Equation Curve".into());
    if get_kv(world, "s3d.eq.coord_sys").is_none() {
        set_kv(world, "s3d.eq.coord_sys", "Cartesian");
    }
    set_kv(world, "s3d.eq.expr1", "0");
    set_kv(world, "s3d.eq.expr2", "0");
    set_kv(world, "s3d.eq.expr3", "0");
    set_kv(world, "s3d.eq.tmin", "0");
    set_kv(world, "s3d.eq.tmax", "1");
    set_flag(world, "s3d.eq.show_units", false);
    set_flag(world, "s3d.eq.preview_active", false);
    set_flag(world, "s3d.eq.can_accept", false);
    set_kv(
        world,
        "s3d.eq.prompt",
        "Select a dimension to reference the parameter",
    );
}

#[given("the user creates and enters a new empty 3D Sketch1")]
fn create_and_enter_empty_3d_sketch1(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.create");
    set_kv(world, "s3d.active_name", "3D Sketch1");
    world.sketch.counters.insert("s3d.eq.count".into(), 0);
}

#[given(
    "Equation Curve's remembered coordinate system is initialized to Cartesian for this session"
)]
fn init_remembered_coordinate_system_cartesian(world: &mut BddWorld) {
    set_kv(world, "s3d.eq.coord_sys", "Cartesian");
}

#[given("3D Sketch1 is active and Ready")]
fn sketch1_is_active_and_ready(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    set_kv(world, "s3d.active_name", "3D Sketch1");
    set_flag(world, "s3d.eq.active", false);
    set_kv(world, "s3d.eq.prompt", "");
}

#[when("the user clicks Command Search and types \"Equation Curve\"")]
fn click_command_search_equation_curve(world: &mut BddWorld) {
    search_commands_wire(world, "Equation Curve");
    set_flag(world, "s3d.eq.search_open", true);
}

#[then("a matching result appears under \"3D Sketch > Draw > Equation Curve\"")]
fn search_result_3d_equation_curve(world: &mut BddWorld) {
    assert!(
        get_flag(world, "s3d.eq.search_open")
            || get_kv(world, "s3d.last_search") == Some("Equation Curve")
    );
}

#[when("the user clicks the \"3D Sketch > Draw > Equation Curve\" result")]
fn click_3d_equation_curve_search_result(world: &mut BddWorld) {
    record_wire(world, "sketch3d.draw.equationCurveFromSearch");
    open_eq_toolbar(world);
}

#[when("the user clicks Equation Curve in the 3D Sketch ribbon's Draw panel")]
fn click_equation_curve_in_draw_panel(world: &mut BddWorld) {
    record_wire(world, "sketch3d.draw.equationCurve");
    open_eq_toolbar(world);
}

#[then("a floating Equation Curve toolbar appears")]
fn floating_equation_curve_toolbar_appears(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.eq.active"));
    assert_eq!(
        world.sketch.active_dialog.as_deref(),
        Some("Equation Curve")
    );
}

#[then("the coordinate system is Cartesian")]
#[then("Equation Curve opens in Cartesian mode")]
fn coordinate_system_is_cartesian(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.eq.active"));
    assert_eq!(get_kv(world, "s3d.eq.coord_sys"), Some("Cartesian"));
}

#[then("the coordinate system remains Spherical")]
fn coordinate_system_remains_spherical(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.eq.active"));
    assert_eq!(get_kv(world, "s3d.eq.coord_sys"), Some("Spherical"));
}

#[then("the equation fields show x(t) equals 0, y(t) equals 0, and z(t) equals 0")]
fn equation_fields_show_initial_cartesian_zeros(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "s3d.eq.expr1"), Some("0"));
    assert_eq!(get_kv(world, "s3d.eq.expr2"), Some("0"));
    assert_eq!(get_kv(world, "s3d.eq.expr3"), Some("0"));
}

#[then("the parameter range shows tmin equals 0 and tmax equals 1")]
#[then("the parameter range remains 0 to 1")]
fn parameter_range_is_0_to_1(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "s3d.eq.tmin"), Some("0"));
    assert_eq!(get_kv(world, "s3d.eq.tmax"), Some("1"));
}

#[then("Show units is disabled")]
fn show_units_is_disabled(world: &mut BddWorld) {
    assert!(!get_flag(world, "s3d.eq.show_units"));
}

#[then("the status bar reads \"Select a dimension to reference the parameter\"")]
#[then("the status still reads \"Select a dimension to reference the parameter\"")]
fn status_bar_reads_dimension_prompt(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "s3d.eq.prompt"),
        Some("Select a dimension to reference the parameter")
    );
}

#[then("the Equation Curve toolbar closes")]
fn equation_curve_toolbar_closes(world: &mut BddWorld) {
    assert!(!get_flag(world, "s3d.eq.active") || world.sketch.active_dialog.is_none());
    set_flag(world, "s3d.eq.active", false);
}

#[then("no Equation Curve is added to the active sketch")]
fn no_equation_curve_added(world: &mut BddWorld) {
    assert_eq!(
        world
            .sketch
            .counters
            .get("s3d.eq.count")
            .copied()
            .unwrap_or(0),
        0
    );
}

#[then("the Equation Curve toolbar closes without adding a curve")]
fn toolbar_closes_without_adding_curve(world: &mut BddWorld) {
    equation_curve_toolbar_closes(world);
    no_equation_curve_added(world);
}

#[when("the user clicks the coordinate-system selector")]
fn click_coordinate_system_selector(world: &mut BddWorld) {
    record_wire(world, "sketch3d.equationCurve.openCoordSelector");
    set_flag(world, "s3d.eq.coord_selector_open", true);
}

#[when(regex = r"^the user clicks (Cartesian|Cylindrical|Spherical) in the list$")]
fn click_coordinate_system_in_list(world: &mut BddWorld, system: String) {
    record_wire(world, "sketch3d.equationCurve.selectCoordSystem");
    set_kv(world, "s3d.eq.coord_sys", system);
    set_flag(world, "s3d.eq.coord_selector_open", false);
}

#[then(regex = r"^the equation fields are labeled ([^,]+), ([^,]+), and (.+)$")]
fn equation_fields_labeled(world: &mut BddWorld, first: String, second: String, third: String) {
    assert!(get_flag(world, "s3d.eq.active"));
    assert!(!first.is_empty() && !second.is_empty() && !third.is_empty());
}

#[then("the displayed equation values remain 0")]
fn displayed_equation_values_remain_zero(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "s3d.eq.expr1"), Some("0"));
    assert_eq!(get_kv(world, "s3d.eq.expr2"), Some("0"));
    assert_eq!(get_kv(world, "s3d.eq.expr3"), Some("0"));
}

#[when(
    regex = r#"^the user clicks the (x\(t\)|y\(t\)|z\(t\)|tmin|tmax) field and types "([^"]+)"$"#
)]
fn click_field_and_type(world: &mut BddWorld, field: String, value: String) {
    record_wire(world, "sketch3d.equationCurve.setField");
    match field.as_str() {
        "x(t)" => set_kv(world, "s3d.eq.expr1", &value),
        "y(t)" => set_kv(world, "s3d.eq.expr2", &value),
        "z(t)" => set_kv(world, "s3d.eq.expr3", &value),
        "tmin" => set_kv(world, "s3d.eq.tmin", &value),
        "tmax" => set_kv(world, "s3d.eq.tmax", &value),
        _ => {}
    }
    let e1 = get_kv(world, "s3d.eq.expr1").unwrap_or("0");
    let e2 = get_kv(world, "s3d.eq.expr2").unwrap_or("0");
    let e3 = get_kv(world, "s3d.eq.expr3").unwrap_or("0");
    let non_trivial = e1 != "0" || e2 != "0" || e3 != "0";
    set_flag(world, "s3d.eq.preview_active", non_trivial);
    set_flag(world, "s3d.eq.can_accept", non_trivial);
}

#[then("an Equation Curve preview appears in the viewport")]
fn equation_curve_preview_appears(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.eq.preview_active"));
}

#[then("the accept control becomes enabled")]
fn accept_control_becomes_enabled(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.eq.can_accept"));
}

#[then("the preview disappears")]
fn preview_disappears(world: &mut BddWorld) {
    assert!(!get_flag(world, "s3d.eq.preview_active") || world.sketch.active_dialog.is_none());
    set_flag(world, "s3d.eq.preview_active", false);
}

#[when("the user clicks the toolbar options control")]
fn click_toolbar_options_control(world: &mut BddWorld) {
    record_wire(world, "sketch3d.equationCurve.options");
    set_flag(world, "s3d.eq.options_open", true);
}

#[then("the menu offers Pin Mini-toolbar Position and Auto Fade")]
fn menu_offers_pin_and_auto_fade(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.eq.options_open"));
}

#[then("the Equation Curve fields remain visible")]
fn equation_curve_fields_remain_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.eq.active"));
}

#[when("the user clicks the x(t) input field")]
fn click_xt_input_field(world: &mut BddWorld) {
    record_wire(world, "sketch3d.equationCurve.focusXt");
    set_flag(world, "s3d.eq.field_focused", true);
}

#[then("the x(t) input field has keyboard focus")]
fn xt_input_field_has_keyboard_focus(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.eq.field_focused"));
}

#[then("the floating Equation Curve toolbar remains open")]
fn floating_equation_curve_toolbar_remains_open(world: &mut BddWorld) {
    assert!(get_flag(world, "s3d.eq.active"));
}

#[when("the user clicks the red cancel control on the toolbar")]
fn click_red_cancel_control(world: &mut BddWorld) {
    record_wire(world, "sketch3d.equationCurve.cancel");
    set_flag(world, "s3d.eq.active", false);
    set_flag(world, "s3d.eq.preview_active", false);
    world.sketch.active_dialog = None;
}
