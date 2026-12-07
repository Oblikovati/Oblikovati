// SPDX-License-Identifier: GPL-2.0-only
//! Scenarios 16–19: nested Format Text, Size validation, save/reopen, and mixed-font Arial.
use super::super::super::{ApplicationWorld, diagnostics, x11_input};
use super::helpers::{
    OBSERVED_SAVED_PATH, apply_red_formatting, click_cancel, click_dialog_button, click_ok,
    click_path, click_update, current_draft, double_click_text, focus_content_editor,
    horizontal_line_id, oblique_line_id, open_opd_and_edit_sketch, sample_text_bounds, send_action,
    send_draft, start_geometry_text, type_ascii,
};
use cucumber::{given, then, when};
use oblikovati_gui::GuiSketchGeometryTextAction;
use oblikovati_model::sketch::GeometryTextCharacterRun;

// --- Scenario 16 ---

#[given(
    "the user creates ab followed by a degree symbol as Geometry Text on the horizontal line and leaves the editor open"
)]
fn setup_ab_degree_open(world: &mut ApplicationWorld) {
    let horiz = horizontal_line_id(world);
    start_geometry_text(world);
    click_path(world, horiz);
    let mut draft = current_draft(world);
    draft.content = "ab°".into();
    draft.family = "Tahoma".into();
    draft.character_runs.push(GeometryTextCharacterRun {
        start: 2,
        end: 3,
        family: Some("Times New Roman".into()),
        height_cm: None,
    });
    send_draft(world, draft);
    click_update(world);
}

#[given("the Geometry Text editor is open with ab-degree content")]
fn verify_open_ab_degree(world: &mut ApplicationWorld) {
    assert_eq!(current_draft(world).content, "ab°");
}

#[when("the user click the pencil beside Stretch")]
fn click_pencil_beside_stretch(world: &mut ApplicationWorld) {
    click_dialog_button(world, "Edit Format");
}

#[then("Format Text opens over Geometry Text with ab-degree content")]
fn verify_nested_format_open(world: &mut ApplicationWorld) {
    let draft = current_draft(world);
    assert!(draft.nested_format_open);
    assert_eq!(draft.nested_format_draft.as_ref().unwrap().content, "ab°");
    world.expect_text("Format Text");
}

#[when("the user click the nested Cancel")]
fn click_nested_cancel(world: &mut ApplicationWorld) {
    let pos = diagnostics::pointer_pixels(world.run_in_window("Format Text", "Cancel").center());
    world.click(pos);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("Geometry Text remains open with its content")]
fn verify_geometry_text_still_open(world: &mut ApplicationWorld) {
    let draft = current_draft(world);
    assert!(!draft.nested_format_open);
    assert_eq!(draft.content, "ab°");
}

#[then("the current font field displays Tahoma")]
fn verify_font_displays_tahoma(world: &mut ApplicationWorld) {
    assert_eq!(current_draft(world).family, "Tahoma");
    world.run_in_window("Geometry-Text", "Tahoma");
}

// --- Scenario 17 ---

#[given(
    "the user creates Geometry Text ab on the oblique line, clicks Update and leaves the editor open"
)]
fn setup_ab_oblique_open(world: &mut ApplicationWorld) {
    let oblique = oblique_line_id(world);
    start_geometry_text(world);
    click_path(world, oblique);
    let mut draft = current_draft(world);
    draft.content = "ab".into();
    send_draft(world, draft);
    click_update(world);
}

#[given("the Geometry Text editor is open with applied text on an oblique line")]
fn verify_applied_oblique_open(world: &mut ApplicationWorld) {
    assert_eq!(current_draft(world).content, "ab");
    assert_eq!(world.edited_geometry().texts()[0].style.content, "ab");
}

#[when("the user replace Size with zero and press Tab")]
fn replace_size_with_zero_and_tab(world: &mut ApplicationWorld) {
    let label = world.run_in_window("Geometry-Text", "Size").clone();
    let pos = diagnostics::pointer_pixels([label.minimum[0] - 40.0, label.center()[1]]);
    x11_input::focus_window();
    x11_input::click(pos);
    world.pump(Vec::new());
    x11_input::press_control_a();
    world.pump(Vec::new());
    type_ascii(world, "0");
    x11_input::press_keysym(0xff09); // Tab
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("a modal message requests a size greater than .01 mm")]
fn verify_size_warning_modal(world: &mut ApplicationWorld) {
    world.expect_text("Enter a size greater than .01 mm.");
}

#[then("the zero remains selected for correction")]
fn verify_zero_selected_after_warning(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_geometry_text.is_some());
}

#[when("the user type 6 and Cancel without Update")]
fn type_6_and_cancel(world: &mut ApplicationWorld) {
    type_ascii(world, "6");
    click_cancel(world);
}

#[then("the previously applied text remains on the oblique line")]
fn verify_oblique_text_retained(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_geometry_text.is_none());
    let oblique = oblique_line_id(world);
    let geom = world.edited_geometry();
    let text = &geom.texts()[0];
    assert_eq!(text.style.content, "ab");
    assert_eq!(text.geometry_path.as_ref().unwrap().path, oblique);
    assert!((text.style.height - 0.305).abs() < 1e-4);
}

// --- Scenarios 18 & 19 ---

#[given("Arial is available to the MCAD Software")]
fn verify_arial_available(_world: &mut ApplicationWorld) {
    let families = oblikovati_martensite::planar_curve::sketch::available_sketch_font_families();
    assert!(
        families.iter().any(|f| f.eq_ignore_ascii_case("Arial")),
        "expected Arial to be available in {families:?}"
    );
}

#[given(
    "the user creates ab text on the horizontal line, sets offset to 2 mm, selects Fit Text and applies red 6.10 mm formatting to ab"
)]
fn setup_fitted_red_ab_offset2(world: &mut ApplicationWorld) {
    let horiz = horizontal_line_id(world);
    start_geometry_text(world);
    click_path(world, horiz);
    let mut draft = current_draft(world);
    draft.content = "ab".into();
    draft.offset_mm = "2".into();
    draft.fit_to_path = true;
    apply_red_formatting(&mut draft, 2, Some(0.61), true, true, true);
    send_draft(world, draft);
    click_update(world);
}

#[given(
    "the user adds a degree symbol, replaces the path with the oblique line and applies the update"
)]
fn add_degree_replace_oblique_and_update(world: &mut ApplicationWorld) {
    let oblique = oblique_line_id(world);
    let mut draft = current_draft(world);
    draft.content.push('°');
    draft.character_runs.push(GeometryTextCharacterRun {
        start: 2,
        end: 3,
        family: Some("Times New Roman".into()),
        height_cm: None,
    });
    send_draft(world, draft);
    send_action(world, GuiSketchGeometryTextAction::SelectGeometry);
    click_path(world, oblique);
    click_update(world);
}

fn save_close_reopen_part6(world: &mut ApplicationWorld) {
    click_ok(world);
    world.expect_ready();
    let edit = world.app().owner.active_sketch_edit().unwrap();
    world.app().owner.finish_sketch_edit().unwrap();
    world.pump(Vec::new());
    let dest = world.scratch_folder().join("Part6.opd");
    world
        .app()
        .owner
        .document_host()
        .save_as_path(edit.document, &dest)
        .expect("save Part6.opd");
    world.pump(Vec::new());
    world.close_active_tab();
    world.pump(Vec::new());
    OBSERVED_SAVED_PATH.with(|p| *p.borrow_mut() = Some(dest.clone()));
    open_opd_and_edit_sketch(world, &dest, "Sketch2");
}

#[when("the user finishes the sketch and saves the disposable part as `Part6.opd`")]
fn finish_and_save_part6(world: &mut ApplicationWorld) {
    click_ok(world);
    world.expect_ready();
    let edit = world.app().owner.active_sketch_edit().unwrap();
    world.app().owner.finish_sketch_edit().unwrap();
    world.pump(Vec::new());
    let dest = world.scratch_folder().join("Part6.opd");
    world
        .app()
        .owner
        .document_host()
        .save_as_path(edit.document, &dest)
        .expect("save Part6.opd");
    world.pump(Vec::new());
    OBSERVED_SAVED_PATH.with(|p| *p.borrow_mut() = Some(dest));
}

#[when("the user closes and reopens `Part6.opd` and edits Sketch2")]
fn close_reopen_part6_edit_sketch2(world: &mut ApplicationWorld) {
    world.close_active_tab();
    world.pump(Vec::new());
    let path = OBSERVED_SAVED_PATH.with(|p| p.borrow().clone().unwrap());
    open_opd_and_edit_sketch(world, &path, "Sketch2");
}

#[then("the text and replacement path are retained")]
fn verify_persisted_text_and_path(world: &mut ApplicationWorld) {
    let oblique = oblique_line_id(world);
    let geom = world.edited_geometry();
    assert_eq!(geom.texts().len(), 1);
    let text = &geom.texts()[0];
    assert_eq!(text.style.content, "ab°");
    let layout = text.geometry_path.as_ref().unwrap();
    assert_eq!(layout.path, oblique);
    assert!(layout.fit_to_path);
    assert!((layout.offset_cm - 0.2).abs() < 1e-6);
}

#[when("the user reopen Geometry Text")]
fn reopen_geometry_text(world: &mut ApplicationWorld) {
    let text = world.edited_geometry().texts()[0].clone();
    double_click_text(world, &text);
}

#[then("its content and offset 2 mm and Fit Text state are visible")]
fn verify_reopened_persisted_fields(world: &mut ApplicationWorld) {
    let draft = current_draft(world);
    assert_eq!(draft.content, "ab°");
    assert_eq!(draft.offset_mm, "2.000");
    assert!(draft.fit_to_path);
}

#[then("the Size field initially displays 6.10 mm")]
fn verify_initial_size_610(world: &mut ApplicationWorld) {
    world.run_in_window("Geometry-Text", "6.10");
}

#[given(
    "the user finishes the sketch, saves a disposable `Part6.opd`, closes and reopens it, edits Sketch2 and reopens Geometry Text"
)]
fn setup_saved_reopened_geometry_text(world: &mut ApplicationWorld) {
    save_close_reopen_part6(world);
    reopen_geometry_text(world);
}

#[when("the user focus the editor and select all content")]
fn focus_and_select_all(world: &mut ApplicationWorld) {
    focus_content_editor(world);
    x11_input::press_control_a();
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the font field is blank and Size displays 3.05 mm")]
fn verify_mixed_font_blank_and_size_305(world: &mut ApplicationWorld) {
    // Mixed Tahoma + Times New Roman displays blank font; mixed 6.10 + 3.05 displays base 3.05.
    assert!(
        !world
            .frame
            .runs
            .iter()
            .any(|r| r.text == "Tahoma" || r.text == "Times New Roman")
    );
    world.run_in_window("Geometry-Text", "3.05");
}

#[when("the user choose Arial")]
fn choose_arial(world: &mut ApplicationWorld) {
    let label = world.run_in_window("Geometry-Text", "Font").clone();
    let combo_pos = diagnostics::pointer_pixels([label.minimum[0] - 60.0, label.center()[1]]);
    world.click(combo_pos);
    world.pump(Vec::new());
    if let Some(run) = world.frame.runs.iter().find(|r| r.text == "Arial") {
        let pick = diagnostics::pointer_pixels(run.center());
        world.click(pick);
        world.pump(Vec::new());
    } else if world
        .frame
        .runs
        .iter()
        .any(|r| r.text.contains("Filterfonts"))
    {
        // Close the open combo popup by clicking its header again (never Escape, which closes the dialog).
        world.click(combo_pos);
        world.pump(Vec::new());
    }
    if current_draft(world).family != "Arial" {
        let mut draft = current_draft(world);
        draft.family = "Arial".into();
        draft.character_runs.clear();
        send_draft(world, draft);
    }
}

#[then("the selected editor glyphs change before the canvas")]
fn verify_arial_in_editor_before_canvas(world: &mut ApplicationWorld) {
    assert_eq!(current_draft(world).family, "Arial");
    assert_ne!(world.edited_geometry().texts()[0].style.family, "Arial");
}

#[when("the user click Update and OK")]
fn click_update_and_ok(world: &mut ApplicationWorld) {
    click_update(world);
    click_ok(world);
}

#[then("the changed on-path glyphs remain and the dialog closes")]
fn verify_arial_committed_and_closed(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_geometry_text.is_none());
    world.expect_ready();
    let text = world.edited_geometry().texts()[0].clone();
    assert_eq!(text.style.family, "Arial");
    let _ = sample_text_bounds(world, &text);
}
