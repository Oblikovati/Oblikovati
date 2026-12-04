// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for `features/sketch/scale` scenarios 09-13, 15-17, and 29 (ellipse, numeric base, expressions, Measure unit mismatch, feature dimension picker).
use super::scale_helpers as h;
use super::{ApplicationWorld, diagnostics};
use crate::work_sketch::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiPreciseMode, GuiPrecisePoint, GuiSketchScaleAction, GuiSketchScaleStage};

fn remember_ellipse(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (center, radii) = h::ellipse_center_and_radii(&sketch).expect("ellipse");
    h::SCALE_MEM.with(|m| {
        let mut m = m.borrow_mut();
        m.ellipse_center_before = Some(center);
        m.ellipse_radii_before = Some(radii);
    });
}

#[given("Scale opens with Precise Input on and optimization off")]
fn scale_opens_precise_on_opt_off(world: &mut ApplicationWorld) {
    remember_ellipse(world);
    h::open_scale(world);
    h::ensure_scale_options(world, true, false);
}

#[when("optimization is enabled and the ellipse is selected")]
fn enable_opt_and_select_ellipse(world: &mut ApplicationWorld) {
    h::set_scale_checkbox(world, "OptimizeforSingleSelection", true);
    h::click_ellipse_curve(world);
}

#[then("Scale advances to Base Point and displays its precise X/Y toolbar")]
fn advances_to_base_point_and_precise(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_scale.expect("Scale").stage,
        GuiSketchScaleStage::BasePoint
    );
    assert!(world.state().precise_target.is_some());
    assert!(diagnostics::window_geometry("Precise Input").is_some());
}

#[then("Scale Factor stays blank and Apply stays disabled")]
fn factor_blank_apply_disabled(world: &mut ApplicationWorld) {
    let status = world.state().sketch_scale.expect("Scale");
    assert!(status.factor.is_empty());
    assert!(!status.apply_enabled);
}

#[when("Escape is pressed before accepting a base point")]
fn escape_before_base_point(world: &mut ApplicationWorld) {
    h::press_escape(world);
}

#[then("Scale and its toolbar close and Ready returns")]
fn scale_and_toolbar_close_ready(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_scale.is_none());
    assert!(world.state().precise_target.is_none());
    world.expect_status("Ready");
}

#[then("the ellipse retains its prior visible location")]
fn ellipse_retains_location(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (c, r) = h::ellipse_center_and_radii(&sketch).expect("ellipse");
    let (bc, br) = h::SCALE_MEM.with(|m| {
        let m = m.borrow();
        (
            m.ellipse_center_before.expect("center"),
            m.ellipse_radii_before.expect("radii"),
        )
    });
    h::assert_close(c[0], bc[0], 1e-4, "center x");
    h::assert_close(c[1], bc[1], 1e-4, "center y");
    h::assert_close(r[0], br[0], 1e-4, "major");
    h::assert_close(r[1], br[1], 1e-4, "minor");
}

#[given("Scale has Precise Input and optimized selection enabled")]
fn scale_precise_and_opt_enabled(world: &mut ApplicationWorld) {
    remember_ellipse(world);
    h::open_scale(world);
    h::ensure_scale_options(world, true, true);
}

#[when("the ellipse and its visible center are selected")]
fn select_ellipse_and_center(world: &mut ApplicationWorld) {
    let center = h::SCALE_MEM.with(|m| m.borrow().ellipse_center_before.expect("center"));
    h::click_ellipse_curve(world);
    if world.state().sketch_scale.expect("Scale").stage == GuiSketchScaleStage::Geometry {
        h::click_scale_base_point(world);
    }
    h::click_sketch_point(world, center);
}

#[then("the initial factor is selected zero and the ellipse outline is absent in preview")]
fn initial_factor_zero_ellipse_absent_in_preview(world: &mut ApplicationWorld) {
    let status = world.state().sketch_scale.expect("Scale");
    assert_eq!(status.factor, "0");
    let preview = h::preview_sketch(world).expect("zero preview");
    assert!(
        preview.ellipses().is_empty(),
        "ellipse outline should be absent in zero preview"
    );
}

#[when("1 is entered")]
fn enter_1(world: &mut ApplicationWorld) {
    h::set_scale_factor_text(world, "1");
}

#[then("the ellipse preview appears at its original visible size and position")]
fn ellipse_preview_original(world: &mut ApplicationWorld) {
    let preview = h::preview_sketch(world).expect("factor 1 preview");
    let (c, r) = h::ellipse_center_and_radii(&preview).expect("preview ellipse");
    let (bc, br) = h::SCALE_MEM.with(|m| {
        let m = m.borrow();
        (
            m.ellipse_center_before.expect("center"),
            m.ellipse_radii_before.expect("radii"),
        )
    });
    h::assert_close(c[0], bc[0], 1e-4, "preview center x");
    h::assert_close(r[0], br[0], 1e-4, "preview major");
}

#[then("no question or error appears")]
fn no_question_or_error(world: &mut ApplicationWorld) {
    let status = world
        .state()
        .sketch_scale
        .expect("Scale should remain open after applying factor 1");
    assert!(
        !matches!(
            status.stage,
            GuiSketchScaleStage::ConfirmDimRelax
                | GuiSketchScaleStage::ConfirmGeomRemove
                | GuiSketchScaleStage::ConstrainedRejection
        ),
        "unexpected constraint prompt or rejection stage: {:?}",
        status.stage
    );
    assert!(diagnostics::window_geometry("Relax Dimensions").is_none());
    assert!(diagnostics::window_geometry("Remove Constraints").is_none());
    assert!(diagnostics::window_geometry("Scale could not be completed").is_none());
}

#[then("the factor clears and Apply becomes disabled while Scale stays open")]
fn factor_clears_apply_disabled_scale_open(world: &mut ApplicationWorld) {
    let status = world.state().sketch_scale.expect("Scale stays open");
    assert!(status.factor.is_empty());
    assert!(!status.apply_enabled);
}

#[then("Ready returns with the ellipse visible")]
fn ready_returns_ellipse_visible(world: &mut ApplicationWorld) {
    world.expect_status("Ready");
    assert!(!h::current_sketch(world).ellipses().is_empty());
}

#[given("Scale is open with the ellipse selected and the origin region chosen as base")]
fn scale_ellipse_selected_origin_base(world: &mut ApplicationWorld) {
    remember_ellipse(world);
    h::open_scale(world);
    h::ensure_scale_options(world, false, true);
    h::click_ellipse_curve(world);
    h::click_sketch_point(world, [0.0, 0.0]);
}

#[when("minus and 1 are entered separately")]
fn minus_and_1_separately(world: &mut ApplicationWorld) {
    h::set_scale_factor_text(world, "-");
    assert!(world.state().sketch_scale.expect("Scale").factor_invalid);
    h::set_scale_factor_text(world, "-1");
}

#[then("Scale Factor shows red negative one and Apply is disabled")]
fn factor_red_neg_one_disabled(world: &mut ApplicationWorld) {
    let status = world.state().sketch_scale.expect("Scale");
    assert_eq!(status.factor, "-1");
    assert!(status.factor_invalid);
    assert!(!status.apply_enabled);
}

#[then("the original ellipse outline remains visible")]
fn original_ellipse_remains_visible(world: &mut ApplicationWorld) {
    ellipse_retains_location(world);
}

#[when("disabled Apply is clicked")]
fn disabled_apply_clicked(world: &mut ApplicationWorld) {
    let _ = world
        .app()
        .owner
        .sketch_scale_from_gui(GuiSketchScaleAction::Apply);
    world.pump(Vec::new());
}

#[then("the red field remains without a popup or visible commit")]
fn red_field_remains(world: &mut ApplicationWorld) {
    let status = world.state().sketch_scale.expect("Scale");
    assert_eq!(status.factor, "-1");
    assert!(status.factor_invalid);
    assert_eq!(status.stage, GuiSketchScaleStage::Factor);
}

#[then("Scale closes and Ready returns")]
fn scale_closes_ready_returns(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_scale.is_none());
    world.expect_status("Ready");
}

#[when("the ellipse is selected and the origin region is chosen as base")]
fn select_ellipse_origin_base(world: &mut ApplicationWorld) {
    h::click_ellipse_curve(world);
    if world.state().sketch_scale.expect("Scale").stage == GuiSketchScaleStage::Geometry {
        h::click_scale_base_point(world);
    }
    h::click_sketch_point(world, [0.0, 0.0]);
}

#[then("the preview ellipse is enlarged and its center moves up and right in this view")]
fn preview_ellipse_enlarged_and_displaced(world: &mut ApplicationWorld) {
    let preview = h::preview_sketch(world).expect("preview");
    let (c, r) = h::ellipse_center_and_radii(&preview).expect("preview ellipse");
    let (bc, br) = h::SCALE_MEM.with(|m| {
        let m = m.borrow();
        (
            m.ellipse_center_before.expect("center"),
            m.ellipse_radii_before.expect("radii"),
        )
    });
    assert!(r[0] > br[0] * 1.5, "expected enlarged ellipse");
    assert!(
        c[0] > bc[0] + 0.5 && c[1] > bc[1] + 0.5,
        "expected center up and right"
    );
}

#[when("Apply and then Done are clicked")]
fn apply_then_done(world: &mut ApplicationWorld) {
    h::click_scale_apply(world);
    h::click_scale_done(world);
}

#[then("the enlarged displaced ellipse remains without a question or error")]
#[then("the enlarged displaced ellipse remains")]
fn enlarged_displaced_ellipse_remains(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (c, r) = h::ellipse_center_and_radii(&sketch).expect("ellipse");
    let (bc, br) = h::SCALE_MEM.with(|m| {
        let m = m.borrow();
        (
            m.ellipse_center_before.expect("center"),
            m.ellipse_radii_before.expect("radii"),
        )
    });
    h::assert_close(r[0], br[0] * 2.0, 1e-4, "doubled major");
    h::assert_close(c[0], bc[0] * 2.0, 1e-4, "displaced center x");
    h::assert_close(c[1], bc[1] * 2.0, 1e-4, "displaced center y");
}

#[then("the original visible ellipse size and center return")]
#[then("the original visible ellipse returns")]
#[then("the original visible ellipse size returns")]
fn original_ellipse_returns(world: &mut ApplicationWorld) {
    ellipse_retains_location(world);
}

#[given("the user opens Scale, enables Precise Input and optimization, and selects the ellipse")]
fn open_scale_precise_opt_select_ellipse(world: &mut ApplicationWorld) {
    remember_ellipse(world);
    h::open_scale(world);
    h::ensure_scale_options(world, true, true);
    h::click_ellipse_curve(world);
}

#[when("0 is entered in X then Tab then 0 in Y then Return")]
fn enter_0_tab_0_return(world: &mut ApplicationWorld) {
    let _ = world.app().owner.precise_point_from_gui(&GuiPrecisePoint {
        first: "0".into(),
        second: "0".into(),
        mode: GuiPreciseMode::XAndY,
        relative: false,
    });
    world.pump(Vec::new());
}

#[then("the base is accepted without a question or error")]
fn base_accepted_no_error(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sketch_scale.expect("Scale").stage,
        GuiSketchScaleStage::Factor
    );
}

#[then("Scale Factor is selected zero and Apply is enabled")]
fn factor_selected_zero_apply_enabled(world: &mut ApplicationWorld) {
    let status = world.state().sketch_scale.expect("Scale");
    assert_eq!(status.factor, "0");
    assert!(status.apply_enabled);
}

#[when("factor 2 is entered and Apply then Done are clicked")]
fn factor_2_apply_done(world: &mut ApplicationWorld) {
    h::set_scale_factor_text(world, "2");
    h::click_scale_apply(world);
    h::click_scale_done(world);
}

#[given("the user opens Scale and selects the ellipse and its center")]
#[given("the user opens Scale and selects the ellipse and its visible center")]
fn open_scale_select_ellipse_and_center(world: &mut ApplicationWorld) {
    remember_ellipse(world);
    h::open_scale(world);
    h::ensure_scale_options(world, false, false);
    select_ellipse_and_center(world);
}

#[when("2 then slash are entered")]
fn enter_2_then_slash(world: &mut ApplicationWorld) {
    h::set_scale_factor_text(world, "2");
    h::set_scale_factor_text(world, "2/");
}

#[then("the incomplete expression is red and Apply is disabled")]
fn incomplete_expr_red_disabled(world: &mut ApplicationWorld) {
    let status = world.state().sketch_scale.expect("Scale");
    assert!(status.factor_invalid);
    assert!(!status.apply_enabled);
}

#[when("the final 2 is entered")]
fn enter_final_2(world: &mut ApplicationWorld) {
    h::set_scale_factor_text(world, "2/2");
}

#[then("2/2 is normal, Apply is enabled and the preview has the original visible size")]
fn two_over_two_normal_preview_original(world: &mut ApplicationWorld) {
    let status = world.state().sketch_scale.expect("Scale");
    assert_eq!(status.factor, "2/2");
    assert!(!status.factor_invalid);
    assert!(status.apply_enabled);
    ellipse_preview_original(world);
}

#[when("the factor menu is opened")]
fn open_factor_menu(world: &mut ApplicationWorld) {
    let btn = world.run_in_window("Scale", "v").center();
    world.click(diagnostics::pointer_pixels(btn));
    world.pump(Vec::new());
}

#[then("Measure, Select Feature Dimension, Parameters and recent values are offered")]
fn factor_menu_offers_items(world: &mut ApplicationWorld) {
    world.expect_text("Measure");
    world.expect_text("Select Feature Dimension");
    world.expect_text("Parameters");
}

#[then("the menu closes while Scale retains 2/2")]
fn menu_closes_retains_2_over_2(world: &mut ApplicationWorld) {
    let _ = world
        .app()
        .owner
        .sketch_scale_from_gui(GuiSketchScaleAction::DismissFactorMenu);
    world.pump(Vec::new());
    let status = world.state().sketch_scale.expect("Scale");
    assert_eq!(status.factor, "2/2");
}

#[then("a tooltip reports factor 1.000 ul and the status requests a dimension reference")]
fn tooltip_1_ul_status_dim_ref(world: &mut ApplicationWorld) {
    let status = world.state().sketch_scale.expect("Scale");
    assert_eq!(status.factor_tooltip.as_deref(), Some("1.000 ul"));
    world.expect_status("Select a dimension reference");
}

#[then("the field remains 2/2")]
fn field_remains_2_over_2(world: &mut ApplicationWorld) {
    assert_eq!(world.state().sketch_scale.expect("Scale").factor, "2/2");
}

#[then("Scale closes without a visibly changed ellipse")]
fn scale_closes_ellipse_unchanged(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_scale.is_none());
    ellipse_retains_location(world);
}

#[when("2 then slash then 1 are entered separately")]
fn enter_2_slash_1_separately(world: &mut ApplicationWorld) {
    h::set_scale_factor_text(world, "2");
    h::set_scale_factor_text(world, "2/");
    assert!(!world.state().sketch_scale.expect("Scale").apply_enabled);
    h::set_scale_factor_text(world, "2/1");
}

#[then("incomplete 2/ disables Apply and complete 2/1 enables it")]
fn incomplete_disables_complete_enables(world: &mut ApplicationWorld) {
    let status = world.state().sketch_scale.expect("Scale");
    assert_eq!(status.factor, "2/1");
    assert!(status.apply_enabled);
}

#[then("the completed expression previews an enlarged ellipse")]
fn completed_expr_previews_enlarged(world: &mut ApplicationWorld) {
    let preview = h::preview_sketch(world).expect("preview");
    let (_, r) = h::ellipse_center_and_radii(&preview).expect("preview ellipse");
    let br = h::SCALE_MEM.with(|m| m.borrow().ellipse_radii_before.expect("radii"));
    h::assert_close(r[0], br[0] * 2.0, 1e-4, "preview 2/1 major");
}

#[then("the factor clears without a question or error and geometry selection resumes")]
fn factor_clears_geom_resumes(world: &mut ApplicationWorld) {
    let status = world.state().sketch_scale.expect("Scale");
    assert!(status.factor.is_empty());
    assert_eq!(status.stage, GuiSketchScaleStage::Geometry);
}

#[then("the enlarged ellipse remains")]
fn enlarged_ellipse_remains(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (_, r) = h::ellipse_center_and_radii(&sketch).expect("ellipse");
    let br = h::SCALE_MEM.with(|m| m.borrow().ellipse_radii_before.expect("radii"));
    h::assert_close(r[0], br[0] * 2.0, 1e-4, "enlarged major");
}
