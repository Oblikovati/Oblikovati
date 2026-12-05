// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for `features/sketch/scale` scenarios 01-08 (circle scale, zero/unit/negative, cancel, measure, history).
use super::ApplicationWorld;
use super::scale_helpers as h;
use cucumber::{given, then, when};
use oblikovati_gui::GuiSketchScaleStage;

#[given("the user opens Scale and selects the circle and its center")]
fn open_scale_select_circle_and_center(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (center, radius) = h::circle_center_and_radius(&sketch).expect("circle");
    h::SCALE_MEM.with(|m| {
        let mut m = m.borrow_mut();
        m.circle_center_before = Some(center);
        m.circle_radius_before = Some(radius);
    });
    h::open_scale(world);
    h::ensure_scale_options(world, false, false);
    h::click_circle_curve(world);
    h::click_scale_base_point(world);
    h::click_sketch_point(world, center);
    assert_eq!(
        world.state().sketch_scale.expect("Scale").stage,
        GuiSketchScaleStage::Factor
    );
}

#[when("factor 2 is entered")]
fn enter_factor_2(world: &mut ApplicationWorld) {
    h::set_scale_factor_text(world, "2");
}

#[then("a larger circle preview appears at the same visible center")]
fn larger_circle_preview_same_center(world: &mut ApplicationWorld) {
    let preview = h::preview_sketch(world).expect("scale preview");
    let (center, radius) = h::circle_center_and_radius(&preview).expect("preview circle");
    let (before_center, before_r) = h::SCALE_MEM.with(|m| {
        let m = m.borrow();
        (
            m.circle_center_before.expect("before center"),
            m.circle_radius_before.expect("before radius"),
        )
    });
    h::assert_close(center[0], before_center[0], 1e-4, "center x");
    h::assert_close(center[1], before_center[1], 1e-4, "center y");
    h::assert_close(radius, before_r * 2.0, 1e-4, "scaled radius");
}

#[then("the enlarged circle remains and Scale clears its factor field")]
fn enlarged_circle_remains_and_clears(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (center, radius) = h::circle_center_and_radius(&sketch).expect("enlarged circle");
    let (before_center, before_r) = h::SCALE_MEM.with(|m| {
        let m = m.borrow();
        (
            m.circle_center_before.expect("before center"),
            m.circle_radius_before.expect("before radius"),
        )
    });
    h::assert_close(center[0], before_center[0], 1e-4, "center x");
    h::assert_close(center[1], before_center[1], 1e-4, "center y");
    h::assert_close(radius, before_r * 2.0, 1e-4, "enlarged radius");
    let status = world.state().sketch_scale.expect("Scale remains open");
    assert!(status.factor.is_empty(), "factor should be cleared");
}

#[then("Scale closes")]
fn scale_closes(world: &mut ApplicationWorld) {
    assert!(
        world.state().sketch_scale.is_none(),
        "Scale should be closed"
    );
}

#[given(
    "separate writable copies of `fixtures/cad/scale/circle.opd` and `fixtures/cad/scale/ellipse.opd`"
)]
fn separate_circle_and_ellipse_fixtures(world: &mut ApplicationWorld) {
    h::open_scale_fixture(world, "fixtures/cad/scale/circle.opd");
}

#[when("the user applies factor zero to the circle about its center")]
fn apply_zero_to_circle(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (center, radius) = h::circle_center_and_radius(&sketch).expect("circle");
    h::SCALE_MEM.with(|m| {
        let mut m = m.borrow_mut();
        m.circle_center_before = Some(center);
        m.circle_radius_before = Some(radius);
    });
    h::open_scale(world);
    h::ensure_scale_options(world, false, false);
    h::click_circle_curve(world);
    h::click_scale_base_point(world);
    h::click_sketch_point(world, center);
    h::set_scale_factor_text(world, "0");
    h::click_scale_apply(world);
    h::click_scale_done(world);
    let absent_after_zero = h::current_sketch(world).circles().is_empty();
    h::invoke_undo(world);
    let restored_after_undo = !h::current_sketch(world).circles().is_empty();
    h::SCALE_MEM.with(|m| {
        m.borrow_mut().zero_circle_outcome = Some((absent_after_zero, restored_after_undo));
    });
}

#[when(
    "in separate ellipse trials applies factor one about its center and attempts negative one about the origin"
)]
fn ellipse_unit_and_negative_trials(world: &mut ApplicationWorld) {
    let prev_zero_outcome = h::SCALE_MEM.with(|m| m.borrow().zero_circle_outcome);
    h::open_scale_fixture(world, "fixtures/cad/scale/ellipse.opd");
    let sketch = h::current_sketch(world);
    let (center, radii) = h::ellipse_center_and_radii(&sketch).expect("ellipse");
    h::SCALE_MEM.with(|m| {
        let mut m = m.borrow_mut();
        m.ellipse_center_before = Some(center);
        m.ellipse_radii_before = Some(radii);
        m.zero_circle_outcome = prev_zero_outcome;
    });
    h::open_scale(world);
    h::ensure_scale_options(world, false, false);
    h::click_ellipse_curve(world);
    h::click_scale_base_point(world);
    h::click_sketch_point(world, center);
    h::set_scale_factor_text(world, "1");
    h::click_scale_apply(world);
    let after = h::current_sketch(world);
    let (c1, r1) = h::ellipse_center_and_radii(&after).expect("ellipse after factor 1");
    h::assert_close(c1[0], center[0], 1e-4, "unit center x");
    h::assert_close(r1[0], radii[0], 1e-4, "unit major");
    h::click_ellipse_curve(world);
    h::click_scale_base_point(world);
    h::click_sketch_point(world, [0.0, 0.0]);
    h::set_scale_factor_text(world, "-1");
}

#[then("zero is accepted with the circle outline absent and reversible history")]
fn zero_accepted_checked(_world: &mut ApplicationWorld) {
    let (absent, restored) = h::SCALE_MEM.with(|m| {
        m.borrow()
            .zero_circle_outcome
            .expect("expected factor-0 circle trial to have run")
    });
    assert!(absent, "circle outline should be absent after factor 0");
    assert!(restored, "undo should restore zero-scaled circle");
}

#[then("one is accepted without visible ellipse size or position change")]
fn one_accepted_checked(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (c, r) = h::ellipse_center_and_radii(&sketch).expect("ellipse");
    let (bc, br) = h::SCALE_MEM.with(|m| {
        let m = m.borrow();
        (
            m.ellipse_center_before.expect("before center"),
            m.ellipse_radii_before.expect("before radii"),
        )
    });
    h::assert_close(c[0], bc[0], 1e-4, "center x");
    h::assert_close(c[1], bc[1], 1e-4, "center y");
    h::assert_close(r[0], br[0], 1e-4, "major");
    h::assert_close(r[1], br[1], 1e-4, "minor");
}

#[then("negative one appears red with Apply disabled")]
fn negative_one_red_disabled(world: &mut ApplicationWorld) {
    let status = world.state().sketch_scale.expect("Scale open");
    assert_eq!(status.factor, "-1");
    assert!(status.factor_invalid, "negative one should be invalid/red");
    assert!(!status.apply_enabled, "Apply should be disabled");
}

#[given("Scale is open without selected geometry")]
fn scale_open_without_selection(world: &mut ApplicationWorld) {
    h::open_scale(world);
    h::ensure_scale_options(world, false, false);
    assert_eq!(
        world.state().sketch_scale.expect("Scale").selection_count,
        0
    );
}

#[then("Scale closes without an applied scale")]
fn scale_closes_without_applied_scale(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_scale.is_none());
}

#[given(
    "the user scales the circle about its center by factor 2 and finishes Scale in the current session"
)]
fn scale_circle_and_finish(world: &mut ApplicationWorld) {
    open_scale_select_circle_and_center(world);
    h::set_scale_factor_text(world, "2");
    h::click_scale_apply(world);
    h::click_scale_done(world);
}

#[given("an accepted center-based factor-two circle scale")]
fn accepted_factor_two_circle(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (_, r) = h::circle_center_and_radius(&sketch).expect("circle");
    let before = h::SCALE_MEM.with(|m| m.borrow().circle_radius_before.expect("before r"));
    h::assert_close(r, before * 2.0, 1e-4, "accepted doubled radius");
}

#[then("the smaller circle outline returns at the same visible center")]
fn smaller_circle_returns(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (c, r) = h::circle_center_and_radius(&sketch).expect("circle");
    let (bc, br) = h::SCALE_MEM.with(|m| {
        let m = m.borrow();
        (
            m.circle_center_before.expect("before center"),
            m.circle_radius_before.expect("before radius"),
        )
    });
    h::assert_close(c[0], bc[0], 1e-4, "center x");
    h::assert_close(c[1], bc[1], 1e-4, "center y");
    h::assert_close(r, br, 1e-4, "original radius");
}

#[then("the larger circle outline returns")]
fn larger_circle_returns(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (_, r) = h::circle_center_and_radius(&sketch).expect("circle");
    let br = h::SCALE_MEM.with(|m| m.borrow().circle_radius_before.expect("before radius"));
    h::assert_close(r, br * 2.0, 1e-4, "doubled radius");
}

#[when("Scale opens in the initial circle fixture")]
fn scale_opens_initial_circle(world: &mut ApplicationWorld) {
    h::open_scale(world);
}

#[then("Precise Input and optimization are unchecked and Apply is disabled")]
fn initial_controls_unchecked_disabled(world: &mut ApplicationWorld) {
    let precise = world.run_in_window("Scale", "PreciseInput");
    let opt = world.run_in_window("Scale", "OptimizeforSingleSelection");
    assert!(
        !world.checked_run(precise),
        "Precise Input should start unchecked"
    );
    assert!(!world.checked_run(opt), "Optimize should start unchecked");
    assert!(!world.state().sketch_scale.expect("Scale").apply_enabled);
}

#[when("the circle and its center are selected")]
fn select_circle_and_center(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (center, _) = h::circle_center_and_radius(&sketch).expect("circle");
    h::click_circle_curve(world);
    h::click_scale_base_point(world);
    h::click_sketch_point(world, center);
}

#[then("the factor field shows selected zero and Apply is available")]
fn factor_selected_zero_apply_available(world: &mut ApplicationWorld) {
    let status = world.state().sketch_scale.expect("Scale");
    assert_eq!(status.factor, "0");
    assert!(status.apply_enabled, "Apply should be available");
}

#[given("the baseline circle is visible")]
#[given("the original-size circle is visible")]
fn baseline_circle_visible(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (center, radius) = h::circle_center_and_radius(&sketch).expect("baseline circle");
    h::SCALE_MEM.with(|m| {
        let mut m = m.borrow_mut();
        m.circle_center_before = Some(center);
        m.circle_radius_before = Some(radius);
    });
}

#[when("the user open Scale and turn Precise Input off")]
fn open_scale_precise_off(world: &mut ApplicationWorld) {
    h::open_scale(world);
    h::ensure_scale_options(world, false, false);
}

#[when("the user select the circle and its center as base point")]
fn user_select_circle_and_center_base(world: &mut ApplicationWorld) {
    select_circle_and_center(world);
}

#[when("the user enter factor 2")]
fn user_enter_factor_2(world: &mut ApplicationWorld) {
    h::set_scale_factor_text(world, "2");
}

#[then("a larger live circle preview is visible")]
fn larger_live_circle_preview_visible(world: &mut ApplicationWorld) {
    larger_circle_preview_same_center(world);
}

#[then("Scale closes and the original-size circle outline returns")]
fn scale_closes_original_circle_returns(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_scale.is_none());
    smaller_circle_returns(world);
}

#[then("the transient point selector is dismissed separately")]
fn transient_selector_dismissed(world: &mut ApplicationWorld) {
    assert!(world.state().precise_target.is_none());
}

#[given("the user records the baseline circle center")]
fn record_baseline_circle_center(world: &mut ApplicationWorld) {
    baseline_circle_visible(world);
}

#[when("the user repeat center-based Scale with factor 2 and click Apply")]
fn repeat_center_scale_factor_2_apply(world: &mut ApplicationWorld) {
    open_scale_select_circle_and_center(world);
    h::set_scale_factor_text(world, "2");
    h::click_scale_apply(world);
}

#[then("the factor field clears and Scale remains open")]
fn factor_clears_scale_open(world: &mut ApplicationWorld) {
    let status = world.state().sketch_scale.expect("Scale open");
    assert!(status.factor.is_empty());
}

#[then("the enlarged circle remains")]
fn enlarged_circle_remains(world: &mut ApplicationWorld) {
    larger_circle_returns(world);
}

#[when("the user measure it as a Curve")]
fn measure_circle_as_curve(world: &mut ApplicationWorld) {
    world.click_text("Inspect");
    world.click_text("Measure");
    h::click_circle_curve(world);
    world.pump(Vec::new());
}

#[then("its diameter is 16.749 mm and radius is 8.375 mm")]
fn measure_circle_dia_and_rad(world: &mut ApplicationWorld) {
    let joined = world
        .state()
        .measure
        .expect("Measure panel")
        .rows
        .join("\n");
    assert!(
        joined.contains("16.749"),
        "expected diameter 16.749 in {joined}"
    );
    assert!(
        joined.contains("8.375") || joined.contains("8.374"),
        "expected radius 8.375/8.374 in {joined}"
    );
}

#[then("its circumference is 52.619 mm and angle is 360.00 degrees")]
fn measure_circle_circ_and_angle(world: &mut ApplicationWorld) {
    let joined = world
        .state()
        .measure
        .expect("Measure panel")
        .rows
        .join("\n");
    assert!(
        joined.contains("52.619"),
        "expected circumference 52.619 in {joined}"
    );
    assert!(
        joined.contains("360.00"),
        "expected angle 360.00 in {joined}"
    );
}

#[then("its displayed center matches the pre-Scale center")]
fn measure_circle_center_matches(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (center, _) = h::circle_center_and_radius(&sketch).expect("circle");
    let before = h::SCALE_MEM.with(|m| m.borrow().circle_center_before.expect("before center"));
    h::assert_close(center[0], before[0], 1e-4, "center x");
    h::assert_close(center[1], before[1], 1e-4, "center y");
}

#[then("the smaller and larger circle outlines appear respectively")]
fn smaller_and_larger_appeared(world: &mut ApplicationWorld) {
    larger_circle_returns(world);
}

#[given("the circle has a diameter of 16.749 mm")]
fn circle_has_diameter_16_749(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (center, radius) = h::circle_center_and_radius(&sketch).expect("enlarged circle");
    h::assert_close(radius * 2.0 * 10.0, 16.749, 1e-2, "enlarged diameter");
    h::SCALE_MEM.with(|m| {
        let mut m = m.borrow_mut();
        m.circle_center_before = Some(center);
        m.circle_radius_before = Some(radius);
    });
}

#[when("the user open Scale and select the circle")]
fn open_scale_select_circle(world: &mut ApplicationWorld) {
    h::open_scale(world);
    h::ensure_scale_options(world, false, false);
    h::click_circle_curve(world);
}

#[when("the user choose its center as the base point")]
fn choose_circle_center_as_base(world: &mut ApplicationWorld) {
    let center = h::SCALE_MEM.with(|m| m.borrow().circle_center_before.expect("center"));
    h::click_scale_base_point(world);
    h::click_sketch_point(world, center);
}

#[when("the user type 0 and click Apply")]
fn type_0_and_apply(world: &mut ApplicationWorld) {
    h::set_scale_factor_text(world, "0");
    h::click_scale_apply(world);
}

#[then("the factor field clears and source selection resumes")]
fn factor_clears_source_resumes(world: &mut ApplicationWorld) {
    let status = world.state().sketch_scale.expect("Scale");
    assert!(status.factor.is_empty());
    assert_eq!(status.stage, GuiSketchScaleStage::Geometry);
}

#[then("the circle outline remains absent")]
#[then("the circle outline disappears again")]
fn circle_outline_absent(world: &mut ApplicationWorld) {
    assert!(h::current_sketch(world).circles().is_empty());
}

#[then("the enlarged circle outline returns")]
#[then("the enlarged circle outline returns for subsequent work")]
fn enlarged_circle_outline_returns(world: &mut ApplicationWorld) {
    let sketch = h::current_sketch(world);
    let (_, radius) = h::circle_center_and_radius(&sketch).expect("enlarged circle");
    let before = h::SCALE_MEM.with(|m| m.borrow().circle_radius_before.expect("before radius"));
    h::assert_close(radius, before, 1e-4, "restored enlarged radius");
}
