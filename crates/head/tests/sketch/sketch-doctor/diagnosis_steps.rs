// SPDX-License-Identifier: GPL-2.0-only
//! Step definitions for `sketch-doctor` scenarios 06, 07, 08, 18, and 19.
use super::super::super::{ApplicationWorld, diagnostics};
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_gui::{
    GuiSketchDoctorChecks, GuiSketchDoctorKind, GuiSketchDoctorStage, GuiSketchDoctorTreatment,
};

#[given(
    regex = r"^a writable copy of `(fixtures/cad/(?:sketch-doctor|region-properties)/[^`]+\.opd)` is open with Sketch1 being edited$"
)]
fn open_sketch_doctor_fixture(world: &mut ApplicationWorld, relative: String) {
    open_fixture_sketch1(world, &relative);
}

// --- Scenario 08: Diagnose only open loops ---

#[given("the user opens Sketch Diagnostics and Diagnose Sketch")]
fn given_opens_sketch_diagnostics_and_diagnose(world: &mut ApplicationWorld) {
    open_diagnose_sketch(world);
}

#[given("Diagnose Sketch initially has all five tests checked")]
fn given_diagnose_all_five_checked(world: &mut ApplicationWorld) {
    assert_eq!(diagnose_checks(world), GuiSketchDoctorChecks::all());
}

#[when("the user unchecks each test except Open loops and clicks OK")]
fn when_uncheck_all_except_open_loops_and_ok(world: &mut ApplicationWorld) {
    for label in [
        "Redundant points",
        "Missing coincident constraints",
        "Overlapping curves",
        "Self-intersecting loops",
    ] {
        toggle_diagnose_checkbox(world, label);
    }
    let checks = diagnose_checks(world);
    assert!(checks.open_loops);
    assert!(
        !checks.redundant_points
            && !checks.missing_coincident
            && !checks.overlapping_curves
            && !checks.self_intersecting_loops
    );
    click_window_button(world, "Diagnose Sketch", "OK");
}

#[then("the problem tree contains Open loop findings")]
fn then_tree_contains_open_loop(world: &mut ApplicationWorld) {
    let text = world.window_text("Sketch Diagnostics");
    assert!(
        text.contains("Openloop"),
        "expected Open loop findings in Sketch Diagnostics: {text:?}"
    );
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
        "expected OpenLoop finding"
    );
}

#[then("the first visible finding is selected and highlights an open arc")]
fn then_first_finding_highlights_open_arc(world: &mut ApplicationWorld) {
    let panel = world
        .state()
        .sketch_doctor
        .panel
        .expect("expected Sketch Diagnostics panel");
    assert_eq!(panel.selected_finding, Some(0));
    let highlighted = world
        .app()
        .owner
        .sketch_doctor_highlight_entities()
        .expect("expected active diagnostic highlight");
    let geometry = world.edited_geometry();
    assert!(
        highlighted.iter().any(|&id| geometry.arc(id).is_ok()),
        "expected highlighted entity to be an open arc: {highlighted:?}"
    );
    assert!(
        world.state().sketch_doctor.highlight.is_some(),
        "expected viewport green highlight overlay"
    );
}

// --- Scenario 06: Accept an empty diagnostic test selection ---

#[given("Sketch Diagnostics is open with an empty problem list")]
fn given_sketch_diagnostics_open_empty(world: &mut ApplicationWorld) {
    world.start_empty_sketch();
    open_sketch_diagnostics(world);
    let panel = world
        .state()
        .sketch_doctor
        .panel
        .expect("expected Sketch Diagnostics panel");
    assert!(panel.findings.is_empty());
}

#[when("the user opens Diagnose Sketch and unchecks each of the five tests")]
fn when_open_diagnose_uncheck_all_five(world: &mut ApplicationWorld) {
    open_diagnose_sketch(world);
    for label in FIVE_CHECKS {
        toggle_diagnose_checkbox(world, label);
    }
    let checks = diagnose_checks(world);
    assert!(
        !checks.redundant_points
            && !checks.missing_coincident
            && !checks.overlapping_curves
            && !checks.open_loops
            && !checks.self_intersecting_loops
    );
}

#[then("the wizard returns with an empty problem tree and Next disabled")]
fn then_wizard_empty_next_disabled(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Diagnose Sketch").is_none());
    assert!(diagnostics::window_geometry("Sketch Diagnostics").is_some());
    let panel = world
        .state()
        .sketch_doctor
        .panel
        .expect("expected Sketch Diagnostics panel");
    assert!(panel.findings.is_empty());
    assert!(panel.selected_finding.is_none());
    assert!(!world.run_is_enabled("Next"));
}

#[then("no validation message appears")]
fn then_no_validation_message(world: &mut ApplicationWorld) {
    let text = world.window_text("Sketch Diagnostics");
    assert!(
        !text.to_lowercase().contains("error") && !text.to_lowercase().contains("invalid"),
        "unexpected validation message: {text:?}"
    );
}

#[when("the user reopens Diagnose Sketch")]
fn when_reopen_diagnose_sketch(world: &mut ApplicationWorld) {
    open_diagnose_sketch(world);
}

#[then("all five tests are checked again")]
fn then_all_five_checked_again(world: &mut ApplicationWorld) {
    assert_eq!(diagnose_checks(world), GuiSketchDoctorChecks::all());
}

// --- Scenario 07: Overlapping curves offers Edit Sketch treatment ---

#[given("the user runs diagnosis with all five tests checked")]
fn given_runs_diagnosis_all_five(world: &mut ApplicationWorld) {
    run_diagnosis_all_five(world);
}

#[given("the diagnosis has an Overlapping curves finding")]
fn given_has_overlapping_curves_finding(world: &mut ApplicationWorld) {
    let panel = world
        .state()
        .sketch_doctor
        .panel
        .expect("expected Sketch Diagnostics panel");
    assert!(
        panel
            .findings
            .iter()
            .any(|f| f.kind == GuiSketchDoctorKind::OverlappingCurves),
        "expected OverlappingCurves finding, saw {:?}",
        panel.findings
    );
}

#[when("the user selects the finding and advances to Examine")]
fn when_select_overlapping_and_examine(world: &mut ApplicationWorld) {
    click_window_button(world, "Sketch Diagnostics", "Overlapping curves");
    click_window_button(world, "Sketch Diagnostics", "Next");
    let panel = world
        .state()
        .sketch_doctor
        .panel
        .expect("expected Sketch Diagnostics panel");
    assert_eq!(panel.stage, GuiSketchDoctorStage::Examine);
}

#[then("the affected oblique geometry is highlighted")]
fn then_oblique_geometry_highlighted(world: &mut ApplicationWorld) {
    let entities = world
        .app()
        .owner
        .sketch_doctor_highlight_entities()
        .expect("expected overlapping geometry highlight");
    assert_eq!(
        entities.len(),
        2,
        "expected both overlapping lines highlighted"
    );
    assert!(world.state().sketch_doctor.highlight.is_some());
}

#[then("the explanation recommends editing overlapping geometry")]
fn then_explanation_recommends_editing_overlap(world: &mut ApplicationWorld) {
    let text = world.window_text("Sketch Diagnostics").to_lowercase();
    assert!(
        text.contains("overlap") && text.contains("edit"),
        "expected overlapping edit explanation: {text:?}"
    );
}

#[when("the user clicks Unhighlight Problem then Highlight Problem")]
fn when_unhighlight_then_highlight(world: &mut ApplicationWorld) {
    click_window_button(world, "Sketch Diagnostics", "Unhighlight Problem");
    assert!(
        world
            .app()
            .owner
            .sketch_doctor_highlight_entities()
            .is_none(),
        "expected highlight to disappear after Unhighlight Problem"
    );
    click_window_button(world, "Sketch Diagnostics", "Highlight Problem");
}

#[then("the diagnostic highlight disappears then returns")]
fn then_highlight_disappears_then_returns(world: &mut ApplicationWorld) {
    assert!(
        world
            .app()
            .owner
            .sketch_doctor_highlight_entities()
            .is_some(),
        "expected highlight to return after Highlight Problem"
    );
    assert!(world.state().sketch_doctor.highlight.is_some());
}

#[when("the user advances to Treat")]
fn when_advance_to_treat(world: &mut ApplicationWorld) {
    click_window_button(world, "Sketch Diagnostics", "Next");
    let panel = world
        .state()
        .sketch_doctor
        .panel
        .expect("expected Sketch Diagnostics panel");
    assert_eq!(panel.stage, GuiSketchDoctorStage::Treat);
}

#[then("Edit Sketch is the only displayed treatment")]
fn then_edit_sketch_only_treatment(world: &mut ApplicationWorld) {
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
    assert_eq!(
        selected.treatments,
        vec![GuiSketchDoctorTreatment::EditSketch]
    );
    let text = world.window_text("Sketch Diagnostics");
    assert!(text.contains("EditSketch"));
    assert!(!text.contains("CloseLoop"));
}

#[then("Return To Sketch Environment information requests manual resolution")]
fn then_return_to_sketch_info_shown(world: &mut ApplicationWorld) {
    assert!(
        diagnostics::window_geometry("Return To Sketch Environment").is_some(),
        "expected Return To Sketch Environment dialog"
    );
    let text = world
        .window_text("Return To Sketch Environment")
        .to_lowercase();
    assert!(
        text.contains("manual") || text.contains("edit"),
        "expected manual resolution message: {text:?}"
    );
}

#[when("the user acknowledges OK")]
fn when_acknowledge_ok(world: &mut ApplicationWorld) {
    click_window_button(world, "Return To Sketch Environment", "OK");
}

#[then("the dialog closes and the diagnostic highlight is no longer visible")]
fn then_dialog_closes_highlight_gone(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Return To Sketch Environment").is_none());
    assert!(diagnostics::window_geometry("Sketch Diagnostics").is_none());
    assert!(
        world
            .app()
            .owner
            .sketch_doctor_highlight_entities()
            .is_none()
    );
    assert!(world.state().sketch_doctor.highlight.is_none());
    world.expect_ready();
}

// --- Scenario 18: Isolated free point does not establish a redundant-point finding ---

#[given("an isolated point, an endpoint-joined rectangle and a separate open arc are present")]
fn given_rectangle_point_arc_present(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 4, "expected 4 rectangle edges");
    assert_eq!(geometry.arcs().len(), 1, "expected 1 open arc");
    assert!(
        geometry.points().len() >= 5,
        "expected standalone point + corners"
    );
}

#[when("the user runs diagnosis with all five tests checked and scrolls to the bottom")]
fn when_diagnose_all_five_and_scroll(world: &mut ApplicationWorld) {
    run_diagnosis_all_five(world);
}

#[then("the recorded result viewports show Open loop findings")]
fn then_viewports_show_open_loop_findings(world: &mut ApplicationWorld) {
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
        "expected Open loop findings"
    );
    assert!(
        panel
            .findings
            .iter()
            .all(|f| f.kind != GuiSketchDoctorKind::RedundantPoint),
        "isolated point must not produce a RedundantPoint finding: {:?}",
        panel.findings
    );
}

#[then("Ready returns with the point and closed rectangle retained")]
fn then_ready_with_point_and_rectangle(world: &mut ApplicationWorld) {
    world.expect_ready();
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 4);
    assert_eq!(geometry.arcs().len(), 1);
    assert_eq!(geometry, baseline_geometry());
}

// --- Scenario 19: Toggle problem highlighting and navigate Back without repair ---

#[given("the sketch contains an isolated horizontal line")]
fn given_isolated_horizontal_line(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 1);
}

#[when("all five diagnostic tests are run")]
fn when_all_five_tests_run(world: &mut ApplicationWorld) {
    run_diagnosis_all_five(world);
}

#[then("the first visible Open loop highlights that line")]
fn then_first_open_loop_highlights_line(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let line_id = geometry.lines()[0].id;
    let highlighted = world
        .app()
        .owner
        .sketch_doctor_highlight_entities()
        .expect("expected diagnostic highlight");
    assert_eq!(highlighted, vec![line_id]);
}

#[when("Examine is opened and Unhighlight Problem is clicked")]
fn when_examine_and_unhighlight(world: &mut ApplicationWorld) {
    click_window_button(world, "Sketch Diagnostics", "Next");
    click_window_button(world, "Sketch Diagnostics", "Unhighlight Problem");
}

#[then("the green highlight disappears and Highlight Problem is offered")]
fn then_green_highlight_gone_highlight_offered(world: &mut ApplicationWorld) {
    assert!(
        world
            .app()
            .owner
            .sketch_doctor_highlight_entities()
            .is_none()
    );
    assert!(world.state().sketch_doctor.highlight.is_none());
    let text = world.window_text("Sketch Diagnostics");
    assert!(
        text.contains("HighlightProblem"),
        "expected Highlight Problem button: {text:?}"
    );
}

#[when("Highlight Problem is clicked")]
fn when_highlight_problem_clicked(world: &mut ApplicationWorld) {
    click_window_button(world, "Sketch Diagnostics", "Highlight Problem");
}

#[then("the green highlight returns")]
fn then_green_highlight_returns(world: &mut ApplicationWorld) {
    assert!(
        world
            .app()
            .owner
            .sketch_doctor_highlight_entities()
            .is_some()
    );
    assert!(world.state().sketch_doctor.highlight.is_some());
}

#[when("Treat is opened and Back is clicked")]
fn when_treat_opened_and_back_clicked(world: &mut ApplicationWorld) {
    click_window_button(world, "Sketch Diagnostics", "Next");
    let panel = world
        .state()
        .sketch_doctor
        .panel
        .expect("expected Sketch Diagnostics panel");
    assert_eq!(panel.stage, GuiSketchDoctorStage::Treat);
    click_window_button(world, "Sketch Diagnostics", "Back");
}

#[then("Examine returns with the diagnostic highlight retained")]
fn then_examine_returns_highlight_retained(world: &mut ApplicationWorld) {
    let panel = world
        .state()
        .sketch_doctor
        .panel
        .expect("expected Sketch Diagnostics panel");
    assert_eq!(panel.stage, GuiSketchDoctorStage::Examine);
    assert!(
        world
            .app()
            .owner
            .sketch_doctor_highlight_entities()
            .is_some()
    );
    assert!(world.state().sketch_doctor.highlight.is_some());
}

#[then("the wizard closes with no applied repair")]
fn then_wizard_closes_no_repair(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Sketch Diagnostics").is_none());
    world.expect_ready();
    assert_eq!(world.edited_geometry(), baseline_geometry());
}
