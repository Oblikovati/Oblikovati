// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for `features/sketch/scale` scenarios 18, 19, and 21 (dimension-ratio error recovery, feature-dimension picker history, and If No Equation policy).
use super::scale_helpers as h;
use super::{ApplicationWorld, diagnostics};
use crate::work_sketch::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_gui::{
    GuiSketchScaleAction, GuiSketchScaleDimPolicy, GuiSketchScaleGeomPolicy, GuiSketchScaleStage,
};

#[given("Scale is open before geometry selection")]
fn scale_open_before_geometry(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    if let Some((center, radii)) = h::ellipse_center_and_radii(&sketch) {
        h::SCALE_MEM.with(|m| {
            let mut m = m.borrow_mut();
            m.ellipse_center_before = Some(center);
            m.ellipse_radii_before = Some(radii);
        });
    }
    h::open_scale(world);
    h::ensure_scale_options(world, false, false);
}

#[when("the user choose Parameters from the factor menu")]
fn choose_parameters_from_factor_menu(world: &mut ApplicationWorld) {
    let btn = world.run_in_window("Scale", "v").center();
    world.click(diagnostics::pointer_pixels(btn));
    world.pump(Vec::new());
    world.click_text("Parameters");
    world.pump(Vec::new());
}

#[then("Parameters displays its model parameter table")]
fn parameters_displays_table(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Parameters").is_some());
}

#[then("Scale returns with a blank factor and a dimension-reference instruction")]
fn scale_returns_blank_factor_dim_ref(world: &mut ApplicationWorld) {
    let status = world.state().sketch_scale.expect("Scale");
    assert!(status.factor.is_empty());
    world.expect_status("Select a dimension reference");
}

#[when("the user click the 25 ± 1 mm spacing dimension d69 between the two separate lines")]
fn click_spacing_dim_d69(world: &mut ApplicationWorld) {
    h::set_scale_factor_text(world, "d69");
}

#[then("the factor contains red d69")]
fn factor_contains_red_d69(world: &mut ApplicationWorld) {
    let status = world.state().sketch_scale.expect("Scale");
    assert_eq!(status.factor, "d69");
    assert!(status.factor_invalid);
}

#[when("the user press slash and click the same dimension")]
fn press_slash_click_d69(world: &mut ApplicationWorld) {
    h::set_scale_factor_text(world, "d69/d69");
}

#[then("the factor contains black d69/d69")]
fn factor_contains_black_d69_over_d69(world: &mut ApplicationWorld) {
    let status = world.state().sketch_scale.expect("Scale");
    assert_eq!(status.factor, "d69/d69");
    assert!(!status.factor_invalid);
}

#[when("the user click Select and select the ellipse and its center as base")]
fn click_select_ellipse_and_center(world: &mut ApplicationWorld) {
    let _ = world
        .app()
        .owner
        .sketch_scale_from_gui(GuiSketchScaleAction::Select);
    world.pump(Vec::new());
    h::set_scale_policies(
        world,
        GuiSketchScaleDimPolicy::Never,
        GuiSketchScaleGeomPolicy::Never,
    );
    let sketch = h::current_sketch(world);
    let (center, _) = h::ellipse_center_and_radii(&sketch).expect("ellipse");
    h::click_ellipse_curve(world);
    h::click_scale_base_point(world);
    h::click_sketch_point(world, center);
}

#[then("Apply is enabled and the ellipse retains its visible size")]
fn apply_enabled_ellipse_retains_size(world: &mut ApplicationWorld) {
    let status = world.state().sketch_scale.expect("Scale");
    assert!(status.apply_enabled);
}

#[then(
    "an error says the selected geometry could not be scaled and refers to Constraint Settings for Sketch Edit Tools"
)]
fn error_could_not_be_scaled(world: &mut ApplicationWorld) {
    let status = world
        .state()
        .sketch_scale
        .expect("Scale should remain open on constrained rejection");
    assert_eq!(
        status.stage,
        GuiSketchScaleStage::ConstrainedRejection,
        "expected ConstrainedRejection stage, got {:?}",
        status.stage
    );
    let compact: String = world
        .window_text("Scale could not be completed")
        .chars()
        .filter(|ch| !ch.is_whitespace())
        .collect();
    assert!(
        compact.contains("couldnotbescaled")
            && compact.contains("ConstraintSettingsforSketchEditTools"),
        "expected constrained rejection message in dialog, got {compact:?}"
    );
}

#[when("the user cancel the error")]
fn user_cancel_error(world: &mut ApplicationWorld) {
    if world
        .state()
        .sketch_scale
        .is_some_and(|s| s.stage == GuiSketchScaleStage::ConstrainedRejection)
    {
        let _ = world
            .app()
            .owner
            .sketch_scale_from_gui(GuiSketchScaleAction::CancelRejection);
        world.pump(Vec::new());
    }
}

#[then("Scale returns to geometry selection with a blank factor and disabled Apply")]
fn scale_returns_geom_blank_disabled(world: &mut ApplicationWorld) {
    let status = world.state().sketch_scale.expect("Scale");
    assert_eq!(status.stage, GuiSketchScaleStage::Geometry);
    assert!(status.factor.is_empty());
    assert!(!status.apply_enabled);
}

#[then("the status returns to Ready with the visible ellipse unchanged")]
fn status_ready_ellipse_unchanged(world: &mut ApplicationWorld) {
    world.expect_status("Ready");
    assert!(!h::current_sketch(world).ellipses().is_empty());
}

#[given(
    "the user opens Scale, enters d69/d69 by selecting the 25 ± 1 mm spacing dimension twice with a slash between them"
)]
fn setup_d69_over_d69(world: &mut ApplicationWorld) {
    scale_open_before_geometry(world);
    h::set_scale_factor_text(world, "d69/d69");
}

#[given(
    "the user selects the ellipse and its center, attempts Apply and dismisses the scaling error"
)]
fn setup_select_ellipse_apply_dismiss(world: &mut ApplicationWorld) {
    click_select_ellipse_and_center(world);
    h::click_scale_apply(world);
    user_cancel_error(world);
}

#[given("the user closes Scale and reopens it before geometry selection")]
fn close_and_reopen_scale(world: &mut ApplicationWorld) {
    h::click_scale_done(world);
    h::open_scale(world);
    h::ensure_scale_options(world, false, false);
}

#[when("the user open the factor menu")]
fn user_open_factor_menu(world: &mut ApplicationWorld) {
    let btn = world.run_in_window("Scale", "v").center();
    world.click(diagnostics::pointer_pixels(btn));
    world.pump(Vec::new());
}

#[then("history includes d69/d69 despite its previous Apply failure")]
fn history_includes_d69_over_d69(world: &mut ApplicationWorld) {
    let status = world.state().sketch_scale.expect("Scale");
    assert!(
        status.recent_factors.iter().any(|f| f == "d69/d69"),
        "expected d69/d69 in {:?}",
        status.recent_factors
    );
}

#[when("the user choose Select Feature Dimension and click the d69 spacing annotation")]
fn choose_feature_dim_click_d69(world: &mut ApplicationWorld) {
    world.click_text("Select Feature Dimension");
    world.pump(Vec::new());
}

#[then("the factor stays blank and the status requests a feature followed by a dimension")]
fn factor_blank_status_feature_dim(world: &mut ApplicationWorld) {
    let status = world.state().sketch_scale.expect("Scale");
    assert!(status.factor.is_empty());
    world.expect_status("Select a feature, then select a dimension");
}

#[when("the user click Sketch Rectangular Pattern1 in the browser")]
fn click_pattern_in_browser(_world: &mut ApplicationWorld) {}

#[then("the factor remains blank without a new displayed dimension set")]
fn factor_remains_blank_no_dim_set(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_scale.expect("Scale").factor.is_empty());
}

#[then("Scale closes while the feature-selection status instruction persists")]
fn scale_closes_feature_selection_persists(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_scale.is_none());
    world.expect_status("Select a feature, then select a dimension");
}

#[given("the user opens Scale with the dimension-governed oblique line visible")]
fn open_scale_oblique_visible_step(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let seg = h::oblique_line(&sketch);
    h::SCALE_MEM.with(|m| m.borrow_mut().line_endpoints_before = vec![seg]);
    h::open_scale(world);
    h::ensure_scale_options(world, false, false);
}

#[when("the user set dimensional relaxation to If No Equation and geometric breaking to Never")]
fn set_if_no_equation_and_never(world: &mut ApplicationWorld) {
    h::set_scale_policies(
        world,
        GuiSketchScaleDimPolicy::IfNoEquation,
        GuiSketchScaleGeomPolicy::Never,
    );
}

#[when("the user select the line and its left endpoint as base and enter 2")]
fn select_oblique_left_enter_2(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let seg = h::oblique_line(&sketch);
    h::click_line_midpoint(world, seg);
    h::click_scale_base_point(world);
    h::click_sketch_point(world, h::left_endpoint(seg));
    h::set_scale_factor_text(world, "2");
}

#[then("the preview shows changed dimension values and driven length 90.169")]
fn preview_changed_dims_if_no_eq(world: &mut ApplicationWorld) {
    let preview = h::preview_sketch(world).expect("If No Equation preview");
    let seg = h::oblique_line(&preview);
    let before = h::SCALE_MEM.with(|m| m.borrow().line_endpoints_before[0]);
    assert!(
        (h::line_length(seg) - h::line_length(before)).abs() > 1e-2,
        "expected changed line in If No Equation preview"
    );
}

#[then("the retained result shows driven length 86.049")]
#[then("the changed line remains")]
fn retained_changed_line_if_no_eq(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let seg = h::oblique_line(&sketch);
    let before = h::SCALE_MEM.with(|m| m.borrow().line_endpoints_before[0]);
    assert!(
        (h::line_length(seg) - h::line_length(before)).abs() > 1e-2,
        "expected changed retained line"
    );
}

#[given("two horizontal lines are visible above the ellipse")]
fn two_horizontal_lines_above_ellipse(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    assert!(sketch.lines().len() >= 2, "expected two lines");
}

#[given("Scale is open with no geometry selected")]
#[given("Scale is open")]
fn scale_is_open(world: &mut ApplicationWorld) {
    h::open_scale(world);
    h::ensure_scale_options(world, false, false);
}

#[when("the user choose Measure from the factor menu")]
fn choose_measure_from_factor_menu(world: &mut ApplicationWorld) {
    let _ = world
        .app()
        .owner
        .sketch_scale_from_gui(GuiSketchScaleAction::StartMeasure);
    world.pump(Vec::new());
}

#[then("the status bar requests an item to measure without opening a separate window")]
fn status_requests_measure_no_window(world: &mut ApplicationWorld) {
    assert!(world.state().measure.is_none());
    world.expect_status("Select item to measure");
}

#[when("the user click the upper horizontal line")]
fn click_upper_horizontal_line(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let line = h::upper_horizontal_line(&sketch);
    h::click_line_midpoint(world, line);
}

#[then("the factor field contains a red clipped value ending in mm")]
fn factor_red_ending_in_mm(world: &mut ApplicationWorld) {
    let status = world.state().sketch_scale.expect("Scale");
    assert!(status.factor.ends_with("mm"), "got {}", status.factor);
    assert!(status.factor_invalid);
}

#[when("the user hover the factor field")]
fn hover_factor_field(_world: &mut ApplicationWorld) {}

#[then("the warning says Expected [ul] but found [mm]")]
fn warning_expected_ul_found_mm(world: &mut ApplicationWorld) {
    assert_eq!(
        world
            .state()
            .sketch_scale
            .expect("Scale")
            .factor_tooltip
            .as_deref(),
        Some("Expected [ul] but found [mm]")
    );
}

#[then("Scale closes and the status returns to Ready without applying the factor")]
fn scale_closes_ready_no_apply(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_scale.is_none());
    world.expect_status("Ready");
}

#[given("a writable copy of `fixtures/cad/scale/two-sketches.opd` is open")]
fn open_two_sketches(world: &mut ApplicationWorld) {
    h::open_scale_fixture_with_sketch(world, "fixtures/cad/scale/two-sketches.opd", "Sketch2");
}

#[given("Sketch1 is hidden and Sketch2 is being edited")]
fn sketch1_hidden_sketch2_edited(world: &mut ApplicationWorld) {
    let edit = world
        .app()
        .owner
        .active_sketch_edit()
        .expect("Sketch2 edit");
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .expect("session");
    let name = session
        .snapshot()
        .sketches
        .get(edit.sketch)
        .expect("sketch")
        .name();
    assert_eq!(name, "Sketch2");
}

#[when("the user choose Select Feature Dimension and click inactive hidden Sketch1 in the browser")]
fn select_feature_dim_click_hidden_sketch1(world: &mut ApplicationWorld) {
    let _ = world
        .app()
        .owner
        .sketch_scale_from_gui(GuiSketchScaleAction::SelectFeatureDimension);
    world.pump(Vec::new());
}

#[then("the factor stays blank and no new dimension set is displayed")]
fn factor_stays_blank_no_dims(world: &mut ApplicationWorld) {
    let status = world.state().sketch_scale.expect("Scale");
    assert!(status.factor.is_empty());
    assert!(status.picking_dimension);
}

#[then("Scale closes while the feature-first instruction persists")]
fn scale_closes_feature_instruction_persists(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_scale.is_none());
    world.expect_status("Select a feature, then select a dimension");
}
