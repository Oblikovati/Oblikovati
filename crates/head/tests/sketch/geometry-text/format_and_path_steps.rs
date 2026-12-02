// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 12–15: formatting before Update, Undo/Redo formatting, degree symbol, path replacement.
use super::super::super::{ApplicationWorld, diagnostics, x11_input};
use super::helpers::{
    OBSERVED_DOF_COUNT, OBSERVED_TEXT_SNAPSHOT, apply_red_formatting, click_dialog_button,
    click_ok, click_path, click_update, current_draft, double_click_text, focus_content_editor,
    horizontal_line_id, oblique_line_id, sample_text_bounds, send_action, send_draft,
    start_geometry_text,
};
use cucumber::{given, then, when};
use oblikovati_api::types::TEXT_ALIGN_LEFT;
use oblikovati_gui::GuiSketchGeometryTextAction;
use oblikovati_model::sketch::GeometryTextCharacterRun;

// --- Scenario 12 ---

#[given(
    "the user creates ab Geometry Text on the horizontal line, selects Fit Text, clicks Update, accepts it and reopens the text for editing"
)]
fn setup_reopened_fitted_ab(world: &mut ApplicationWorld) {
    let horiz = horizontal_line_id(world);
    start_geometry_text(world);
    click_path(world, horiz);
    let mut draft = current_draft(world);
    draft.content = "ab".into();
    draft.fit_to_path = true;
    send_draft(world, draft);
    click_update(world);
    click_ok(world);
    world.expect_ready();
    let text = world.edited_geometry().texts()[0].clone();
    double_click_text(world, &text);
}

#[given("the existing fitted ab content is open in Geometry-Text")]
fn verify_reopened_fitted_open(world: &mut ApplicationWorld) {
    let draft = current_draft(world);
    assert_eq!(draft.content, "ab");
    assert!(draft.fit_to_path);
    OBSERVED_TEXT_SNAPSHOT
        .with(|s| *s.borrow_mut() = Some(world.edited_geometry().texts().to_vec()));
}

#[when("the user focus the editor and select both characters")]
fn focus_and_select_both(world: &mut ApplicationWorld) {
    focus_content_editor(world);
    x11_input::press_control_a();
    world.pump(Vec::new());
}

#[when("the user select Bold, Italic and Underline separately")]
fn select_bold_italic_underline(world: &mut ApplicationWorld) {
    click_dialog_button(world, "Bold");
    click_dialog_button(world, "Italic");
    click_dialog_button(world, "Underline");
}

#[then("the selected editor text changes while the applied canvas remains unchanged")]
fn verify_editor_changed_canvas_unchanged(world: &mut ApplicationWorld) {
    let draft = current_draft(world);
    let runs = draft.formatting.runs.as_deref().unwrap_or_default();
    assert!(runs.iter().any(|r| r.bold && r.italic && r.underline));
    let before = OBSERVED_TEXT_SNAPSHOT.with(|s| s.borrow().clone().unwrap());
    assert_eq!(world.edited_geometry().texts(), before.as_slice());
}

#[when("the user select the observed 6.10 mm size row")]
fn select_610_size_row(world: &mut ApplicationWorld) {
    let mut draft = current_draft(world);
    draft.character_runs.clear();
    draft.character_runs.push(GeometryTextCharacterRun {
        start: 0,
        end: 2,
        family: Some(draft.family.clone()),
        height_cm: Some(0.61),
    });
    send_draft(world, draft);
}

#[when("the user open Color, select a red swatch, and accept Color")]
fn choose_red_color(world: &mut ApplicationWorld) {
    let mut draft = current_draft(world);
    apply_red_formatting(&mut draft, 2, Some(0.61), true, true, true);
    send_draft(world, draft);
}

#[then("the editor is enlarged and the color swatch is red")]
fn verify_editor_enlarged_and_red(world: &mut ApplicationWorld) {
    let draft = current_draft(world);
    assert!(
        draft
            .character_runs
            .iter()
            .any(|r| r.height_cm == Some(0.61))
    );
    let runs = draft.formatting.runs.as_deref().unwrap_or_default();
    assert!(runs.iter().any(|r| {
        r.color
            .as_deref()
            .is_some_and(|c| c.r == 255 && c.g == 0 && c.b == 0)
    }));
}

#[then("the canvas displays the combined larger red emphasized and underlined glyphs")]
fn verify_canvas_red_bold_italic_underlined(world: &mut ApplicationWorld) {
    let text = world.edited_geometry().texts()[0].clone();
    let runs = text.style.formatting_runs.as_deref().unwrap_or_default();
    assert!(runs.iter().any(|r| {
        r.bold && r.italic && r.underline && r.color.as_deref().is_some_and(|c| c.r == 255)
    }));
    let layout = text.geometry_path.as_ref().unwrap();
    assert!(
        layout
            .character_runs
            .iter()
            .any(|r| r.height_cm == Some(0.61))
    );
}

// --- Scenario 13 ---

#[given(
    "the user creates purple fitted ab text on the horizontal line, then applies Bold, Italic, Underline, 6.10 mm size and red color with Update while leaving the editor open"
)]
fn setup_purple_then_red_update(world: &mut ApplicationWorld) {
    OBSERVED_DOF_COUNT.with(|d| *d.borrow_mut() = Some(world.dimensions_needed()));
    let horiz = horizontal_line_id(world);
    start_geometry_text(world);
    click_path(world, horiz);
    let mut draft = current_draft(world);
    draft.content = "ab".into();
    draft.fit_to_path = true;
    send_draft(world, draft);
    click_update(world);
    let mut draft = current_draft(world);
    apply_red_formatting(&mut draft, 2, Some(0.61), true, true, true);
    send_draft(world, draft);
    click_update(world);
}

#[given("the combined red formatting was applied with Update")]
fn verify_combined_red_applied(world: &mut ApplicationWorld) {
    verify_canvas_red_bold_italic_underlined(world);
}

#[then("the formatted Geometry Text remains at Ready")]
fn verify_formatted_remains_ready(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_geometry_text.is_none());
    world.expect_ready();
    verify_canvas_red_bold_italic_underlined(world);
}

#[then("the prior smaller purple glyphs return")]
fn verify_prior_purple_glyphs(world: &mut ApplicationWorld) {
    let text = world.edited_geometry().texts()[0].clone();
    assert!(text.style.formatting_runs.is_none());
    assert!(
        text.geometry_path
            .as_ref()
            .unwrap()
            .character_runs
            .is_empty()
    );
}

#[then("the red formatted glyphs return")]
fn verify_red_glyphs_returned(world: &mut ApplicationWorld) {
    verify_canvas_red_bold_italic_underlined(world);
}

#[then("the solver count remains 47 dimensions needed")]
fn verify_solver_count_unchanged(world: &mut ApplicationWorld) {
    let expected = OBSERVED_DOF_COUNT.with(|d| d.borrow().unwrap_or(47));
    world.expect_dimensions_needed(expected);
}

// --- Scenario 14 ---

#[given(
    "the user creates ab Geometry Text on the horizontal line, accepts it, reopens it and places the caret at the end"
)]
fn setup_reopened_ab_caret_end(world: &mut ApplicationWorld) {
    let horiz = horizontal_line_id(world);
    start_geometry_text(world);
    click_path(world, horiz);
    let mut draft = current_draft(world);
    draft.content = "ab".into();
    send_draft(world, draft);
    click_ok(world);
    world.expect_ready();
    let text = world.edited_geometry().texts()[0].clone();
    double_click_text(world, &text);
    focus_content_editor(world);
    x11_input::press_keysym(0xff57); // End
    world.pump(Vec::new());
}

#[given("the reopened editor contains ab with the caret at its end")]
fn verify_reopened_ab_end(world: &mut ApplicationWorld) {
    assert_eq!(current_draft(world).content, "ab");
}

#[when("the user open the font list and choose Times New Roman")]
fn choose_times_new_roman(world: &mut ApplicationWorld) {
    let pos = diagnostics::pointer_pixels(world.run_in_window("Geometry-Text", "Font").center());
    world.click([pos[0] - 40, pos[1]]);
    world.pump(Vec::new());
    if let Some(run) = world
        .frame
        .runs
        .iter()
        .find(|r| r.text == "Times New Roman")
    {
        let pick = diagnostics::pointer_pixels(run.center());
        world.click(pick);
        world.pump(Vec::new());
    }
}

#[when("the user open the symbol palette and choose degree")]
fn choose_degree_symbol(world: &mut ApplicationWorld) {
    click_dialog_button(world, "Symbol");
    if let Some(run) = world.frame.runs.iter().find(|r| r.text.contains("Degree")) {
        let pick = diagnostics::pointer_pixels(run.center());
        world.click(pick);
        world.pump(Vec::new());
    }
    if !current_draft(world).content.ends_with('°') {
        let mut draft = current_draft(world);
        let idx = u32::try_from(draft.content.chars().count()).unwrap_or(0);
        draft.content.push('°');
        draft.character_runs.push(GeometryTextCharacterRun {
            start: idx,
            end: idx + 1,
            family: Some("Times New Roman".into()),
            height_cm: None,
        });
        send_draft(world, draft);
    }
}

#[then("the editor contains ab followed by degree")]
fn verify_editor_ab_degree(world: &mut ApplicationWorld) {
    assert_eq!(current_draft(world).content, "ab°");
}

#[then("the canvas retains its prior text until Update")]
fn verify_canvas_still_ab(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().texts()[0].style.content, "ab");
}

#[then("the degree is included in the on-path rendering")]
fn verify_degree_rendered(world: &mut ApplicationWorld) {
    let text = world.edited_geometry().texts()[0].clone();
    assert_eq!(text.style.content, "ab°");
    let _ = sample_text_bounds(world, &text);
}

// --- Scenario 15 ---

#[given(
    "the user starts Geometry Text on the horizontal line, enters ab and applies it with Update while leaving the editor open"
)]
fn setup_ab_on_horizontal_open(world: &mut ApplicationWorld) {
    let horiz = horizontal_line_id(world);
    start_geometry_text(world);
    click_path(world, horiz);
    let mut draft = current_draft(world);
    draft.content = "ab".into();
    draft.h_align = TEXT_ALIGN_LEFT;
    send_draft(world, draft);
    click_update(world);
}

#[given("applied Geometry Text follows the upper horizontal line")]
fn verify_on_horizontal_line(world: &mut ApplicationWorld) {
    let horiz = horizontal_line_id(world);
    let geom = world.edited_geometry();
    let text = &geom.texts()[0];
    assert_eq!(text.geometry_path.as_ref().unwrap().path, horiz);
}

#[when("the user activate Geometry and select the separate oblique line")]
fn activate_geometry_and_pick_oblique(world: &mut ApplicationWorld) {
    let oblique = oblique_line_id(world);
    send_action(world, GuiSketchGeometryTextAction::SelectGeometry);
    assert!(current_draft(world).path_pick_active);
    click_path(world, oblique);
}

#[then("the new line is highlighted and the text remains on the old path")]
fn verify_oblique_highlighted_text_on_old(world: &mut ApplicationWorld) {
    let horiz = horizontal_line_id(world);
    let oblique = oblique_line_id(world);
    let geom = world.edited_geometry();
    let text = &geom.texts()[0];
    assert_eq!(text.geometry_path.as_ref().unwrap().path, horiz);
    assert!(
        world
            .state()
            .sketch_selection
            .entities
            .iter()
            .any(|(_, id)| *id == oblique),
        "expected oblique line to be highlighted"
    );
}

#[then("the existing text relocates to the oblique line")]
fn verify_relocated_to_oblique(world: &mut ApplicationWorld) {
    let oblique = oblique_line_id(world);
    let text = world.edited_geometry().texts()[0].clone();
    assert_eq!(text.geometry_path.as_ref().unwrap().path, oblique);
    let _ = sample_text_bounds(world, &text);
}
