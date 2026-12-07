// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for 3D Sketch -> Equation Curve (`sketch3d/equation-curve`).
#[path = "helpers.rs"]
mod helpers;
#[path = "selection.rs"]
mod selection;

use super::*;
use cucumber::{given, then, when};
use helpers::*;
use oblikovati_gui::GuiSpatialSketchAction;
use oblikovati_model::spatial_sketch::SpatialEquationCoordinateSystem;

#[given("the user creates and enters a new empty 3D Sketch1")]
fn create_and_enter_empty_3d_sketch1(world: &mut ApplicationWorld) {
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.name(), Some("3D Sketch1"));
    assert!(sketch.points().is_empty() && sketch.equation_curves().is_empty());
}

#[given(
    "Equation Curve's remembered coordinate system is initialized to Cartesian for this session"
)]
fn init_remembered_coordinate_system_cartesian(world: &mut ApplicationWorld) {
    dispatch_spatial(
        world,
        GuiSpatialSketchAction::SetEquationCurveCoordinateSystem(
            SpatialEquationCoordinateSystem::Cartesian,
        ),
    );
}

#[given("3D Sketch1 is active and Ready")]
fn sketch1_is_active_and_ready(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let sketch = active_spatial_sketch(world);
    assert_eq!(sketch.name(), Some("3D Sketch1"));
    let st = spatial_state(world);
    assert!(
        !st.equation_curve.active && st.status_prompt.is_none(),
        "expected Ready state in 3D Sketch1, saw {st:?}"
    );
}

#[when("the user clicks Command Search and types \"Equation Curve\"")]
fn click_command_search_equation_curve(world: &mut ApplicationWorld) {
    open_command_search_and_type(world, "Equation Curve");
}

#[then("a matching result appears under \"3D Sketch > Draw > Equation Curve\"")]
fn search_result_3d_equation_curve(world: &mut ApplicationWorld) {
    assert!(
        world
            .frame
            .runs
            .iter()
            .any(|run| run.text.contains("3DSketch>Draw>EquationCurve")),
        "expected 3D Sketch > Draw > Equation Curve in {:?}",
        world.frame.runs
    );
}

#[then("another result appears under \"Sketch > Create > Line > Equation Curve\"")]
fn search_result_2d_equation_curve(world: &mut ApplicationWorld) {
    assert!(
        world.frame.runs.iter().any(|run| {
            !run.text.contains("3DSketch>Draw>EquationCurve")
                && run.text.contains("Sketch>Create>Line>EquationCurve")
        }),
        "expected Sketch > Create > Line > Equation Curve in {:?}",
        world.frame.runs
    );
}

#[when("the user clicks the \"3D Sketch > Draw > Equation Curve\" result")]
fn click_3d_equation_curve_search_result(world: &mut ApplicationWorld) {
    let target = world
        .frame
        .runs
        .iter()
        .find(|run| run.text.contains("3DSketch>Draw>EquationCurve"))
        .map(|run| diagnostics::pointer_pixels(run.center()))
        .expect("expected 3D Sketch > Draw > Equation Curve search result");
    wayland_click(world, target);
}

#[when("the user clicks Equation Curve in the 3D Sketch ribbon's Draw panel")]
fn click_equation_curve_in_draw_panel(world: &mut ApplicationWorld) {
    click_ribbon_equation_curve(world);
}

#[then("a floating Equation Curve toolbar appears")]
fn floating_equation_curve_toolbar_appears(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry(EQ_WINDOW).is_some(),
        "expected floating Equation Curve toolbar window"
    );
    assert!(spatial_state(world).equation_curve.active);
}

#[then("the coordinate system is Cartesian")]
#[then("Equation Curve opens in Cartesian mode")]
fn coordinate_system_is_cartesian(world: &mut ApplicationWorld) {
    let eq = spatial_state(world).equation_curve;
    assert!(eq.active, "expected Equation Curve toolbar active");
    assert_eq!(eq.coordinate_system, SpatialEquationCoordinateSystem::Cartesian);
    assert!(world.window_text(EQ_WINDOW).contains("Cartesian"));
}

#[then("the coordinate system remains Spherical")]
fn coordinate_system_remains_spherical(world: &mut ApplicationWorld) {
    let eq = spatial_state(world).equation_curve;
    assert!(eq.active, "expected Equation Curve toolbar active");
    assert_eq!(eq.coordinate_system, SpatialEquationCoordinateSystem::Spherical);
    assert!(world.window_text(EQ_WINDOW).contains("Spherical"));
}

#[then("the equation fields show x(t) equals 0, y(t) equals 0, and z(t) equals 0")]
fn equation_fields_show_initial_cartesian_zeros(world: &mut ApplicationWorld) {
    let eq = spatial_state(world).equation_curve;
    assert_eq!((eq.expr_1.as_str(), eq.expr_2.as_str(), eq.expr_3.as_str()), ("0", "0", "0"));
    let text = world.window_text(EQ_WINDOW);
    for label in ["x(t)", "y(t)", "z(t)"] {
        assert!(text.contains(label), "expected {label} in {text:?}");
    }
}

#[then("the parameter range shows tmin equals 0 and tmax equals 1")]
#[then("the parameter range remains 0 to 1")]
fn parameter_range_is_0_to_1(world: &mut ApplicationWorld) {
    let eq = spatial_state(world).equation_curve;
    assert_eq!((eq.t_min_text.as_str(), eq.t_max_text.as_str()), ("0", "1"));
    let text = world.window_text(EQ_WINDOW);
    assert!(text.contains("tmin") && text.contains("tmax"));
}

#[then("Show units is disabled")]
fn show_units_is_disabled(world: &mut ApplicationWorld) {
    let eq = spatial_state(world).equation_curve;
    assert!(!eq.show_units_enabled, "expected Show units disabled");
    let text = world.window_text(EQ_WINDOW);
    assert!(text.contains("Showunits") || text.contains("Show units"));
}

#[then("the status bar reads \"Select a dimension to reference the parameter\"")]
#[then("the status still reads \"Select a dimension to reference the parameter\"")]
fn status_bar_reads_dimension_prompt(world: &mut ApplicationWorld) {
    assert_eq!(
        spatial_state(world).status_prompt.as_deref(),
        Some("Select a dimension to reference the parameter")
    );
}

#[then("the Equation Curve toolbar closes")]
fn equation_curve_toolbar_closes(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    assert!(
        !spatial_state(world).equation_curve.active,
        "expected Equation Curve command closed"
    );
    assert!(
        diagnostics::window_geometry(EQ_WINDOW).is_none(),
        "expected Equation Curve toolbar window closed"
    );
}

#[then("no Equation Curve is added to the active sketch")]
fn no_equation_curve_added(world: &mut ApplicationWorld) {
    assert!(
        active_spatial_sketch(world).equation_curves().is_empty(),
        "expected no Equation Curve added to active 3D sketch"
    );
}

#[then("the Equation Curve toolbar closes without adding a curve")]
fn toolbar_closes_without_adding_curve(world: &mut ApplicationWorld) {
    equation_curve_toolbar_closes(world);
    no_equation_curve_added(world);
}

#[when("the user clicks the coordinate-system selector")]
fn click_coordinate_system_selector(world: &mut ApplicationWorld) {
    let label = spatial_state(world).equation_curve.coordinate_system.label();
    let target = diagnostics::pointer_pixels(world.run_in_window(EQ_WINDOW, label).center());
    wayland_click(world, target);
}

#[when(regex = r"^the user clicks (Cartesian|Cylindrical|Spherical) in the list$")]
fn click_coordinate_system_in_list(world: &mut ApplicationWorld, system: String) {
    world.pump(Vec::new());
    let target = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| run.text == system)
        .map(|run| diagnostics::pointer_pixels(run.center()))
        .unwrap_or_else(|| panic!("expected {system:?} in coordinate-system popup"));
    wayland_click(world, target);
}

#[then(regex = r"^the equation fields are labeled ([^,]+), ([^,]+), and (.+)$")]
fn equation_fields_labeled(
    world: &mut ApplicationWorld,
    first: String,
    second: String,
    third: String,
) {
    let eq = spatial_state(world).equation_curve;
    let labels = eq.coordinate_system.field_labels();
    assert_eq!(labels, [first.as_str(), second.as_str(), third.as_str()]);
    let text = world.window_text(EQ_WINDOW);
    for expected in [first, second, third] {
        assert!(
            text.contains(&expected),
            "expected field label {expected:?} in toolbar text {text:?}"
        );
    }
}

#[then("the displayed equation values remain 0")]
fn displayed_equation_values_remain_zero(world: &mut ApplicationWorld) {
    let eq = spatial_state(world).equation_curve;
    assert_eq!((eq.expr_1.as_str(), eq.expr_2.as_str(), eq.expr_3.as_str()), ("0", "0", "0"));
}

#[when(regex = r#"^the user clicks the (x\(t\)|y\(t\)|z\(t\)|tmin|tmax) field and types "([^"]+)"$"#)]
fn click_field_and_type(world: &mut ApplicationWorld, field: String, value: String) {
    click_window_label_field(world, &field, 24.0);
    type_into_focused_field(world, &value, true);
}

#[then("an Equation Curve preview appears in the viewport")]
fn equation_curve_preview_appears(world: &mut ApplicationWorld) {
    let eq = spatial_state(world).equation_curve;
    assert!(eq.preview_active, "expected Equation Curve preview active");
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        overlay.axes.iter().any(|ax| is_preview_white(&ax.color)),
        "expected white preview segments in viewport overlay"
    );
}

#[then("the accept control becomes enabled")]
fn accept_control_becomes_enabled(world: &mut ApplicationWorld) {
    assert!(
        spatial_state(world).equation_curve.can_accept,
        "expected Equation Curve accept control enabled"
    );
}

#[then("the preview disappears")]
fn preview_disappears(world: &mut ApplicationWorld) {
    assert!(!spatial_state(world).equation_curve.preview_active);
    let overlay = world.app().owner.datum_overlay_for_test();
    assert!(
        !overlay.axes.iter().any(|ax| is_preview_white(&ax.color)),
        "expected Equation Curve preview segments cleared"
    );
}

#[when("the user clicks the toolbar options control")]
fn click_toolbar_options_control(world: &mut ApplicationWorld) {
    let target = diagnostics::pointer_pixels(world.run_in_window(EQ_WINDOW, "Options").center());
    wayland_click(world, target);
}

#[then("the menu offers Pin Mini-toolbar Position and Auto Fade")]
fn menu_offers_pin_and_auto_fade(world: &mut ApplicationWorld) {
    world.expect_text("Pin Mini-toolbar Position");
    world.expect_text("Auto Fade");
}

#[then("the Equation Curve fields remain visible")]
fn equation_curve_fields_remain_visible(world: &mut ApplicationWorld) {
    let text = world.window_text(EQ_WINDOW);
    assert!(text.contains("x(t)") && text.contains("y(t)") && text.contains("z(t)"));
}

#[when("the user clicks the x(t) input field")]
fn click_xt_input_field(world: &mut ApplicationWorld) {
    click_window_label_field(world, "x(t)", 24.0);
}

#[then("the x(t) input field has keyboard focus")]
fn xt_input_field_has_keyboard_focus(world: &mut ApplicationWorld) {
    assert!(
        spatial_state(world).equation_curve.field_focused,
        "expected x(t) input field to have keyboard focus"
    );
}

#[then("the floating Equation Curve toolbar remains open")]
fn floating_equation_curve_toolbar_remains_open(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    assert!(spatial_state(world).equation_curve.active);
    assert!(diagnostics::window_geometry(EQ_WINDOW).is_some());
}

#[when("the user clicks the red cancel control on the toolbar")]
fn click_red_cancel_control(world: &mut ApplicationWorld) {
    let target = diagnostics::pointer_pixels(world.run_in_window(EQ_WINDOW, "X").center());
    wayland_click(world, target);
}
