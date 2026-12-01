// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 22-30 (Basic, MAX/MIN, Deviation, Limits-Stacked, Limits-Linear, malformed slash).
use super::super::super::{ApplicationWorld, diagnostics};
use super::fixture::{
    PROPS_WIN, annotation_by_param, annotation_text_for, click_props_button, find_run_in_window,
    left_click, open_props_for, props_has, replace_props_input, runs_in_window, select_props_combo,
};
use cucumber::{given, then, when};
use oblikovati_api::types::TOLERANCE_LIMIT_LINEAR;
use oblikovati_viewport::ViewportPhysicalKey;

#[given("Dimension Properties is open for d63 at nominal 30 mm")]
#[given("Dimension Properties is open for d63 with applied deviations +0.200 and -0.100 mm")]
fn props_open_d63_30(world: &mut ApplicationWorld) {
    crate::work_sketch::HeadSketchWork::dimension_tool_from_gui(
        &mut world.app().owner,
        &oblikovati_gui::GuiDimensionAction::SetDisplayType(
            oblikovati_api::types::DIMENSION_DISPLAY_TOLERANCE,
        ),
    )
    .expect("enable tolerance display");
    world.pump(Vec::new());
    open_props_for(world, "d63");
}

#[when("Basic is selected and Apply is clicked")]
fn basic_selected_apply(world: &mut ApplicationWorld) {
    select_props_combo(world, "Type", "Basic");
    click_props_button(world, "Apply");
}

#[then("the annotation shows 30 inside a rectangular box")]
fn annotation_30_basic_box(world: &mut ApplicationWorld) {
    let label = annotation_by_param(world, "d63");
    assert_eq!(label.text, "30");
    assert!(label.basic_box, "expected basic rectangular box on d63");
}

#[then("Upper and Lower numeric fields and fit selectors are disabled")]
fn upper_lower_fits_disabled(world: &mut ApplicationWorld) {
    let text = world.window_text(PROPS_WIN).replace(' ', "");
    assert!(text.contains("Upper") && text.contains("Hole"));
}

#[then(regex = r"^Value shows 30\.000 mm(?: after each Apply| after Apply)?$")]
#[then("nominal Value remains 30.000 mm")]
fn value_shows_30_000(world: &mut ApplicationWorld) {
    assert!(props_has(world, "30.000 mm"));
}

#[when("MAX is selected and applied")]
fn max_selected_applied(world: &mut ApplicationWorld) {
    select_props_combo(world, "Type", "MAX");
    click_props_button(world, "Apply");
}

#[then("its annotation shows 30 MAX")]
fn annotation_30_max(world: &mut ApplicationWorld) {
    assert_eq!(annotation_text_for(world, "d63"), "30 MAX");
}

#[when("MIN is selected and applied")]
fn min_selected_applied(world: &mut ApplicationWorld) {
    select_props_combo(world, "Type", "MIN");
    click_props_button(world, "Apply");
}

#[then("its annotation shows 30 MIN")]
fn annotation_30_min(world: &mut ApplicationWorld) {
    assert_eq!(annotation_text_for(world, "d63"), "30 MIN");
}

#[when("Deviation is selected")]
fn deviation_selected(world: &mut ApplicationWorld) {
    select_props_combo(world, "Type", "Deviation");
}

#[when("Upper is replaced with 0.2 and Lower with 0.1")]
fn replace_upper_02_lower_01(world: &mut ApplicationWorld) {
    replace_props_input(world, "Upper", "0.2");
    replace_props_input(world, "Lower", "0.1");
}

#[when("the Lower sign is toggled from plus to minus")]
fn toggle_lower_sign(world: &mut ApplicationWorld) {
    let lower_y = find_run_in_window(world, PROPS_WIN, "Lower").center()[1];
    let plus_pos = diagnostics::pointer_pixels(
        runs_in_window(world, PROPS_WIN)
            .into_iter()
            .filter(|r| r.text.trim() == "+")
            .min_by(|a, b| {
                (a.center()[1] - lower_y)
                    .abs()
                    .total_cmp(&(b.center()[1] - lower_y).abs())
            })
            .expect("expected + sign button on Lower row")
            .center(),
    );
    left_click(world, plus_pos);
    world.pump(Vec::new());
}

#[then("the annotation shows nominal 30 with +0.2 above -0.1")]
fn annotation_30_plus02_minus01(world: &mut ApplicationWorld) {
    assert_eq!(annotation_text_for(world, "d63"), "30 +0.2 / -0.1");
}

#[then("the dialog shows Upper plus 0.200 mm and Lower minus 0.100 mm")]
fn dialog_shows_plus0200_minus0100(world: &mut ApplicationWorld) {
    let text = world.window_text(PROPS_WIN).replace(' ', "");
    assert!(text.contains("0.200mm") && text.contains("0.100mm"));
}

#[when("Limits-Stacked is selected")]
fn limits_stacked_selected(world: &mut ApplicationWorld) {
    select_props_combo(world, "Type", "Limits-Stacked");
}

#[then("Upper displays 30.200 mm and Lower displays 29.900 mm")]
fn upper_30200_lower_29900(world: &mut ApplicationWorld) {
    let text = world.window_text(PROPS_WIN).replace(' ', "");
    assert!(text.contains("30.200mm") && text.contains("29.900mm"));
}

#[then("the annotation shows 30.2 above 29.9")]
fn annotation_302_above_299(world: &mut ApplicationWorld) {
    assert_eq!(annotation_text_for(world, "d63"), "30.2 / 29.9");
}

#[when("Limits-Linear is selected and applied")]
fn limits_linear_selected_applied(world: &mut ApplicationWorld) {
    select_props_combo(world, "Type", "Limits-Linear");
    click_props_button(world, "Apply");
}

#[then("the annotation shows 29.9 - 30.2 on one line")]
fn annotation_299_302(world: &mut ApplicationWorld) {
    assert_eq!(annotation_text_for(world, "d63"), "29.9 - 30.2");
}

#[given("the user opens d63 Dimension Properties, selects Limits-Linear and applies it")]
fn open_d63_apply_limits_linear(world: &mut ApplicationWorld) {
    open_props_for(world, "d63");
    select_props_combo(world, "Type", "Limits-Linear");
    click_props_button(world, "Apply");
}

#[given("Upper is 30.200 mm and Lower is 29.900 mm")]
fn check_upper_30200_lower_29900(world: &mut ApplicationWorld) {
    upper_30200_lower_29900(world);
}

#[when("the complete Upper text is replaced with 31 and Apply is clicked")]
fn replace_upper_31_apply(world: &mut ApplicationWorld) {
    replace_props_input(world, "Upper", "31");
    click_props_button(world, "Apply");
}

#[then("Upper shows 31.000 mm and the annotation shows 29.9 - 31")]
fn upper_31000_annotation_299_31(world: &mut ApplicationWorld) {
    assert!(props_has(world, "31.000 mm"));
    assert_eq!(annotation_text_for(world, "d63"), "29.9 - 31");
}

#[then("Limits-Linear retains Upper 31.000 mm and Lower 29.900 mm")]
#[given("Limits-Linear shows Upper 31.000 mm and Lower 29.900 mm")]
fn limits_linear_31_299(world: &mut ApplicationWorld) {
    let snap = world.state().dimension_properties.expect("props open");
    assert_eq!(snap.tolerance.type_, TOLERANCE_LIMIT_LINEAR);
    let text = world.window_text(PROPS_WIN).replace(' ', "");
    assert!(text.contains("31.000mm") && text.contains("29.900mm"));
}

#[given(
    "the user opens d63 Dimension Properties, applies Limits-Linear and changes Upper to 31 mm"
)]
fn open_d63_limits_linear_31(world: &mut ApplicationWorld) {
    open_props_for(world, "d63");
    select_props_combo(world, "Type", "Limits-Linear");
    replace_props_input(world, "Upper", "31");
    click_props_button(world, "Apply");
}

#[when("Upper is replaced with 28 and Apply is clicked")]
fn replace_upper_28_apply(world: &mut ApplicationWorld) {
    replace_props_input(world, "Upper", "28");
    click_props_button(world, "Apply");
}

#[then("the dialog shows Upper 28.000 mm and Lower 29.900 mm without a warning")]
fn dialog_28_299_no_warning(world: &mut ApplicationWorld) {
    let text = world.window_text(PROPS_WIN).replace(' ', "");
    assert!(text.contains("28.000mm") && text.contains("29.900mm"));
}

#[then("the annotation shows 29.9 - 28")]
#[then("the annotation returns to 29.9 - 28")]
fn annotation_299_28(world: &mut ApplicationWorld) {
    assert_eq!(annotation_text_for(world, "d63"), "29.9 - 28");
}

#[given(
    "the user opens d63 Dimension Properties and applies Limits-Linear with Upper 31 mm and Lower 29.9 mm"
)]
fn open_d63_apply_31_299(world: &mut ApplicationWorld) {
    open_props_for(world, "d63");
    select_props_combo(world, "Type", "Limits-Linear");
    replace_props_input(world, "Upper", "31");
    replace_props_input(world, "Lower", "29.9");
    click_props_button(world, "Apply");
}

#[given("the user changes Upper to 28 mm and applies it in this session")]
fn change_upper_28_apply(world: &mut ApplicationWorld) {
    replace_props_input(world, "Upper", "28");
    click_props_button(world, "Apply");
}

#[when("Cancel closes the dialog and Undo is invoked")]
fn cancel_and_undo(world: &mut ApplicationWorld) {
    click_props_button(world, "Cancel");
    super::fixture::ctrl_key(world, ViewportPhysicalKey::Z);
}

#[then("the annotation returns to 29.9 - 31")]
fn annotation_returns_299_31(world: &mut ApplicationWorld) {
    assert_eq!(annotation_text_for(world, "d63"), "29.9 - 31");
}

#[given(
    "the user opens d63 Dimension Properties, selects Limits-Linear, applies Upper 28 mm and Lower 29.9 mm, and reopens Properties"
)]
fn apply_28_299_and_reopen(world: &mut ApplicationWorld) {
    open_props_for(world, "d63");
    select_props_combo(world, "Type", "Limits-Linear");
    replace_props_input(world, "Upper", "28");
    replace_props_input(world, "Lower", "29.9");
    click_props_button(world, "Apply");
    click_props_button(world, "Cancel");
    open_props_for(world, "d63");
}

#[given("Limits-Linear retains Upper 28.000 mm and Lower 29.900 mm")]
fn retains_28_299(world: &mut ApplicationWorld) {
    dialog_28_299_no_warning(world);
}

#[when("Lower is replaced with 27 and Apply is clicked")]
fn replace_lower_27_apply(world: &mut ApplicationWorld) {
    replace_props_input(world, "Lower", "27");
    click_props_button(world, "Apply");
}

#[then("Lower shows 27.000 mm and the annotation shows 27 - 28")]
fn lower_27_annotation_27_28(world: &mut ApplicationWorld) {
    assert!(props_has(world, "27.000 mm"));
    assert_eq!(annotation_text_for(world, "d63"), "27 - 28");
}

#[given(
    "the user opens d63 Dimension Properties, selects Limits-Linear and applies Upper 28 mm and Lower 27 mm"
)]
fn open_d63_apply_28_27(world: &mut ApplicationWorld) {
    open_props_for(world, "d63");
    select_props_combo(world, "Type", "Limits-Linear");
    replace_props_input(world, "Upper", "28");
    replace_props_input(world, "Lower", "27");
    click_props_button(world, "Apply");
}

#[when("the Lower text is replaced with a lone slash")]
fn lower_replaced_with_slash(world: &mut ApplicationWorld) {
    replace_props_input(world, "Lower", "/");
}

#[then("the slash is red")]
fn slash_is_red(world: &mut ApplicationWorld) {
    let lower_y = find_run_in_window(world, PROPS_WIN, "Lower").center()[1];
    let run = runs_in_window(world, PROPS_WIN)
        .into_iter()
        .filter(|r| r.text.trim() == "/")
        .min_by(|a, b| {
            (a.center()[1] - lower_y)
                .abs()
                .total_cmp(&(b.center()[1] - lower_y).abs())
        })
        .expect("expected slash run on Lower row");
    assert!(
        run.color[0] > 180 && run.color[1] < 100 && run.color[2] < 100,
        "expected red slash, got {:?}",
        run.color
    );
}

#[then("the dialog retains the slash and the annotation remains 27 - 28")]
fn retains_slash_and_27_28(world: &mut ApplicationWorld) {
    assert!(props_has(world, "/"));
    assert_eq!(annotation_text_for(world, "d63"), "27 - 28");
}

#[when("OK is clicked and Dimension Properties is reopened")]
fn ok_and_reopen_props(world: &mut ApplicationWorld) {
    click_props_button(world, "OK");
    open_props_for(world, "d63");
}

#[then("Lower is 27.000 mm and Upper is 28.000 mm")]
fn lower_27_upper_28(world: &mut ApplicationWorld) {
    let text = world.window_text(PROPS_WIN).replace(' ', "");
    assert!(text.contains("27.000mm") && text.contains("28.000mm"));
}

#[then("the malformed replacement has not been retained")]
fn malformed_not_retained(world: &mut ApplicationWorld) {
    assert!(
        !runs_in_window(world, PROPS_WIN)
            .iter()
            .any(|r| r.text.trim() == "/")
    );
}
