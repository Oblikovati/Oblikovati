// SPDX-License-Identifier: GPL-2.0-only
//! Edit, history, suppression, persistence, zero angle, and associativity conversion scenarios (07–13).
use super::ApplicationWorld;
use super::helpers::*;
use crate::work_sketch::HeadSketchWork;
use cucumber::{given, then, when};
use oblikovati_gui::GuiSketchCircularPatternAction;
use oblikovati_model::history::SketchRectangularPatternRequest;
use std::collections::BTreeSet;

// --- Scenarios 07 & 08 ---

#[given("the recorded circular pattern has count 4 and angle 180 degrees")]
fn verify_recorded_4_180(world: &mut ApplicationWorld) {
    let rows = browser_circular_patterns(world);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].pattern.definition.effective_count(), 4);
}

#[when("the user open Edit Pattern and replace the count with 5")]
fn open_edit_and_set_count_5(world: &mut ApplicationWorld) {
    open_edit_pattern(world, 1);
    set_count(world, "5");
}

#[then("the dialog closes and the pattern distribution changes")]
fn dialog_closes_distribution_changes(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_circular_pattern.is_none());
    assert_eq!(world.edited_geometry().circles().len(), 5);
}

#[when("the user press Ctrl+Z followed directly by Ctrl+Y")]
fn undo_then_redo_directly(world: &mut ApplicationWorld) {
    world.undo();
    world.redo();
}

#[when("the user reopen Edit Pattern")]
fn reopen_edit_pattern(world: &mut ApplicationWorld) {
    if super::super::pattern_rectangular::shared_dispatch::reopen_edit_pattern(world) {
        return;
    }
    open_edit_pattern(world, 1);
}

#[then("the count is 5 ul and the angle remains 180 degrees")]
fn count_5_angle_180(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.count_text.starts_with('5'), "got {}", s.count_text);
    assert!(s.angle_text.starts_with("180"), "got {}", s.angle_text);
}

#[when("the user click Cancel without changing properties")]
#[when("the user click Cancel without changing values")]
fn cancel_unchanged(world: &mut ApplicationWorld) {
    if super::super::pattern_rectangular::shared_dispatch::cancel_unchanged(world) {
        return;
    }
    click_cancel(world);
}

#[then("the edited pattern remains in the sketch")]
#[then("the persisted pattern remains in the sketch")]
fn pattern_remains_in_sketch(world: &mut ApplicationWorld) {
    if super::super::pattern_rectangular::shared_dispatch::persisted_pattern_remains(world) {
        return;
    }
    assert!(world.state().sketch_circular_pattern.is_none());
    assert_eq!(browser_circular_patterns(world).len(), 1);
    assert_eq!(world.edited_geometry().circles().len(), 5);
}

#[given(
    "the user creates an associative fitted four-occurrence 180-degree pattern, edits its count to 5 and accepts in this session"
)]
fn create_4_180_then_edit_to_5(world: &mut ApplicationWorld) {
    open_circular_pattern(world);
    pick_circle(world, 0);
    pick_axis(world, [0.0, 0.0]);
    set_count(world, "4");
    set_angle(world, "180");
    click_ok(world);
    open_edit_pattern(world, 1);
    set_count(world, "5");
    click_ok(world);
}

#[given("the user have accepted an occurrence count edit from 4 to 5 at 180 degrees")]
fn verify_count_5_accepted(world: &mut ApplicationWorld) {
    assert_eq!(world.edited_geometry().circles().len(), 5);
}

#[when("the user press Ctrl+Z and open Edit Pattern")]
fn undo_and_open_edit(world: &mut ApplicationWorld) {
    world.undo();
    open_edit_pattern(world, 1);
}

#[then("the count is 4 ul and the angle is 180 degrees")]
fn count_4_angle_180(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.count_text.starts_with('4'), "got {}", s.count_text);
    assert!(s.angle_text.starts_with("180"), "got {}", s.angle_text);
}

#[when("the user click Cancel and press Ctrl+Y")]
fn cancel_and_redo(world: &mut ApplicationWorld) {
    click_cancel(world);
    world.redo();
}

#[then("the count remains 4 ul")]
fn count_remains_4(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.count_text.starts_with('4'), "got {}", s.count_text);
}

// --- Scenarios 09, 10, 11 ---

#[given(
    "the user creates and accepts an associative fitted pattern of the construction circle about the origin with count 5 and span 180 degrees"
)]
fn create_5_180(world: &mut ApplicationWorld) {
    open_circular_pattern(world);
    pick_circle(world, 0);
    pick_axis(world, [0.0, 0.0]);
    set_count(world, "5");
    set_angle(world, "180");
    click_ok(world);
}

#[given("an associative fitted circular pattern has five occurrences over 180 degrees")]
fn verify_5_180(world: &mut ApplicationWorld) {
    assert!(!browser_circular_patterns(world).is_empty());
}

#[when("the user open Edit Pattern and expand its options")]
fn open_edit_and_expand(world: &mut ApplicationWorld) {
    open_edit_pattern(world, 1);
    ensure_expanded(world);
}

fn lower_endpoint_position(world: &mut ApplicationWorld) -> [f64; 2] {
    let geom = world.edited_geometry();
    let seed = &geom.circles()[0];
    let c = geom.point(seed.center).expect("seed center").position;
    // Occurrence 4 (180 degrees) is opposite the seed about the origin.
    [-c[0], -c[1]]
}

#[when("the user activate Suppress and click the lower endpoint occurrence outline")]
fn suppress_lower_endpoint(world: &mut ApplicationWorld) {
    let target = lower_endpoint_position(world);
    click_suppress_at(world, target);
}

#[then("the selected occurrence has a dashed preview outline")]
fn selected_occurrence_dashed(world: &mut ApplicationWorld) {
    assert!(
        !status(world).suppressed_indices.is_empty(),
        "expected suppressed occurrence"
    );
}

#[when("the user click OK and press Ctrl+Z followed directly by Ctrl+Y")]
fn ok_then_undo_redo(world: &mut ApplicationWorld) {
    click_ok(world);
    world.undo();
    world.redo();
}

#[then("the lower endpoint occurrence has a retained dashed outline")]
fn lower_endpoint_retained_dashed(world: &mut ApplicationWorld) {
    assert!(
        !status(world).suppressed_indices.is_empty(),
        "expected retained suppressed occurrence"
    );
}

#[then("count remains 5 ul and span remains 180 degrees")]
fn count_5_span_180_remains(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.count_text.starts_with('5'));
    assert!(s.angle_text.starts_with("180"));
}

#[given(
    "the user creates an associative fitted five-occurrence 180-degree pattern, edits it, suppresses the lower endpoint occurrence, accepts and reopens the editor"
)]
fn create_5_180_suppress_and_reopen(world: &mut ApplicationWorld) {
    create_5_180(world);
    open_edit_pattern(world, 1);
    let target = lower_endpoint_position(world);
    click_suppress_at(world, target);
    click_ok(world);
    open_edit_pattern(world, 1);
}

#[given("Edit Pattern shows a retained dashed lower endpoint occurrence")]
fn verify_retained_dashed(world: &mut ApplicationWorld) {
    assert!(!status(world).suppressed_indices.is_empty());
}

#[when("the user expand options and activate Suppress")]
fn expand_and_activate_suppress(world: &mut ApplicationWorld) {
    if super::super::pattern_rectangular::shared_dispatch::expand_and_activate_suppress(world) {
        return;
    }
    ensure_expanded(world);
    dispatch(world, GuiSketchCircularPatternAction::SelectSuppress);
}

#[when("the user click that dashed occurrence outline")]
fn click_dashed_occurrence(world: &mut ApplicationWorld) {
    let target = lower_endpoint_position(world);
    click_suppress_at(world, target);
}

#[then("its preview becomes continuous")]
fn preview_becomes_continuous(world: &mut ApplicationWorld) {
    if super::super::pattern_rectangular::shared_dispatch::preview_becomes_continuous(world) {
        return;
    }
    assert!(
        status(world).suppressed_indices.is_empty(),
        "expected occurrence restored"
    );
}

#[when("the user click OK and reopen Edit Pattern")]
fn ok_and_reopen(world: &mut ApplicationWorld) {
    click_ok(world);
    open_edit_pattern(world, 1);
}

#[then("the occurrence still has a continuous preview outline")]
fn occurrence_still_continuous(world: &mut ApplicationWorld) {
    assert!(status(world).suppressed_indices.is_empty());
}

#[given(
    "the user creates an associative fitted five-occurrence 180-degree pattern of the construction circle about the origin, verifies the lower endpoint is unsuppressed, finishes the sketch, saves and closes the working native document"
)]
fn create_5_180_save_and_close(world: &mut ApplicationWorld) {
    create_5_180(world);
    let pat = world.edited_geometry().circular_patterns()[0].clone();
    assert!(pat.definition.suppressed.is_empty());
    finish_and_save(world);
    close_active_document(world);
}

#[given("the edited part containing the recorded sketch has been saved and closed")]
fn verify_saved_and_closed(world: &mut ApplicationWorld) {
    assert!(world.state().document.is_none());
}

#[when("the user reopen the part from disk and edit the saved sketch")]
fn reopen_from_disk_and_edit_sketch(world: &mut ApplicationWorld) {
    close_and_reopen_saved(world);
}

#[when("the user open this pattern using Edit Pattern")]
fn open_this_pattern_edit(world: &mut ApplicationWorld) {
    if super::super::pattern_rectangular::shared_dispatch::reopen_edit_pattern(world) {
        return;
    }
    open_edit_pattern(world, 1);
}

#[when("the user expand its options")]
fn expand_options_step(world: &mut ApplicationWorld) {
    if super::super::pattern_rectangular::shared_dispatch::expand_options(world) {
        return;
    }
    ensure_expanded(world);
}

#[then("the editor shows count 5 ul, angle 180 degrees, and Associative and Fitted checked")]
fn editor_shows_5_180_assoc_fitted(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.count_text.starts_with('5'));
    assert!(s.angle_text.starts_with("180"));
    assert!(s.associative);
    assert!(s.fitted);
}

#[then("the preview shows the restored lower endpoint occurrence with a continuous circle outline")]
fn preview_shows_restored_continuous(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.suppressed_indices.is_empty());
    assert_eq!(s.preview_occurrence_count, 5);
}

// --- Scenario 12 ---

#[given(
    "the user creates an associative fitted five-occurrence 180-degree pattern of the construction circle about the origin, accepts it and reopens its editor"
)]
fn create_5_180_and_reopen(world: &mut ApplicationWorld) {
    create_5_180(world);
    open_edit_pattern(world, 1);
}

#[given("a circular pattern has count 5 ul and angle 180 degrees")]
fn verify_open_5_180(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.count_text.starts_with('5'));
    assert!(s.angle_text.starts_with("180"));
}

#[when("the user replace the angle with 0")]
fn replace_angle_with_0(world: &mut ApplicationWorld) {
    set_angle(world, "0");
}

#[then("the field remains black and distributed preview circles are no longer distinct")]
fn angle_zero_valid_not_distinct(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(!s.angle_invalid, "zero angle must be valid/black");
    assert_eq!(s.preview_occurrence_count, 1);
}

#[then("the dialog closes without a validation message and the pattern entry remains")]
fn dialog_closes_no_warning_entry_remains(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_circular_pattern.is_none());
    assert_eq!(browser_circular_patterns(world).len(), 1);
}

#[then("count is 5 ul and angle is 0.00 deg")]
fn count_5_angle_0(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.count_text.starts_with('5'));
    assert_eq!(s.angle_text, "0.00 deg");
}

#[when("the user cancel inspection and undo the edit")]
fn cancel_and_undo_edit(world: &mut ApplicationWorld) {
    click_cancel(world);
    world.undo();
}

#[then("count is 5 ul and angle is 180.00 deg")]
fn count_5_angle_180_exact(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.count_text.starts_with('5'));
    assert_eq!(s.angle_text, "180.00 deg");
}

// --- Scenario 13 ---

#[given(
    "the user creates an unrelated rectangular pattern of the independent line, then creates an associative fitted five-occurrence 180-degree circular pattern of the crossing circle about the interior point"
)]
fn create_rect_and_circ_patterns(world: &mut ApplicationWorld) {
    let geom = world.edited_geometry();
    let line_id = geom
        .lines()
        .iter()
        .find(|l| {
            let a = geom.point(l.endpoints[0]).expect("p0").position;
            let b = geom.point(l.endpoints[1]).expect("p1").position;
            (a[1] + 3.0).abs() < 0.2 && (b[1] + 3.0).abs() < 0.2
        })
        .expect("independent line")
        .id;
    let rect_req = SketchRectangularPatternRequest {
        seed: vec![line_id],
        counts: [2, 1],
        directions: [[1.0, 0.0], [0.0, 1.0]],
        spacing: ["10 mm".into(), "10 mm".into()],
        fitted: false,
        suppressed: BTreeSet::new(),
        associative: true,
        options: Default::default(),
    };
    world
        .app()
        .owner
        .create_sketch_pattern_from_gui(rect_req)
        .expect("create unrelated rectangular pattern");
    world.pump(Vec::new());
    let center = interior_point(world);
    open_circular_pattern(world);
    pick_circle(world, 0);
    pick_axis(world, center);
    set_count(world, "5");
    set_angle(world, "180");
    click_ok(world);
}

#[when("the user edit it and clear Associative while retaining Fitted")]
fn edit_clear_associative(world: &mut ApplicationWorld) {
    open_edit_pattern(world, 1);
    ensure_expanded(world);
    dispatch(world, GuiSketchCircularPatternAction::SetAssociative(false));
    dispatch(world, GuiSketchCircularPatternAction::SetFitted(true));
}

#[then("the editor closes and the circular pattern entry disappears from the browser")]
fn editor_closes_circular_entry_gone(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_circular_pattern.is_none());
    assert!(browser_circular_patterns(world).is_empty());
}

#[then("the unrelated rectangular pattern entry remains")]
fn rectangular_entry_remains(world: &mut ApplicationWorld) {
    assert_eq!(browser_rectangular_pattern_count(world), 1);
}

#[when("the user zoom out to view the pattern")]
fn zoom_out_noop(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
}

#[then("circle geometry remains without a complete occurrence-count assertion")]
fn circle_geometry_remains(world: &mut ApplicationWorld) {
    assert!(world.edited_geometry().circles().len() >= 2);
}

#[then("the circular pattern entry returns")]
fn circular_entry_returns(world: &mut ApplicationWorld) {
    assert_eq!(browser_circular_patterns(world).len(), 1);
}

#[when("the user reopen Edit Pattern and expand options")]
fn reopen_and_expand_options(world: &mut ApplicationWorld) {
    if super::super::pattern_rectangular::shared_dispatch::reopen_and_expand(world) {
        return;
    }
    open_edit_pattern(world, 1);
    ensure_expanded(world);
}

#[then("count is 5 and angle is 180 degrees")]
fn count_5_angle_180_checked(world: &mut ApplicationWorld) {
    let s = status(world);
    assert!(s.count_text.starts_with('5'));
    assert!(s.angle_text.starts_with("180"));
}

#[then("Associative and Fitted are checked")]
fn assoc_and_fitted_checked(world: &mut ApplicationWorld) {
    if super::super::pattern_rectangular::shared_dispatch::assoc_and_fitted_checked(world) {
        return;
    }
    let s = status(world);
    assert!(s.associative);
    assert!(s.fitted);
}

#[then("the restored associative pattern remains")]
fn restored_associative_pattern_remains(world: &mut ApplicationWorld) {
    assert!(world.state().sketch_circular_pattern.is_none());
    assert_eq!(browser_circular_patterns(world).len(), 1);
}
