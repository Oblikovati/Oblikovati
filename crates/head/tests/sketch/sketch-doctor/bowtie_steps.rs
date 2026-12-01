// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for `sketch-doctor` bow-tie scenarios 10–14.
use super::super::super::{ApplicationWorld, diagnostics};
use super::helpers::*;
use crate::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_gui::{
    GuiSketchDoctorKind, GuiSketchDoctorStage, GuiSketchDoctorTreatment, GuiSketchTool,
};
use oblikovati_viewport::ViewportPhysicalKey;

// --- Scenario 10: Diagnose a newly drawn bow-tie ---

#[given("the four-edge bow-tie is present in the sketch")]
fn given_four_edge_bowtie(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 4, "expected 4 bow-tie edges");
}

#[when("the user accepts the five checked diagnostics")]
fn when_accept_five_checked_diagnostics(world: &mut ApplicationWorld) {
    run_diagnosis_all_five(world);
}

#[then("the first finding is Self-intersecting loop")]
fn then_first_finding_self_intersecting(world: &mut ApplicationWorld) {
    let panel = world
        .state()
        .sketch_doctor
        .panel
        .expect("expected Sketch Diagnostics panel");
    let first = panel
        .findings
        .first()
        .expect("expected at least one finding");
    assert_eq!(first.kind, GuiSketchDoctorKind::SelfIntersectingLoop);
}

#[then("the bow-tie edges and crossing are highlighted")]
fn then_bowtie_edges_and_crossing_highlighted(world: &mut ApplicationWorld) {
    let entities = world
        .app()
        .owner
        .sketch_doctor_highlight_entities()
        .expect("expected highlighted bow-tie edges");
    assert_eq!(
        entities.len(),
        4,
        "expected all 4 bow-tie edges highlighted"
    );
    let crossings = world.app().owner.sketch_doctor_highlight_crossings();
    assert!(
        !crossings.is_empty(),
        "expected bow-tie crossing point highlighted"
    );
    save_crossing(crossings[0]);
    let highlight = world
        .state()
        .sketch_doctor
        .highlight
        .expect("expected viewport highlight");
    assert!(!highlight.sketch_crossings.is_empty());
    let _ = world.sketch_pixel_of(highlight.sketch_crossings[0]);
}

#[when("the user advances through Examine and Treat")]
fn when_advance_examine_and_treat(world: &mut ApplicationWorld) {
    click_window_button(world, "Sketch Diagnostics", "Next");
    let examine_text = world.window_text("Sketch Diagnostics");
    world.observed_rows = Some(examine_text);
    click_window_button(world, "Sketch Diagnostics", "Next");
    let panel = world
        .state()
        .sketch_doctor
        .panel
        .expect("expected Sketch Diagnostics panel");
    assert_eq!(panel.stage, GuiSketchDoctorStage::Treat);
}

#[then("the explanation suggests an intersection point or construction geometry")]
fn then_explanation_suggests_point_or_construction(world: &mut ApplicationWorld) {
    let text = world.observed_rows.as_deref().unwrap_or("").to_lowercase();
    assert!(
        text.contains("intersection") && text.contains("construction"),
        "expected intersection point / construction explanation: {text:?}"
    );
}

#[then("Close Loop and Edit Sketch are offered")]
fn then_close_loop_and_edit_sketch_offered(world: &mut ApplicationWorld) {
    let panel = world
        .state()
        .sketch_doctor
        .panel
        .expect("expected Sketch Diagnostics panel");
    let selected = panel
        .findings
        .iter()
        .find(|f| Some(f.id) == panel.selected_finding)
        .expect("expected selected finding");
    assert!(
        selected
            .treatments
            .contains(&GuiSketchDoctorTreatment::CloseLoop)
    );
    assert!(
        selected
            .treatments
            .contains(&GuiSketchDoctorTreatment::EditSketch)
    );
    let text = world.window_text("Sketch Diagnostics");
    assert!(text.contains("CloseLoop") && text.contains("EditSketch"));
}

#[when("the user selects Edit Sketch and finish")]
fn when_select_edit_sketch_and_finish(world: &mut ApplicationWorld) {
    click_window_button(world, "Sketch Diagnostics", "Edit Sketch");
    click_window_button(world, "Sketch Diagnostics", "Finish");
}

#[then("an information dialog hands control back to sketch editing")]
fn then_info_dialog_hands_back_to_sketch(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry("Return To Sketch Environment").is_some(),
        "expected Return To Sketch Environment info dialog"
    );
    click_window_button(world, "Return To Sketch Environment", "OK");
    assert!(diagnostics::window_geometry("Sketch Diagnostics").is_none());
    world.expect_ready();
}

// --- Scenario 11: Crossing-point attempt retains self-intersection finding ---

#[given(
    "the user runs diagnosis with all five tests checked and obtains a Self-intersecting loop finding"
)]
fn given_runs_all_five_and_gets_self_intersecting(world: &mut ApplicationWorld) {
    run_diagnosis_all_five(world);
    let panel = world
        .state()
        .sketch_doctor
        .panel
        .expect("expected Sketch Diagnostics panel");
    assert_eq!(
        panel.findings.first().map(|f| f.kind),
        Some(GuiSketchDoctorKind::SelfIntersectingLoop)
    );
    let crossings = world.app().owner.sketch_doctor_highlight_crossings();
    assert!(!crossings.is_empty());
    save_crossing(crossings[0]);
}

#[given("the user returns to sketch editing")]
fn given_returns_to_sketch_editing(world: &mut ApplicationWorld) {
    click_window_button(world, "Sketch Diagnostics", "Cancel");
    world.expect_ready();
}

#[when("the user invokes Point and clicks the recorded crossing then press Escape")]
fn when_invoke_point_at_crossing_and_escape(world: &mut ApplicationWorld) {
    let crossing = recorded_crossing();
    let before = world.edited_geometry().points().len();
    world
        .app()
        .owner
        .place_sketch_tool_from_gui(GuiSketchTool::Point)
        .expect("start Point tool");
    world.pump(Vec::new());
    let px = world.sketch_pixel_of(crossing);
    synthetic_click(world, px);
    world.escape();
    world.pump(Vec::new());
    assert!(
        world.edited_geometry().points().len() > before,
        "expected point placed at crossing"
    );
}

#[when("the user diagnoses again with the five tests checked")]
fn when_diagnose_again_all_five(world: &mut ApplicationWorld) {
    run_diagnosis_all_five(world);
}

#[then("Self-intersecting loop is still the first finding")]
fn then_self_intersecting_still_first(world: &mut ApplicationWorld) {
    then_first_finding_self_intersecting(world);
}

// --- Scenario 12: Construction diagonal changes the highlighted profile ---

#[given("the user adds a point at the crossing and returns to Ready")]
fn given_add_point_at_crossing_ready(world: &mut ApplicationWorld) {
    save_crossing([0.0, 0.0]);
    when_invoke_point_at_crossing_and_escape(world);
    world.expect_ready();
}

#[when("the user converts its descending diagonal to Construction")]
#[given("the user converts the descending diagonal to Construction")]
#[given("the user converts the descending bow-tie diagonal to Construction in this session")]
fn convert_descending_diagonal_to_construction(world: &mut ApplicationWorld) {
    let diag = descending_diagonal_id(&world.edited_geometry());
    convert_line_to_construction(world, diag);
}

#[when("the user opens diagnosis and leave only Self-intersecting loops checked")]
fn when_open_diagnosis_only_self_intersecting(world: &mut ApplicationWorld) {
    open_diagnose_sketch(world);
    for label in [
        "Redundant points",
        "Missing coincident constraints",
        "Overlapping curves",
        "Open loops",
    ] {
        toggle_diagnose_checkbox(world, label);
    }
    let checks = diagnose_checks(world);
    assert!(checks.self_intersecting_loops && !checks.open_loops);
    click_window_button(world, "Diagnose Sketch", "OK");
}

#[then("the returned first finding is Open loop")]
fn then_returned_first_finding_open_loop(world: &mut ApplicationWorld) {
    let panel = world
        .state()
        .sketch_doctor
        .panel
        .expect("expected Sketch Diagnostics panel");
    assert_eq!(
        panel.findings.first().map(|f| f.kind),
        Some(GuiSketchDoctorKind::OpenLoop)
    );
}

#[then("its highlight follows the three remaining profile edges")]
fn then_highlight_follows_three_edges(world: &mut ApplicationWorld) {
    let entities = world
        .app()
        .owner
        .sketch_doctor_highlight_entities()
        .expect("expected Open loop highlight");
    assert_eq!(
        entities.len(),
        3,
        "expected 3 remaining profile edges highlighted"
    );
}

#[then("the construction diagonal is excluded from that highlight")]
fn then_construction_diagonal_excluded(world: &mut ApplicationWorld) {
    let diag = descending_diagonal_id(&world.edited_geometry());
    let entities = world
        .app()
        .owner
        .sketch_doctor_highlight_entities()
        .expect("expected Open loop highlight");
    assert!(
        !entities.contains(&diag),
        "construction diagonal {diag:?} must be excluded from highlight {entities:?}"
    );
}

// --- Scenario 13: Diagnostic list includes an unchecked category ---

#[given("the post-conversion diagnostic selection shows only Self-intersecting loops checked")]
fn given_only_self_intersecting_checked(world: &mut ApplicationWorld) {
    open_diagnose_sketch(world);
    for label in [
        "Redundant points",
        "Missing coincident constraints",
        "Overlapping curves",
        "Open loops",
    ] {
        toggle_diagnose_checkbox(world, label);
    }
    let checks = diagnose_checks(world);
    assert!(checks.self_intersecting_loops);
    assert!(
        !checks.redundant_points
            && !checks.missing_coincident
            && !checks.overlapping_curves
            && !checks.open_loops
    );
}

#[then("the resulting tree includes Open loop findings")]
fn then_resulting_tree_includes_open_loop(world: &mut ApplicationWorld) {
    let panel = world
        .state()
        .sketch_doctor
        .panel
        .expect("expected Sketch Diagnostics panel");
    assert!(
        panel
            .findings
            .iter()
            .any(|f| f.kind == GuiSketchDoctorKind::OpenLoop),
        "expected Open loop findings in tree"
    );
    let text = world.window_text("Sketch Diagnostics");
    assert!(text.contains("Openloop"));
}

// --- Scenario 14: Diagnose after Undo and redoes of construction conversion ---

#[when("the user undoes and diagnose with all five tests checked")]
fn when_undo_and_diagnose_all_five(world: &mut ApplicationWorld) {
    press_ctrl_key(world, ViewportPhysicalKey::Z);
    let diag = descending_diagonal_id(&world.edited_geometry());
    assert!(
        !world
            .edited_geometry()
            .is_construction(diag)
            .expect("construction flag"),
        "expected Undo to restore non-construction diagonal"
    );
    run_diagnosis_all_five(world);
}

#[then("the first finding is Self-intersecting loop and all four edges are highlighted")]
fn then_self_intersecting_and_four_edges(world: &mut ApplicationWorld) {
    then_first_finding_self_intersecting(world);
    let entities = world
        .app()
        .owner
        .sketch_doctor_highlight_entities()
        .expect("expected highlight");
    assert_eq!(entities.len(), 4);
}

#[when("the user cancels then redo and diagnose with all five tests checked")]
fn when_cancel_redo_diagnose_all_five(world: &mut ApplicationWorld) {
    click_window_button(world, "Sketch Diagnostics", "Cancel");
    press_ctrl_key(world, ViewportPhysicalKey::Y);
    let diag = descending_diagonal_id(&world.edited_geometry());
    assert!(
        world
            .edited_geometry()
            .is_construction(diag)
            .expect("construction flag"),
        "expected Redo to reapply construction diagonal"
    );
    run_diagnosis_all_five(world);
}

#[then("the first finding is Open loop and three profile edges are highlighted")]
fn then_open_loop_and_three_edges(world: &mut ApplicationWorld) {
    then_returned_first_finding_open_loop(world);
    then_highlight_follows_three_edges(world);
    then_construction_diagonal_excluded(world);
}

#[then("Ready returns with the construction edit retained")]
fn then_ready_with_construction_retained(world: &mut ApplicationWorld) {
    world.expect_ready();
    let diag = descending_diagonal_id(&world.edited_geometry());
    assert!(
        world
            .edited_geometry()
            .is_construction(diag)
            .expect("construction flag"),
        "expected construction edit to remain after Cancel"
    );
}
