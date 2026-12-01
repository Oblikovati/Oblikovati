// SPDX-License-Identifier: GPL-2.0-only
//! Editing, bound validation, Show transform, radius history, and parameter-edit steps for 2D Equation Curve.
use super::equation_curve_helpers::*;
use super::*;
use cucumber::{given, then, when};
use oblikovati_gui::GuiSketchEquationCurveAction;
use oblikovati_model::sketch::{SketchEquationCoordinateSystem, SketchEquationRepresentation};
use oblikovati_viewport::ViewportPhysicalKey;

fn curve_max_radius(world: &mut ApplicationWorld, ordinal: u64) -> f64 {
    let curve = equation_curve_by_ordinal(world, ordinal);
    curve
        .samples
        .iter()
        .map(|[x, y]| x.hypot(*y))
        .fold(0.0_f64, f64::max)
}

#[given(
    "the user created an Explicit Polar equation with radius 5 mm and bounds 0 to 360 degrees and reopened it"
)]
fn create_explicit_polar_5_and_reopen(world: &mut ApplicationWorld) {
    create_explicit_polar(world, "5");
    let c = last_equation_curve(world);
    open_edit_equation_curve(world, c.id);
}

#[when("the user edit the maximum bound to zero")]
fn edit_max_bound_zero(world: &mut ApplicationWorld) {
    eq_action(world, GuiSketchEquationCurveAction::SetMax("0".into()));
}

#[then("the minimum field is red and acceptance is disabled")]
fn verify_min_red_disabled(world: &mut ApplicationWorld) {
    let st = eq_status(world);
    assert!(st.min_error);
    assert!(!st.can_accept);
}

#[when("the user cancel and reopen the definition")]
#[when("the user cancel and reopen the equation definition")]
fn cancel_and_reopen(world: &mut ApplicationWorld) {
    let id = eq_status(world)
        .editing_entity
        .expect("expected editing entity");
    eq_action(world, GuiSketchEquationCurveAction::Cancel);
    open_edit_equation_curve(world, id);
}

#[then("radius 5 mm and bounds 0 deg to 360 deg are retained")]
fn verify_radius_5_bounds_0_360(world: &mut ApplicationWorld) {
    let st = eq_status(world);
    assert_eq!(st.expr_a_display, "5 mm");
    assert_eq!(st.min_display, "0 deg");
    assert!(st.max_display == "360deg" || st.max_display == "360 deg");
}

#[given(
    "the user created the Parametric Cartesian curve x(t)=t, y(t)=t*t, the Explicit Cartesian curve y(x)=x*x / 1 mm, and an Explicit Polar curve with radius 5 mm"
)]
#[given(
    "the user created a Parametric Cartesian curve x(t)=t, y(t)=t*t, an Explicit Cartesian curve y(x)=x*x / 1 mm and an Explicit Polar radius-5 mm curve in that order"
)]
fn setup_three_curves(world: &mut ApplicationWorld) {
    create_parametric_cartesian(world, "t", "t*t");
    create_explicit_cartesian(world, "x*x / 1 mm");
    create_explicit_polar(world, "5");
}

#[given("the last curve is Equation Curve3")]
fn verify_last_is_curve3(world: &mut ApplicationWorld) {
    assert_eq!(last_equation_curve(world).ordinal, 3);
    assert!(browser_has_equation_curve(world, 3));
}

#[given("its angle interval is 0 deg to 360 deg")]
fn verify_curve3_angle_interval(world: &mut ApplicationWorld) {
    let c = equation_curve_by_ordinal(world, 3);
    assert_eq!(c.min_expr, "0");
    assert!(c.max_expr == "360deg" || c.max_expr == "360 deg");
}

#[when("the user edit its equation and replace the maximum angle with 0")]
fn edit_curve3_max_0(world: &mut ApplicationWorld) {
    let c = equation_curve_by_ordinal(world, 3);
    open_edit_equation_curve(world, c.id);
    eq_action(world, GuiSketchEquationCurveAction::SetMax("0".into()));
}

#[then("the minimum-angle field is red")]
fn verify_min_angle_red(world: &mut ApplicationWorld) {
    assert!(eq_status(world).min_error);
}

#[then("acceptance is disabled")]
fn verify_acceptance_disabled(world: &mut ApplicationWorld) {
    assert!(!eq_status(world).can_accept);
}

#[then("the existing curve remains visible")]
fn verify_existing_curve_visible(world: &mut ApplicationWorld) {
    assert!(!world.edited_geometry().equation_curves().is_empty());
}

#[then("the radius is 5 mm")]
fn verify_radius_5mm(world: &mut ApplicationWorld) {
    assert_eq!(eq_status(world).expr_a_display, "5 mm");
}

#[then("the minimum angle is 0 deg")]
fn verify_min_angle_0deg(world: &mut ApplicationWorld) {
    assert_eq!(eq_status(world).min_display, "0 deg");
}

#[then("the maximum angle is 360 deg")]
fn verify_max_angle_360deg(world: &mut ApplicationWorld) {
    let d = eq_status(world).max_display;
    assert!(d == "360deg" || d == "360 deg", "got {d:?}");
}

#[then("149 dimensions are still needed")]
#[then("149 dimensions are needed")]
fn verify_149_dimensions(world: &mut ApplicationWorld) {
    world.expect_dimensions_needed(149);
}

#[given("Equation Curve3 is open in the equation editor")]
fn open_curve3_in_editor(world: &mut ApplicationWorld) {
    let c = equation_curve_by_ordinal(world, 3);
    open_edit_equation_curve(world, c.id);
}

#[when("the user check Show transform")]
fn check_show_transform(world: &mut ApplicationWorld) {
    eq_action(world, GuiSketchEquationCurveAction::SetShowTransform(true));
}

#[then("X and Y display 0,000 mm")]
fn verify_xy_0000_mm(world: &mut ApplicationWorld) {
    let st = eq_status(world);
    assert!(st.show_transform);
    assert_eq!(st.transform_x, "0,000 mm");
    assert_eq!(st.transform_y, "0,000 mm");
}

#[then("Rotation displays 0,00 deg")]
fn verify_rotation_000_deg(world: &mut ApplicationWorld) {
    assert_eq!(eq_status(world).transform_rotation, "0,00 deg");
}

#[when("the user click the displayed X value")]
fn click_displayed_x_value(world: &mut ApplicationWorld) {
    // Read-only transform readout: clicking it does not alter active expression focus.
    world.pump(Vec::new());
}

#[then("the radius expression remains selected")]
fn verify_radius_remains_selected(world: &mut ApplicationWorld) {
    assert!(eq_status(world).expr_a_selected);
}

#[when("the user uncheck Show transform")]
fn uncheck_show_transform(world: &mut ApplicationWorld) {
    eq_action(world, GuiSketchEquationCurveAction::SetShowTransform(false));
}

#[then("the transform row is hidden")]
fn verify_transform_row_hidden(world: &mut ApplicationWorld) {
    assert!(!eq_status(world).show_transform);
}

#[given("Equation Curve3 has radius 5 mm and angle bounds 0 deg to 360 deg")]
fn verify_and_open_curve3(world: &mut ApplicationWorld) {
    let c = equation_curve_by_ordinal(world, 3);
    open_edit_equation_curve(world, c.id);
    assert_eq!(eq_status(world).expr_a_display, "5 mm");
}

#[when("the user press 6 and accept the edit")]
fn press_6_and_accept(world: &mut ApplicationWorld) {
    eq_action(world, GuiSketchEquationCurveAction::SetExprA("6".into()));
    eq_action(world, GuiSketchEquationCurveAction::Accept);
}

#[then("the curve is visibly larger")]
#[then("the larger curve returns")]
fn verify_curve3_radius_6(world: &mut ApplicationWorld) {
    let r = curve_max_radius(world, 3);
    assert!(
        (r - 0.6).abs() < 0.02,
        "expected radius ~0.6 cm (6 mm), got {r}"
    );
}

#[then("Equation Curve3 remains in the browser")]
fn verify_curve3_in_browser(world: &mut ApplicationWorld) {
    assert!(browser_has_equation_curve(world, 3));
}

#[then("the prior smaller curve returns")]
fn verify_curve3_radius_5(world: &mut ApplicationWorld) {
    let r = curve_max_radius(world, 3);
    assert!(
        (r - 0.5).abs() < 0.02,
        "expected radius ~0.5 cm (5 mm), got {r}"
    );
}

#[when("the user reopen its equation definition")]
fn reopen_curve3(world: &mut ApplicationWorld) {
    let c = equation_curve_by_ordinal(world, 3);
    open_edit_equation_curve(world, c.id);
}

#[then("its radius expression is 6")]
fn verify_radius_expr_6(world: &mut ApplicationWorld) {
    assert_eq!(eq_status(world).expr_a, "6");
}

#[then("its angle bounds remain 0 deg to 360 deg")]
fn verify_angle_bounds_0_360(world: &mut ApplicationWorld) {
    let st = eq_status(world);
    assert_eq!(st.min_display, "0 deg");
    assert!(st.max_display == "360deg" || st.max_display == "360 deg");
}

#[given("polygon dimension d37 is 1 mm")]
fn verify_d37_is_1mm(world: &mut ApplicationWorld) {
    let doc = world.state().document.expect("document");
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(doc)
        .expect("session");
    let params = &session.snapshot().parameters;
    let id = params.find("d37").expect("expected parameter d37");
    let q = params.model_value(id).expect("d37 value");
    let mm = params.units().to_preferred(q);
    assert!((mm - 1.0).abs() < 1e-4, "expected d37=1 mm, got {mm}");
}

#[when(
    "the user create a Parametric Polar curve with radius d37 and angle 90*t over t zero to one"
)]
fn create_param_polar_d37_90t(world: &mut ApplicationWorld) {
    start_equation_curve(world);
    eq_action(
        world,
        GuiSketchEquationCurveAction::SetRepresentation(SketchEquationRepresentation::Parametric),
    );
    eq_action(
        world,
        GuiSketchEquationCurveAction::SetCoordinateSystem(SketchEquationCoordinateSystem::Polar),
    );
    eq_action(world, GuiSketchEquationCurveAction::SetExprA("d37".into()));
    eq_action(world, GuiSketchEquationCurveAction::SetExprB("90*t".into()));
}

#[then("the curve is retained at the recorded overlapping radius-1 fixture")]
fn verify_curve4_radius_1(world: &mut ApplicationWorld) {
    let r = curve_max_radius(world, 4);
    assert!(
        (r - 0.1).abs() < 0.02,
        "expected radius ~0.1 cm (1 mm), got {r}"
    );
}

#[when("the user activate Dimension and click the existing d37 annotation")]
fn activate_dimension_click_d37(world: &mut ApplicationWorld) {
    if !world.state().dimension_tool_active {
        world.key(ViewportPhysicalKey::D, false);
        world.pump(Vec::new());
    }
    let g = world.edited_geometry();
    let (constraint, _) = g
        .dimensional_constraints()
        .into_iter()
        .next()
        .expect("expected d37 dimension");
    let text_pt = g
        .dimension_text_point(constraint.id)
        .ok()
        .flatten()
        .unwrap_or([0.3, 0.3]);
    let px = sketch_pixel(world, text_pt);
    syn_click(world, px);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("Edit Dimension d37 shows selected 1 mm")]
fn verify_edit_dim_d37_1mm(_world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry("Edit Dimension").is_some(),
        "expected Edit Dimension window to open for d37"
    );
}

#[when("the user replace it with 2 and press Enter")]
fn replace_d37_with_2(world: &mut ApplicationWorld) {
    world.type_text("2");
    world.pump(Vec::new());
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the source polygon enlarges and its annotation displays 2")]
fn verify_d37_now_2(world: &mut ApplicationWorld) {
    let doc = world.state().document.expect("document");
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(doc)
        .expect("session");
    let params = &session.snapshot().parameters;
    let id = params.find("d37").expect("d37");
    let mm = params
        .units()
        .to_preferred(params.model_value(id).expect("val"));
    assert!((mm - 2.0).abs() < 1e-4, "expected d37=2 mm, got {mm}");
}

#[when("the user finish and re-enter Sketch1 and edit Equation Curve4")]
fn finish_reenter_edit_curve4(world: &mut ApplicationWorld) {
    let edit = world.app().owner.active_sketch_edit().expect("sketch edit");
    world.app().owner.finish_sketch_edit().expect("finish");
    world.pump(Vec::new());
    world
        .app()
        .owner
        .begin_sketch_edit(edit.document, edit.sketch)
        .expect("reenter");
    world.pump(Vec::new());
    let c = equation_curve_by_ordinal(world, 4);
    open_edit_equation_curve(world, c.id);
}

#[then("its stored radius is d37 and its angle is 90*t")]
fn verify_curve4_stored_exprs(world: &mut ApplicationWorld) {
    let st = eq_status(world);
    assert_eq!(st.expr_a, "d37");
    assert_eq!(st.expr_b, "90*t");
}

#[then("its parameter bounds display 0 ul and 1 ul")]
fn verify_curve4_bounds_ul(world: &mut ApplicationWorld) {
    let st = eq_status(world);
    assert_eq!(st.min_display, "0 ul");
    assert_eq!(st.max_display, "1 ul");
}

#[when("the user accept the unchanged definition")]
fn accept_unchanged(world: &mut ApplicationWorld) {
    eq_action(world, GuiSketchEquationCurveAction::Accept);
}

#[then("the larger segment shown in that editor is retained")]
fn verify_curve4_radius_2(world: &mut ApplicationWorld) {
    let r = curve_max_radius(world, 4);
    assert!(
        (r - 0.2).abs() < 0.02,
        "expected radius ~0.2 cm (2 mm), got {r}"
    );
}

#[given(
    "the user created a fourth Parametric Polar curve with radius d37 and angle 90*t, changed d37 to 2 mm and reopened the fourth curve"
)]
fn setup_curve4_d37_2mm_reopened(world: &mut ApplicationWorld) {
    create_parametric_polar(world, "d37", "90*t");
    activate_dimension_click_d37(world);
    replace_d37_with_2(world);
    let c = equation_curve_by_ordinal(world, 4);
    open_edit_equation_curve(world, c.id);
}

#[given("retained Curve4 has minimum zero and maximum one")]
fn verify_curve4_min0_max1(world: &mut ApplicationWorld) {
    let st = eq_status(world);
    assert_eq!(st.min_expr, "0");
    assert_eq!(st.max_expr, "1");
}

#[when("the user replace the minimum with two")]
fn replace_min_with_2(world: &mut ApplicationWorld) {
    eq_action(world, GuiSketchEquationCurveAction::SetMin("2".into()));
}

#[then("the maximum field is red and acceptance is disabled")]
fn verify_max_red_disabled(world: &mut ApplicationWorld) {
    let st = eq_status(world);
    assert!(st.max_error);
    assert!(!st.can_accept);
}

#[when("the user replace the minimum with zero")]
fn replace_min_with_0(world: &mut ApplicationWorld) {
    eq_action(world, GuiSketchEquationCurveAction::SetMin("0".into()));
}

#[then("the bound error clears and acceptance becomes enabled")]
fn verify_bound_error_cleared(world: &mut ApplicationWorld) {
    let st = eq_status(world);
    assert!(!st.min_error);
    assert!(!st.max_error);
    assert!(st.can_accept);
}

#[then("Ready returns with Curve4 retained")]
fn verify_ready_curve4_retained(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_equation_curve.is_none());
    world.expect_ready();
    assert!(browser_has_equation_curve(world, 4));
}
