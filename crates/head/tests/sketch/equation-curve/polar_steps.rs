// SPDX-License-Identifier: GPL-2.0-only
//! Polar creation, Apply/Cancel, options, and parameter-insertion steps for 2D Equation Curve.
use super::equation_curve_helpers::*;
use super::*;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiEquationCurveField, GuiSketchEquationCurveAction};
use oblikovati_model::sketch::{SketchEquationCoordinateSystem, SketchEquationRepresentation};

#[when("the user select Polar")]
fn select_polar(world: &mut ApplicationWorld) {
    eq_action(
        world,
        GuiSketchEquationCurveAction::SetCoordinateSystem(SketchEquationCoordinateSystem::Polar),
    );
}

#[then("the panel shows r(a), amin zero, and amax 360deg")]
fn verify_explicit_polar_defaults(world: &mut ApplicationWorld) {
    let st = eq_status(world);
    assert_eq!(st.representation, SketchEquationRepresentation::Explicit);
    assert_eq!(st.coordinate_system, SketchEquationCoordinateSystem::Polar);
    assert_eq!(st.min_expr, "0");
    assert_eq!(st.max_expr, "360deg");
}

#[when("the user enter 5 and enable Show units")]
fn enter_5_and_show_units(world: &mut ApplicationWorld) {
    eq_action(world, GuiSketchEquationCurveAction::SetExprA("5".into()));
    eq_action(world, GuiSketchEquationCurveAction::SetShowUnits(true));
}

#[then("the radius expression displays 5 mm and a closed circular preview is visible")]
fn verify_5mm_closed_preview(world: &mut ApplicationWorld) {
    let st = eq_status(world);
    assert_eq!(st.expr_a_display, "5 mm");
    assert!(st.can_accept);
}

#[then("Equation Curve3 appears in the browser and 149 dimensions are needed")]
fn verify_curve3_149(world: &mut ApplicationWorld) {
    assert!(browser_has_equation_curve(world, 3));
    world.expect_dimensions_needed(149);
}

#[then("that curve and entry disappear and 146 dimensions are needed")]
fn verify_curve3_undone(world: &mut ApplicationWorld) {
    assert!(!browser_has_equation_curve(world, 3));
    world.expect_dimensions_needed(146);
}

#[then("they return and 149 dimensions are needed")]
fn verify_curve3_redone(world: &mut ApplicationWorld) {
    assert!(browser_has_equation_curve(world, 3));
    world.expect_dimensions_needed(149);
}

#[given("the user zooms into the origin and opens Equation Curve")]
#[given("the user opens Equation Curve")]
#[given("the user opens a fresh Equation Curve panel")]
fn open_fresh_equation_curve(world: &mut ApplicationWorld) {
    start_equation_curve(world);
}

#[given("Equation Curve is newly opened in the recorded enlarged Sketch1")]
#[given("the recorded Equation Curve panel is open")]
#[given("the fresh Equation Curve panel is open")]
fn verify_panel_open(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_equation_curve.is_some());
}

#[when("the user select Explicit and enter x")]
fn select_explicit_enter_x(world: &mut ApplicationWorld) {
    eq_action(
        world,
        GuiSketchEquationCurveAction::SetRepresentation(SketchEquationRepresentation::Explicit),
    );
    eq_action(
        world,
        GuiSketchEquationCurveAction::SetCoordinateSystem(
            SketchEquationCoordinateSystem::Cartesian,
        ),
    );
    eq_action(world, GuiSketchEquationCurveAction::SetExprA("x".into()));
}

#[then("a straight preview appears and acceptance is enabled")]
fn verify_straight_preview_enabled(world: &mut ApplicationWorld) {
    assert!(eq_status(world).can_accept);
}

#[when("the user append multiplication and another x")]
fn append_mul_and_x(world: &mut ApplicationWorld) {
    let cur = eq_status(world).expr_a;
    eq_action(
        world,
        GuiSketchEquationCurveAction::SetExprA(format!("{cur}*x")),
    );
}

#[when("the user dismiss those details and append /1 to the expression")]
fn dismiss_details_append_div1(world: &mut ApplicationWorld) {
    eq_action(world, GuiSketchEquationCurveAction::CloseWarningDetails);
    let cur = eq_status(world).expr_a;
    eq_action(
        world,
        GuiSketchEquationCurveAction::SetExprA(format!("{cur}/1")),
    );
}

#[then("the warning clears and a bowed preview appears")]
fn verify_warning_cleared_bowed(world: &mut ApplicationWorld) {
    let st = eq_status(world);
    assert!(st.expr_a_warning.is_none());
    assert!(st.can_accept);
}

#[then("Ready appears with the curved segment retained")]
fn verify_ready_curved_retained(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert_eq!(world.edited_geometry().equation_curves().len(), 1);
}

#[then("that segment disappears")]
#[then("the applied segment disappears")]
fn verify_segment_disappears(world: &mut ApplicationWorld) {
    assert!(world.edited_geometry().equation_curves().is_empty());
}

#[then("that segment returns")]
fn verify_segment_returns(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().equation_curves().len(), 1);
}

#[when("the user select Parametric and Polar")]
fn select_parametric_polar(world: &mut ApplicationWorld) {
    eq_action(
        world,
        GuiSketchEquationCurveAction::SetRepresentation(SketchEquationRepresentation::Parametric),
    );
    eq_action(
        world,
        GuiSketchEquationCurveAction::SetCoordinateSystem(SketchEquationCoordinateSystem::Polar),
    );
}

#[then("separate radius and angle equation fields and t bounds appear")]
fn verify_parametric_polar_fields(world: &mut ApplicationWorld) {
    let st = eq_status(world);
    assert_eq!(st.representation, SketchEquationRepresentation::Parametric);
    assert_eq!(st.coordinate_system, SketchEquationCoordinateSystem::Polar);
    assert_eq!(st.min_expr, "0");
    assert_eq!(st.max_expr, "1");
}

#[when("the user enter radius 1 and angle t")]
fn enter_r1_angle_t(world: &mut ApplicationWorld) {
    eq_action(world, GuiSketchEquationCurveAction::SetExprA("1".into()));
    eq_action(world, GuiSketchEquationCurveAction::SetExprB("t".into()));
}

#[then("radius displays 1 mm and angle displays 1 deg * t")]
fn verify_r1_angle_1deg_t(world: &mut ApplicationWorld) {
    let st = eq_status(world);
    assert_eq!(st.expr_a_display, "1 mm");
    assert_eq!(st.expr_b_display, "1 deg * t");
}

#[when("the user replace the angle with 90*t and check Show units again")]
fn replace_angle_90t_show_units(world: &mut ApplicationWorld) {
    eq_action(world, GuiSketchEquationCurveAction::SetShowUnits(false));
    eq_action(world, GuiSketchEquationCurveAction::SetExprB("90*t".into()));
    eq_action(world, GuiSketchEquationCurveAction::SetShowUnits(true));
}

#[then("the angle displays 90 deg * t")]
fn verify_angle_90_deg_t(world: &mut ApplicationWorld) {
    assert_eq!(eq_status(world).expr_b_display, "90 deg * t");
}

#[then("the panel closes and a quarter-turn-shaped segment is retained")]
fn verify_quarter_turn_retained(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_equation_curve.is_none());
    let c = last_equation_curve(world);
    assert_eq!(c.expr_b.as_deref(), Some("90*t"));
}

#[given(
    "the user opens Equation Curve, chooses Parametric and Polar, and enters radius 1 with t bounds 0 to 1"
)]
fn open_param_polar_r1(world: &mut ApplicationWorld) {
    start_equation_curve(world);
    eq_action(
        world,
        GuiSketchEquationCurveAction::SetRepresentation(SketchEquationRepresentation::Parametric),
    );
    eq_action(
        world,
        GuiSketchEquationCurveAction::SetCoordinateSystem(SketchEquationCoordinateSystem::Polar),
    );
    eq_action(world, GuiSketchEquationCurveAction::SetExprA("1".into()));
}

#[given("radius is 1 and the parameter range is 0 to 1")]
fn verify_r1_0_1(world: &mut ApplicationWorld) {
    let st = eq_status(world);
    assert_eq!(st.expr_a, "1");
    assert_eq!(st.min_expr, "0");
    assert_eq!(st.max_expr, "1");
}

#[when("the user enter a constant angle 90")]
fn enter_const_angle_90(world: &mut ApplicationWorld) {
    eq_action(world, GuiSketchEquationCurveAction::SetExprB("90".into()));
}

#[then("acceptance is disabled and a warning is visible")]
fn verify_const_angle_warning(world: &mut ApplicationWorld) {
    let st = eq_status(world);
    assert!(!st.can_accept);
    assert!(st.expr_b_warning.is_some());
}

#[then("the incomplete 90* expression is red")]
fn verify_90_star_red(world: &mut ApplicationWorld) {
    let st = eq_status(world);
    assert_eq!(st.expr_b, "90*");
    assert!(st.expr_b_syntax_error);
}

#[when("the user append t")]
fn append_t(world: &mut ApplicationWorld) {
    let cur = eq_status(world).expr_b;
    eq_action(
        world,
        GuiSketchEquationCurveAction::SetExprB(format!("{cur}t")),
    );
}

#[then("acceptance is enabled and the round preview is shown")]
fn verify_round_preview_enabled(world: &mut ApplicationWorld) {
    let st = eq_status(world);
    assert!(st.can_accept);
    assert!(!st.expr_b_syntax_error);
    assert!(st.expr_b_warning.is_none());
}

#[when("the user open its mini-toolbar options dropdown")]
fn open_options_dropdown(world: &mut ApplicationWorld) {
    eq_action(world, GuiSketchEquationCurveAction::SetOptionsOpen(true));
}

#[then("Pin Mini-Toolbar Position and Auto Fade are listed")]
fn verify_options_listed(world: &mut ApplicationWorld) {
    assert!(eq_status(world).options_open);
    world.expect_text("Pin Mini-Toolbar Position");
    world.expect_text("Auto Fade");
}

#[then("both the options menu and creation panel close and Ready returns")]
fn verify_escape_closed_panel(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_equation_curve.is_none());
    world.expect_ready();
}

#[given("the user opens Equation Curve and chooses Parametric and Polar with t bounds 0 to 1")]
fn open_param_polar_0_1(world: &mut ApplicationWorld) {
    start_equation_curve(world);
    eq_action(
        world,
        GuiSketchEquationCurveAction::SetRepresentation(SketchEquationRepresentation::Parametric),
    );
    eq_action(
        world,
        GuiSketchEquationCurveAction::SetCoordinateSystem(SketchEquationCoordinateSystem::Polar),
    );
}

#[given("a fresh Parametric Polar panel has t bounds 0 to 1")]
fn verify_fresh_param_polar(world: &mut ApplicationWorld) {
    let st = eq_status(world);
    assert_eq!(st.min_expr, "0");
    assert_eq!(st.max_expr, "1");
}

#[when("the user enter radius t with angle zero")]
fn enter_rt_a0(world: &mut ApplicationWorld) {
    eq_action(world, GuiSketchEquationCurveAction::SetExprA("t".into()));
    eq_action(world, GuiSketchEquationCurveAction::SetExprB("0".into()));
}

#[when("the user hover the green plus")]
fn hover_apply(world: &mut ApplicationWorld) {
    eq_action(world, GuiSketchEquationCurveAction::HoverApply(true));
}

#[then("its tooltip says Apply")]
fn verify_apply_tooltip(world: &mut ApplicationWorld) {
    assert!(eq_status(world).apply_tooltip_shown);
    world.expect_text("Apply");
}

#[then("the segment is committed and the panel stays open")]
fn verify_applied_stays_open(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().equation_curves().len(), 1);
    assert!(world.state().sketch_equation_curve.is_some());
}

#[then("both expressions reset to zero with acceptance disabled")]
fn verify_reset_disabled(world: &mut ApplicationWorld) {
    let st = eq_status(world);
    assert_eq!(st.expr_a, "0");
    assert_eq!(st.expr_b, "0");
    assert!(!st.can_accept);
}

#[when("the user cancel that reset panel")]
#[when("the user click the red X")]
#[when("the user cancel the inspection")]
fn cancel_panel(world: &mut ApplicationWorld) {
    eq_action(world, GuiSketchEquationCurveAction::Cancel);
}

#[then("Ready returns and the applied segment is retained")]
fn verify_ready_applied_retained(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_equation_curve.is_none());
    world.expect_ready();
    assert_eq!(world.edited_geometry().equation_curves().len(), 1);
}

#[given(
    "the user opens Equation Curve, selects Parametric and Polar, and selects the radius equation"
)]
fn open_param_polar_select_radius(world: &mut ApplicationWorld) {
    start_equation_curve(world);
    eq_action(
        world,
        GuiSketchEquationCurveAction::SetRepresentation(SketchEquationRepresentation::Parametric),
    );
    eq_action(
        world,
        GuiSketchEquationCurveAction::SetCoordinateSystem(SketchEquationCoordinateSystem::Polar),
    );
    focus_field(world, GuiEquationCurveField::ExprA);
}

#[given("a fresh Parametric Polar invocation has both expressions reset to zero")]
fn verify_fresh_param_polar_zero(world: &mut ApplicationWorld) {
    let st = eq_status(world);
    assert_eq!(st.expr_a, "0");
    assert_eq!(st.expr_b, "0");
}

#[given("the radius equation is selected")]
#[given("its radius expression is selected")]
fn verify_radius_selected(world: &mut ApplicationWorld) {
    assert!(eq_status(world).expr_a_selected);
}

#[when("the user click the recorded polygon dimension annotation")]
fn click_polygon_d37_annotation(world: &mut ApplicationWorld) {
    let g = world.edited_geometry();
    let (constraint, _) = g
        .dimensional_constraints()
        .into_iter()
        .next()
        .expect("expected polygon dimension d37");
    let text_pt = g
        .dimension_text_point(constraint.id)
        .ok()
        .flatten()
        .unwrap_or([0.3, 0.3]);
    let px = sketch_pixel(world, text_pt);
    syn_click(world, px);
}

#[then("d37 is inserted into the radius equation and the dimension is highlighted")]
fn verify_d37_inserted(world: &mut ApplicationWorld) {
    assert_eq!(eq_status(world).expr_a, "d37");
    assert!(matches!(
        sole_selected_target(world),
        Some(oblikovati_session::selection::SketchPickTarget::Dimension(
            _
        ))
    ));
}

#[when("the user tab to the angle equation and enter t")]
fn tab_angle_enter_t(world: &mut ApplicationWorld) {
    focus_field(world, GuiEquationCurveField::ExprB);
    eq_action(world, GuiSketchEquationCurveAction::SetExprB("t".into()));
}

#[then("Ready returns and the previous accepted geometry remains visible")]
fn verify_ready_prev_geometry(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_equation_curve.is_none());
    world.expect_ready();
    assert!(world.edited_geometry().equation_curves().is_empty());
}
