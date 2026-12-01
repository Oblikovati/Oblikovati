// SPDX-License-Identifier: GPL-2.0-only
//! Creation, validation, units, Apply/Cancel, and parameter-insertion steps for 2D Equation Curve.
use super::equation_curve_helpers::*;
use super::*;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiEquationCurveField, GuiSketchEquationCurveAction};
use oblikovati_model::sketch::{SketchEquationCoordinateSystem, SketchEquationRepresentation};

#[given(
    regex = r"^a (?:writable )?copy of `fixtures/cad/equation-curve/([^`]+)` is open with Sketch1 being edited$"
)]
fn open_equation_curve_fixture(world: &mut ApplicationWorld, file: String) {
    open_fixture_edit_sketch1(world, &format!("fixtures/cad/equation-curve/{file}"));
}

#[given("an editable planar sketch and the Equation Curve dialog")]
fn editable_sketch_and_dialog(world: &mut ApplicationWorld) {
    assert!(world.app().owner.active_sketch_edit().is_some());
    assert!(world.state().sketch_equation_curve.is_some());
}

#[given("the user starts Equation Curve and chooses Parametric and Cartesian")]
fn start_parametric_cartesian(world: &mut ApplicationWorld) {
    start_equation_curve(world);
    eq_action(
        world,
        GuiSketchEquationCurveAction::SetRepresentation(SketchEquationRepresentation::Parametric),
    );
    eq_action(
        world,
        GuiSketchEquationCurveAction::SetCoordinateSystem(
            SketchEquationCoordinateSystem::Cartesian,
        ),
    );
}

#[given(
    "the creation panel shows Parametric and Cartesian with zero equations and t bounds 0 to 1"
)]
fn verify_initial_parametric_cartesian(world: &mut ApplicationWorld) {
    let st = eq_status(world);
    assert_eq!(st.representation, SketchEquationRepresentation::Parametric);
    assert_eq!(
        st.coordinate_system,
        SketchEquationCoordinateSystem::Cartesian
    );
    assert_eq!(st.expr_a, "0");
    assert_eq!(st.expr_b, "0");
    assert_eq!(st.min_expr, "0");
    assert_eq!(st.max_expr, "1");
    assert!(!st.can_accept);
}

#[when("the user enter x(t)=t and y(t)=t*t using individual key presses")]
fn enter_xt_yt(world: &mut ApplicationWorld) {
    eq_action(world, GuiSketchEquationCurveAction::SetExprA("t".into()));
    eq_action(world, GuiSketchEquationCurveAction::SetExprB("t*".into()));
    assert!(eq_status(world).expr_b_syntax_error);
    assert!(!eq_status(world).can_accept);
    eq_action(world, GuiSketchEquationCurveAction::SetExprB("t*t".into()));
    assert!(eq_status(world).can_accept);
}

#[when("the user click the green check")]
#[when("the user accept with the green check")]
#[when("the user click the green check with bounds zero to one")]
fn click_green_check(world: &mut ApplicationWorld) {
    if world.state().spline_placement.is_some() {
        let center = crate::native::gui_loop_tests::application_bdd::diagnostics::pointer_pixels(
            world.run("OK").center(),
        );
        world.click(center);
        world.pump(Vec::new());
        return;
    }
    assert!(eq_status(world).can_accept);
    eq_action(world, GuiSketchEquationCurveAction::Accept);
}

#[then("the panel closes and Ready appears with the small curve retained near the origin")]
fn panel_closed_ready_with_curve(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_equation_curve.is_none());
    world.expect_ready();
    let curve = last_equation_curve(world);
    assert!(curve.samples.len() >= 2);
}

#[then(regex = r"^the displayed dimensions needed change from (\d+) to (\d+)$")]
fn displayed_dof_changed(world: &mut ApplicationWorld, _from: usize, to: usize) {
    world.expect_dimensions_needed(to);
}

#[given("the user starts Equation Curve, chooses Explicit and Cartesian, and enters x in y(x)")]
fn start_explicit_cartesian_x(world: &mut ApplicationWorld) {
    start_equation_curve(world);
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

#[given("the Explicit Cartesian panel contains y(x)=x")]
fn verify_explicit_cartesian_x(world: &mut ApplicationWorld) {
    let st = eq_status(world);
    assert_eq!(st.representation, SketchEquationRepresentation::Explicit);
    assert_eq!(st.expr_a, "x");
    assert!(st.can_accept);
}

#[when("the user append multiplication")]
fn append_multiplication(world: &mut ApplicationWorld) {
    let st = eq_status(world);
    match st.active_field {
        GuiEquationCurveField::ExprB => {
            eq_action(
                world,
                GuiSketchEquationCurveAction::SetExprB(format!("{}*", st.expr_b)),
            );
        }
        _ => {
            eq_action(
                world,
                GuiSketchEquationCurveAction::SetExprA(format!("{}*", st.expr_a)),
            );
        }
    }
}

#[then("x* is red and acceptance is disabled")]
#[then("the incomplete expression x* is red and acceptance is disabled")]
fn verify_x_star_red(world: &mut ApplicationWorld) {
    let st = eq_status(world);
    assert_eq!(st.expr_a, "x*");
    assert!(st.expr_a_syntax_error);
    assert!(!st.can_accept);
}

#[when("the user append x")]
fn append_x(world: &mut ApplicationWorld) {
    let st = eq_status(world);
    eq_action(
        world,
        GuiSketchEquationCurveAction::SetExprA(format!("{}x", st.expr_a)),
    );
}

#[then("x*x has a warning and acceptance is disabled")]
#[then("x*x is shown with a warning and acceptance remains disabled")]
#[then("x*x has a units warning and acceptance is disabled")]
fn verify_x_times_x_warning(world: &mut ApplicationWorld) {
    let st = eq_status(world);
    assert_eq!(st.expr_a, "x*x");
    assert!(!st.expr_a_syntax_error);
    assert!(st.expr_a_warning.is_some());
    assert!(!st.can_accept);
}

#[when("the user click the warning")]
#[when("the user click its warning indicator")]
fn click_warning_indicator(world: &mut ApplicationWorld) {
    eq_action(world, GuiSketchEquationCurveAction::OpenWarningDetails);
}

#[then("the separate details window reports expected length units")]
#[then("a separate details window says the expected units are length")]
#[then("the details report that y(x) contains unit errors and expected units are length")]
fn verify_details_length_units(world: &mut ApplicationWorld) {
    let st = eq_status(world);
    assert!(st.warning_details_open);
    let lower = st.warning_details_text.to_ascii_lowercase();
    assert!(
        lower.contains("length"),
        "details: {:?}",
        st.warning_details_text
    );
    assert!(
        lower.contains("unit"),
        "details: {:?}",
        st.warning_details_text
    );
}

#[when("the user close the details")]
fn close_warning_details(world: &mut ApplicationWorld) {
    eq_action(world, GuiSketchEquationCurveAction::CloseWarningDetails);
}

#[then("the open panel retains x*x and its warning")]
fn panel_retains_xx_warning(world: &mut ApplicationWorld) {
    let st = eq_status(world);
    assert!(!st.warning_details_open);
    assert_eq!(st.expr_a, "x*x");
    assert!(st.expr_a_warning.is_some());
}

#[then("no new curve has been committed")]
fn no_new_curve_committed(world: &mut ApplicationWorld) {
    assert!(world.edited_geometry().equation_curves().is_empty());
}

#[given("the user starts Equation Curve and chooses Cartesian")]
fn start_cartesian(world: &mut ApplicationWorld) {
    start_equation_curve(world);
    eq_action(
        world,
        GuiSketchEquationCurveAction::SetCoordinateSystem(
            SketchEquationCoordinateSystem::Cartesian,
        ),
    );
}

#[given("Equation Curve is open in Cartesian mode")]
fn verify_cartesian_open(world: &mut ApplicationWorld) {
    assert_eq!(
        eq_status(world).coordinate_system,
        SketchEquationCoordinateSystem::Cartesian
    );
}

#[when("the user select Explicit")]
fn select_explicit(world: &mut ApplicationWorld) {
    eq_action(
        world,
        GuiSketchEquationCurveAction::SetRepresentation(SketchEquationRepresentation::Explicit),
    );
}

#[then("one y(x) equation and xmin/xmax bounds replace the parametric inputs")]
fn verify_explicit_cartesian_fields(world: &mut ApplicationWorld) {
    let st = eq_status(world);
    assert_eq!(st.representation, SketchEquationRepresentation::Explicit);
    assert_eq!(
        st.coordinate_system,
        SketchEquationCoordinateSystem::Cartesian
    );
    assert!(!st.can_accept);
}

#[when("the user replace the selected zero with x")]
fn replace_zero_with_x(world: &mut ApplicationWorld) {
    eq_action(world, GuiSketchEquationCurveAction::SetExprA("x".into()));
}

#[then("acceptance controls become enabled")]
#[then("acceptance becomes enabled")]
fn verify_acceptance_enabled(world: &mut ApplicationWorld) {
    assert!(eq_status(world).can_accept);
}

#[given("the user created the Parametric Cartesian curve x(t)=t, y(t)=t*t")]
fn setup_first_parametric_cartesian(world: &mut ApplicationWorld) {
    create_parametric_cartesian(world, "t", "t*t");
}

#[given("a new Explicit Cartesian panel reports a unit error for x*x")]
fn setup_explicit_cartesian_unit_error(world: &mut ApplicationWorld) {
    start_equation_curve(world);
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
    eq_action(world, GuiSketchEquationCurveAction::SetExprA("x*x".into()));
    assert!(eq_status(world).expr_a_warning.is_some());
}

#[when("the user append slash and 1 as separate key presses")]
fn append_slash_then_1(world: &mut ApplicationWorld) {
    let cur = eq_status(world).expr_a;
    eq_action(
        world,
        GuiSketchEquationCurveAction::SetExprA(format!("{cur}/")),
    );
    assert!(eq_status(world).expr_a_syntax_error);
    eq_action(
        world,
        GuiSketchEquationCurveAction::SetExprA(format!("{cur}/1")),
    );
}

#[then("the warning disappears and acceptance becomes enabled")]
fn verify_warning_cleared_enabled(world: &mut ApplicationWorld) {
    let st = eq_status(world);
    assert!(st.expr_a_warning.is_none());
    assert!(!st.expr_a_syntax_error);
    assert!(st.can_accept);
}

#[when("the user enable Show units")]
#[when("the user check Show units")]
fn enable_show_units(world: &mut ApplicationWorld) {
    eq_action(world, GuiSketchEquationCurveAction::SetShowUnits(true));
}

#[then("the equation displays x * x / 1 mm")]
#[then("the expression displays x * x / 1 mm")]
fn verify_xx_div_1_mm(world: &mut ApplicationWorld) {
    assert_eq!(eq_status(world).expr_a_display, "x * x / 1 mm");
}

#[then("the panel closes and the second equation curve appears in the sketch browser")]
fn verify_curve2_in_browser(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_equation_curve.is_none());
    assert!(browser_has_equation_curve(world, 2));
}

#[then("146 dimensions are needed instead of 145")]
fn verify_146_instead_of_145(world: &mut ApplicationWorld) {
    world.expect_dimensions_needed(146);
}

#[then("that browser entry disappears and 145 dimensions are needed")]
#[then("Equation Curve2 disappears and 145 dimensions are needed")]
fn verify_curve2_undone(world: &mut ApplicationWorld) {
    assert!(!browser_has_equation_curve(world, 2));
    world.expect_dimensions_needed(145);
}

#[then("Equation Curve2 returns and 146 dimensions are needed")]
fn verify_curve2_redone(world: &mut ApplicationWorld) {
    assert!(browser_has_equation_curve(world, 2));
    world.expect_dimensions_needed(146);
}

#[given("the user accepted the corrected Explicit Cartesian equation x*x / 1 mm")]
fn setup_explicit_cartesian_corrected(world: &mut ApplicationWorld) {
    create_explicit_cartesian(world, "x*x / 1 mm");
}

#[given("Ready shows Equation Curve2 and 146 dimensions needed")]
fn verify_ready_curve2_146(world: &mut ApplicationWorld) {
    world.expect_ready();
    assert!(browser_has_equation_curve(world, 2));
    world.expect_dimensions_needed(146);
}

#[given(
    "the user created and accepted a Parametric Polar curve with radius 1 mm and angle 90 degrees times t"
)]
fn setup_parametric_polar_curve(world: &mut ApplicationWorld) {
    create_parametric_polar(world, "1", "90*t");
}

#[when("the user invoke Equation Curve again")]
fn reinvoke_equation_curve(world: &mut ApplicationWorld) {
    start_equation_curve(world);
}

#[then("Parametric and Polar remain selected")]
fn verify_parametric_polar_selected(world: &mut ApplicationWorld) {
    let st = eq_status(world);
    assert_eq!(st.representation, SketchEquationRepresentation::Parametric);
    assert_eq!(st.coordinate_system, SketchEquationCoordinateSystem::Polar);
}

#[then("both expression fields reset to zero")]
fn verify_both_exprs_zero(world: &mut ApplicationWorld) {
    let st = eq_status(world);
    assert_eq!(st.expr_a, "0");
    assert_eq!(st.expr_b, "0");
}

#[then("parameter bounds are zero to one and Show units is unchecked")]
fn verify_bounds_0_1_no_units(world: &mut ApplicationWorld) {
    let st = eq_status(world);
    assert_eq!(st.min_expr, "0");
    assert_eq!(st.max_expr, "1");
    assert!(!st.show_units);
}

#[given(
    "the user created the Parametric Cartesian curve x(t)=t, y(t)=t*t and the Explicit Cartesian curve y(x)=x*x / 1 mm"
)]
fn setup_first_two_curves(world: &mut ApplicationWorld) {
    create_parametric_cartesian(world, "t", "t*t");
    create_explicit_cartesian(world, "x*x / 1 mm");
}

#[given("the sketch is Ready with 146 dimensions needed")]
fn verify_ready_146(world: &mut ApplicationWorld) {
    world.expect_ready();
    world.expect_dimensions_needed(146);
}

#[when("the user start Equation Curve after the previous explicit Cartesian creation")]
fn start_after_explicit_cartesian(world: &mut ApplicationWorld) {
    start_equation_curve(world);
}

#[then("Explicit and Cartesian are retained while the expression resets to zero")]
fn verify_explicit_cartesian_retained(world: &mut ApplicationWorld) {
    let st = eq_status(world);
    assert_eq!(st.representation, SketchEquationRepresentation::Explicit);
    assert_eq!(
        st.coordinate_system,
        SketchEquationCoordinateSystem::Cartesian
    );
    assert_eq!(st.expr_a, "0");
}

#[then("Show units is unchecked")]
fn verify_show_units_unchecked(world: &mut ApplicationWorld) {
    assert!(!eq_status(world).show_units);
}
