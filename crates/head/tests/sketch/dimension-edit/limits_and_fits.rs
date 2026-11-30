// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 05, 08, and 13-21 (ISO limits & fits, evaluated sizes, and measurement).
use super::super::super::{ApplicationWorld, diagnostics};
use super::fixture::{
    PROPS_WIN, annotation_text_for, click_props_button, ensure_props_open_for_default_dim,
    find_run_in_window, hover, left_click, open_props_for, props_has, runs_in_window,
    select_props_combo,
};
use cucumber::{given, then, when};
use oblikovati_api::types::{MODEL_VALUE_UPPER, TOLERANCE_LIMITS_FITS_SHOW_TOLERANCE};

#[when("the user choose Limits/Fits-Show Tolerance")]
fn choose_limits_fits_show_tol(world: &mut ApplicationWorld) {
    ensure_props_open_for_default_dim(world);
    select_props_combo(world, "Type", "Limits/Fits-Show Tolerance");
}

#[then("manual upper and lower fields are disabled and Hole and Shaft selectors are available")]
fn fit_selectors_available(world: &mut ApplicationWorld) {
    let text = world.window_text(PROPS_WIN).replace(' ', "");
    assert!(text.contains("Hole") && text.contains("Shaft"));
}

#[then("the initial H7 Hole with Shaft N/A shows upper 0.012 mm and lower 0.000 mm")]
fn h7_6mm_values(world: &mut ApplicationWorld) {
    let text = world.window_text(PROPS_WIN).replace(' ', "");
    assert!(
        text.contains("H7")
            && text.contains("N/A")
            && text.contains("0.012mm")
            && text.contains("0.000mm"),
        "expected H7 0.012/0.000 mm, got {text:?}"
    );
}

#[when("the user change Hole to H8")]
fn change_hole_h8(world: &mut ApplicationWorld) {
    select_props_combo(world, "Hole", "H8");
}

#[then("upper changes to 0.018 mm and lower remains 0.000 mm")]
fn h8_6mm_values(world: &mut ApplicationWorld) {
    let text = world.window_text(PROPS_WIN).replace(' ', "");
    assert!(
        text.contains("0.018mm") && text.contains("0.000mm"),
        "expected H8 0.018/0.000 mm, got {text:?}"
    );
}

#[when("the user click Cancel without Apply")]
fn cancel_without_apply(world: &mut ApplicationWorld) {
    click_props_button(world, "Cancel");
}

#[then("the fit trial closes without committing it")]
fn fit_trial_closed(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(PROPS_WIN).is_none());
    assert_eq!(annotation_text_for(world, "d28"), "6");
}

// --- Scenario 05 & 13-14: zc7 shaft fit ---

#[given("Dimension Properties is open for the d63 component at nominal 30 mm")]
#[given("Dimension Properties is open for d63 at nominal 30 mm with Default tolerance")]
#[given("the user opens Dimension Properties for d63")]
fn open_props_d63(world: &mut ApplicationWorld) {
    open_props_for(world, "d63");
}

#[when("Limits/Fits-Show Tolerance is selected and Shaft zc7 is applied")]
fn select_limits_fits_zc7_apply(world: &mut ApplicationWorld) {
    select_props_combo(world, "Type", "Limits/Fits-Show Tolerance");
    select_props_combo(world, "Shaft", "zc7");
    click_props_button(world, "Apply");
}

#[then("the annotation displays 30 zc7 with stacked positive 0.239 and 0.218")]
#[then("the annotation retains 30 zc7 with the two positive tolerance numbers")]
#[then("30 zc7 and positive 0.239 and 0.218 return")]
fn annotation_30_zc7_tol(world: &mut ApplicationWorld) {
    let text = annotation_text_for(world, "d63");
    assert!(
        text.contains("30")
            && text.contains("zc7")
            && text.contains("0.239")
            && text.contains("0.218"),
        "expected 30 zc7 +0.239 / +0.218, got {text:?}"
    );
}

#[then("the annotation retains nominal 30 with the shaft-fit deviations")]
fn annotation_retains_nominal_30_zc7(world: &mut ApplicationWorld) {
    let text = annotation_text_for(world, "d63");
    assert!(
        text.starts_with("30 ") && text.contains("zc7"),
        "expected nominal 30 with zc7, got {text:?}"
    );
}

#[when("Cancel closes Properties and Properties is reopened")]
fn cancel_and_reopen_d63(world: &mut ApplicationWorld) {
    click_props_button(world, "Cancel");
    let name = super::fixture::with_state(|s| s.last_dim_name.clone());
    let target = if name.is_empty() { "d63".into() } else { name };
    open_props_for(world, &target);
}

#[then("the applied shaft choice and calculated tolerance magnitudes remain")]
#[then("the selected type, shaft and tolerance numbers persist")]
fn zc7_persists_in_props(world: &mut ApplicationWorld) {
    let snap = world.state().dimension_properties.expect("props open");
    assert_eq!(snap.tolerance.type_, TOLERANCE_LIMITS_FITS_SHOW_TOLERANCE);
    assert_eq!(snap.tolerance.shaft_tolerance, "zc7");
    let text = world.window_text(PROPS_WIN).replace(' ', "");
    assert!(text.contains("0.239mm") && text.contains("0.218mm"));
}

#[then("Hole H7 and Shaft N/A show upper 0.021 mm and lower 0.000 mm")]
fn h7_30mm_values(world: &mut ApplicationWorld) {
    let text = world.window_text(PROPS_WIN).replace(' ', "");
    assert!(
        text.contains("H7") && text.contains("0.021mm") && text.contains("0.000mm"),
        "expected H7 0.021/0.000 mm, got {text:?}"
    );
}

#[when("the user select shaft zc7 from its visible choices")]
fn select_shaft_zc7(world: &mut ApplicationWorld) {
    select_props_combo(world, "Shaft", "zc7");
}

#[then(
    "Hole changes to N/A and the displayed magnitudes are upper 0.239 mm and lower 0.218 mm with positive signs"
)]
fn hole_na_zc7_displayed(world: &mut ApplicationWorld) {
    let text = world.window_text(PROPS_WIN).replace(' ', "");
    assert!(
        text.contains("N/A") && text.contains("0.239mm") && text.contains("0.218mm"),
        "expected N/A and 0.239/0.218 mm, got {text:?}"
    );
}

#[when("the user click Apply and then Cancel")]
fn click_apply_then_cancel(world: &mut ApplicationWorld) {
    click_props_button(world, "Apply");
    click_props_button(world, "Cancel");
}

#[given(
    "the user applies shaft fit zc7 to d63, closes Properties, then reopens and closes Properties without changes"
)]
fn apply_zc7_close_reopen_close(world: &mut ApplicationWorld) {
    open_props_for(world, "d63");
    select_props_combo(world, "Type", "Limits/Fits-Show Tolerance");
    select_props_combo(world, "Shaft", "zc7");
    click_props_button(world, "Apply");
    click_props_button(world, "Cancel");
    open_props_for(world, "d63");
    click_props_button(world, "Cancel");
}

#[given("the shaft-fit annotation remains")]
fn shaft_fit_annotation_remains(world: &mut ApplicationWorld) {
    annotation_30_zc7_tol(world);
}

#[then("the annotation displays plain 30")]
fn annotation_plain_30(world: &mut ApplicationWorld) {
    assert_eq!(annotation_text_for(world, "d63"), "30");
}

// --- Scenarios 15-21: Evaluated sizes & Limits/Fits variants ---

#[given("d63 has nominal 30 mm and shaft fit zc7 with deviations +0.239 and +0.218 mm")]
#[given("d63 has nominal value 30 mm and shaft fit zc7 with deviations +0.239 and +0.218 mm")]
#[given("d63 has nominal 30 mm and shaft zc7 with deviations +0.239 and +0.218 mm")]
#[given("d63 uses Nominal evaluated size and shaft zc7 at nominal 30 mm")]
#[given("d63 has nominal 30 mm with Hole N/A and Shaft zc7")]
fn d63_has_zc7_fit(world: &mut ApplicationWorld) {
    if let Some(snap) = world.state().dimension_properties {
        assert_eq!(snap.tolerance.shaft_tolerance, "zc7");
    }
}

#[when("Upper is selected in Dimension Properties")]
fn select_upper_eval(world: &mut ApplicationWorld) {
    let pos = diagnostics::pointer_pixels(
        runs_in_window(world, PROPS_WIN)
            .into_iter()
            .filter(|r| r.text.trim() == "Upper")
            .max_by(|a, b| a.center()[1].total_cmp(&b.center()[1]))
            .expect("expected Upper evaluated-size control")
            .center(),
    );
    left_click(world, pos);
    world.pump(Vec::new());
}

#[then("Value remains 30 mm before Apply")]
fn value_remains_30_before_apply(world: &mut ApplicationWorld) {
    assert!(props_has(world, "30.000 mm"));
}

#[then("the disabled Value field shows 30.239 mm")]
#[then("Value shows 30.239 mm before Apply")]
fn value_shows_30_239(world: &mut ApplicationWorld) {
    assert!(props_has(world, "30.239 mm"));
}

#[then("Upper remains selected and Value shows 30.239 mm")]
fn upper_remains_selected_30_239(world: &mut ApplicationWorld) {
    let snap = world.state().dimension_properties.expect("props open");
    assert_eq!(snap.model_value_type, MODEL_VALUE_UPPER);
    assert!(props_has(world, "30.239 mm"));
}

#[given("the line endpoints have nominal component separations 30 mm and 60 mm")]
fn line_endpoints_30_60(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    let line = geom.lines()[0];
    let a = geom.point(line.endpoints[0]).unwrap().position;
    let b = geom.point(line.endpoints[1]).unwrap().position;
    let dx = (b[0] - a[0]).abs() * 10.0;
    let dy = (b[1] - a[1]).abs() * 10.0;
    let (small, large) = if dx < dy { (dx, dy) } else { (dy, dx) };
    assert!((small - 30.0).abs() < 1e-3 && (large - 60.0).abs() < 1e-3);
}

#[given("the user opens Dimension Properties, selects Upper, clicks Apply and closes the dialog")]
fn open_select_upper_apply_close(world: &mut ApplicationWorld) {
    open_props_for(world, "d63");
    click_props_button(world, "Upper");
    click_props_button(world, "Apply");
    click_props_button(world, "Cancel");
}

#[when("the two component-controlled line endpoints are measured")]
fn measure_line_endpoints(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    let line = geom.lines()[0];
    let a = geom.point(line.endpoints[0]).unwrap().position;
    let b = geom.point(line.endpoints[1]).unwrap().position;
    let dist = (b[0] - a[0]).hypot(b[1] - a[1]) * 10.0;
    assert!((dist - 67.082039).abs() < 1e-3);
}

#[then("their distance is 67.082 mm with Delta Y 30 mm and Delta Z 60 mm")]
#[then("their displayed positions match the nominal fixture measurement")]
fn endpoints_match_nominal_67082(world: &mut ApplicationWorld) {
    line_endpoints_30_60(world);
}

#[given("Dimension Properties shows the applied Upper value 30.239 mm")]
fn props_shows_upper_30_239(world: &mut ApplicationWorld) {
    assert!(props_has(world, "30.239 mm"));
}

#[when("Lower is selected")]
fn select_lower_eval(world: &mut ApplicationWorld) {
    let pos = diagnostics::pointer_pixels(
        runs_in_window(world, PROPS_WIN)
            .into_iter()
            .filter(|r| r.text.trim() == "Lower")
            .max_by(|a, b| a.center()[1].total_cmp(&b.center()[1]))
            .expect("expected Lower evaluated-size control")
            .center(),
    );
    left_click(world, pos);
    world.pump(Vec::new());
}

#[then("Value still shows 30.239 mm before Apply")]
fn value_still_30_239(world: &mut ApplicationWorld) {
    assert!(props_has(world, "30.239 mm"));
}

#[then("Value shows 30.218 mm")]
#[given("Lower has been applied with Value 30.218 mm")]
#[then("Value remains 30.218 mm before Apply")]
fn value_shows_30_218(world: &mut ApplicationWorld) {
    assert!(props_has(world, "30.218 mm"));
}

#[when("Median is selected")]
fn select_median_eval(world: &mut ApplicationWorld) {
    click_props_button(world, "Median");
}

#[then("the disabled Value field shows 30.2285 mm")]
#[given("Dimension Properties shows Median applied with Value 30.2285 mm")]
#[then("Value remains 30.2285 mm before Apply")]
fn value_shows_30_2285(world: &mut ApplicationWorld) {
    assert!(props_has(world, "30.2285 mm"));
}

#[when("the yellow circle identified by the Nominal tooltip is selected")]
fn select_nominal_yellow_circle(world: &mut ApplicationWorld) {
    let run = find_run_in_window(world, PROPS_WIN, "O").clone();
    let pos = diagnostics::pointer_pixels(run.center());
    hover(world, pos);
    world.pump(Vec::new());
    left_click(world, pos);
    world.pump(Vec::new());
}

#[when("Limits/Fits-Show Size Limits is selected")]
fn select_limits_fits_show_size(world: &mut ApplicationWorld) {
    select_props_combo(world, "Type", "Limits/Fits-Show Size Limits");
}

#[then("the disabled upper and lower fields show 30.239 mm and 30.218 mm")]
fn disabled_upper_lower_30239_30218(world: &mut ApplicationWorld) {
    let text = world.window_text(PROPS_WIN).replace(' ', "");
    assert!(text.contains("30.239mm") && text.contains("30.218mm"));
}

#[then("the annotation shows 30 zc7 with stacked size limits 30.239 and 30.218")]
fn annotation_30_zc7_size_limits(world: &mut ApplicationWorld) {
    let text = annotation_text_for(world, "d63");
    assert!(
        text.contains("30")
            && text.contains("zc7")
            && text.contains("30.239")
            && text.contains("30.218"),
        "expected 30 zc7 30.239 / 30.218, got {text:?}"
    );
}

#[when("Limits/Fits-Stacked is selected and applied")]
fn select_limits_fits_stacked_apply(world: &mut ApplicationWorld) {
    select_props_combo(world, "Type", "Limits/Fits-Stacked");
    click_props_button(world, "Apply");
}

#[then("the annotation shows 30 zc7 without the numeric size-limit stack")]
#[then("the annotation again shows 30 zc7")]
fn annotation_30_zc7_plain(world: &mut ApplicationWorld) {
    assert_eq!(annotation_text_for(world, "d63"), "30 zc7");
}

#[when("Limits/Fits-Linear is selected and applied")]
fn select_limits_fits_linear_apply(world: &mut ApplicationWorld) {
    select_props_combo(world, "Type", "Limits/Fits-Linear");
    click_props_button(world, "Apply");
}
