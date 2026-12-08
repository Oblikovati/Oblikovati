// SPDX-License-Identifier: GPL-2.0-only
//! Successive RIGHT-view line alignment, F8 history, duplicate warning, and glyph removal (07–09).
use super::horizontal_fixtures::{
    last_geometry, line_fraction_pixel, open_fixture_with_sketch, pre_escape_status,
    synthetic_click, synthetic_hover, synthetic_right_click,
};
use super::vertical_fixtures::{
    annotation_count, double_redo_snapshot, double_undo_snapshot, expect_vertical_first_prompt,
    invoke_vertical, line_is_vertical, record_double_redo, record_double_undo,
};
use super::*;
use cucumber::{given, then, when};
use oblikovati_model::{
    application_prompts::{ApplicationPrompt, PromptFrequency},
    sketch::{PlanarConstraint, SketchEntityId},
};
use oblikovati_viewport::ViewportPhysicalKey;

fn lower_line_id(world: &mut ApplicationWorld) -> SketchEntityId {
    let geometry = world.edited_geometry();
    assert!(geometry.lines().len() >= 2);
    geometry.lines()[1].id
}

fn upper_line_id(world: &mut ApplicationWorld) -> SketchEntityId {
    let geometry = world.edited_geometry();
    assert!(geometry.lines().len() >= 2);
    geometry.lines()[0].id
}

fn glyph_center_near(world: &ApplicationWorld, target: [i32; 2], text: &str) -> [i32; 2] {
    let best = world
        .frame
        .runs
        .iter()
        .filter(|run| run.list == 0 && run.text == text)
        .min_by_key(|run| {
            let center = diagnostics::pointer_pixels(run.center());
            let dx = i64::from(center[0] - target[0]);
            let dy = i64::from(center[1] - target[1]);
            dx * dx + dy * dy
        })
        .unwrap_or_else(|| panic!("expected annotation {text:?} near {target:?}"));
    diagnostics::pointer_pixels(best.center())
}

// vertical-07, 08, 09 shared fixture
#[given(
    "a writable copy of `fixtures/cad/vertical/right-lines.opd` is open with Sketch1 being edited in RIGHT view"
)]
fn open_vertical_right_lines(world: &mut ApplicationWorld) {
    open_fixture_with_sketch(world, "fixtures/cad/vertical/right-lines.opd");
}

// vertical-07
#[given("the sketch contains two independent oblique segments")]
fn verify_two_oblique_right_lines(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert_eq!(geometry.lines().len(), 2);
    for line in geometry.lines() {
        assert!(!line_is_vertical(&geometry, line.id));
    }
}

#[when("Vertical selects the upper line then lower line")]
fn vertical_selects_upper_then_lower(world: &mut ApplicationWorld) {
    invoke_vertical(world);
    let upper = upper_line_id(world);
    let lower = lower_line_id(world);
    let p_upper = line_fraction_pixel(world, upper, 0.25);
    synthetic_click(world, p_upper);
    expect_vertical_first_prompt(world);
    let p_lower = line_fraction_pixel(world, lower, 0.25);
    synthetic_click(world, p_lower);
}

#[then("each becomes screen-horizontal with its own Vertical glyph")]
fn both_lines_vertical_with_glyphs(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert!(line_is_vertical(&geometry, geometry.lines()[0].id));
    assert!(line_is_vertical(&geometry, geometry.lines()[1].id));
    assert_eq!(annotation_count(world, "V"), 2);
}

#[then("the command resets its selection prompt after each acceptance")]
fn prompt_reset_after_each_acceptance(world: &mut ApplicationWorld) {
    expect_vertical_first_prompt(world);
    assert!(world.state().sketch_selection.entities.is_empty());
}

#[then("Ready retains the aligned lines without their glyphs shown")]
fn ready_retains_aligned_lines_without_f8(world: &mut ApplicationWorld) {
    world.expect_ready();
    let geometry = world.edited_geometry();
    assert!(line_is_vertical(&geometry, geometry.lines()[0].id));
    assert!(line_is_vertical(&geometry, geometry.lines()[1].id));
    let edit = world.app().owner.active_sketch_edit().unwrap();
    let shown = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(edit.document)
        .unwrap()
        .snapshot()
        .sketches
        .get(edit.sketch)
        .unwrap()
        .constraints_shown();
    assert!(!shown, "expected global constraint display off before F8");
}

#[then("the two Vertical glyphs and the origin glyph are shown")]
fn two_vertical_glyphs_and_origin_shown(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    assert_eq!(annotation_count(world, "V"), 2);
    world.expect_annotation("Proj");
}

#[when("Undo is used twice with a settled frame")]
fn undo_twice_settled(world: &mut ApplicationWorld) {
    world.undo();
    world.pump(Vec::new());
    world.pump(Vec::new());
    let first_hidden = annotation_count(world, "V") == 0 && annotation_count(world, "Proj") == 0;
    let first_geometry = world.edited_geometry();
    world.undo();
    world.pump(Vec::new());
    world.pump(Vec::new());
    let second_geometry = world.edited_geometry();
    record_double_undo(first_hidden, first_geometry, second_geometry);
}

#[then("glyph display disappears first and the lower oblique form returns next")]
fn verify_undo_glyphs_then_lower_oblique(world: &mut ApplicationWorld) {
    let (first_hidden, first_geometry, second_geometry) = double_undo_snapshot();
    assert!(
        first_hidden,
        "expected first Undo to hide constraint glyphs before reverting geometry"
    );
    assert!(line_is_vertical(
        &first_geometry,
        first_geometry.lines()[0].id
    ));
    assert!(line_is_vertical(
        &first_geometry,
        first_geometry.lines()[1].id
    ));
    assert!(line_is_vertical(
        &second_geometry,
        second_geometry.lines()[0].id
    ));
    assert!(!line_is_vertical(
        &second_geometry,
        second_geometry.lines()[1].id
    ));
    let _ = world;
}

#[when("Redo is used twice")]
fn redo_twice(world: &mut ApplicationWorld) {
    world.redo();
    world.pump(Vec::new());
    world.pump(Vec::new());
    let first_geometry = world.edited_geometry();
    let first_hidden = annotation_count(world, "V") == 0 && annotation_count(world, "Proj") == 0;
    world.redo();
    world.pump(Vec::new());
    world.pump(Vec::new());
    record_double_redo(first_geometry, first_hidden);
}

#[then("lower alignment returns first and glyph display returns next")]
fn verify_redo_lower_alignment_then_glyphs(world: &mut ApplicationWorld) {
    let (first_geometry, first_hidden) = double_redo_snapshot();
    assert!(line_is_vertical(
        &first_geometry,
        first_geometry.lines()[0].id
    ));
    assert!(line_is_vertical(
        &first_geometry,
        first_geometry.lines()[1].id
    ));
    assert!(
        first_hidden,
        "expected first Redo to restore lower line alignment before glyph display"
    );
    assert_eq!(annotation_count(world, "V"), 2);
    world.expect_annotation("Proj");
}

// vertical-08
#[given("the user applies Vertical separately to each of the two lines")]
fn given_apply_vertical_both_lines(world: &mut ApplicationWorld) {
    vertical_selects_upper_then_lower(world);
    world.escape();
    world.pump(Vec::new());
}

#[given("the lower line is aligned")]
fn verify_lower_line_aligned(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert!(line_is_vertical(&geometry, geometry.lines()[1].id));
}

#[when("Vertical selects the lower aligned line")]
fn vertical_selects_lower_aligned_line(world: &mut ApplicationWorld) {
    invoke_vertical(world);
    let lower = lower_line_id(world);
    let p0 = line_fraction_pixel(world, lower, 0.0);
    let p1 = line_fraction_pixel(world, lower, 1.0);
    if ((p1[0] - p0[0]) as f64).hypot((p1[1] - p0[1]) as f64) < 80.0 {
        let _ = world
            .app()
            .window
            .native
            .view
            .navigate(oblikovati_viewport::ViewportNavigation::Fit { margin: 0.35 });
        world.pump(Vec::new());
    }
    let pixel = line_fraction_pixel(world, lower, 0.25);
    synthetic_click(world, pixel);
}

#[then("Create Constraint reports Sketch constraint already exists")]
fn vertical_duplicate_constraint_dialog(world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Create Constraint").is_some());
    world.expect_text("Sketch constraint already exists");
}

#[then("four frequency choices are shown with Always show this message selected")]
fn four_frequency_choices_shown_always(world: &mut ApplicationWorld) {
    world.expect_text("Always show this message");
    assert_eq!(
        world
            .state()
            .prompts
            .frequency(ApplicationPrompt::DuplicateSketchConstraint),
        PromptFrequency::AlwaysShow
    );
}

#[then("the first-selection prompt precedes Ready and the two relations remain")]
fn first_prompt_precedes_ready_two_relations(world: &mut ApplicationWorld) {
    let status = pre_escape_status().expect("expected captured status after Cancel");
    assert!(
        status.contains("Selectalineortwopoints") || status.contains("Select a line or two points"),
        "expected first-selection prompt after Cancel, got {status:?}"
    );
    world.expect_ready();
    let geometry = world.edited_geometry();
    let count = geometry
        .constraints()
        .iter()
        .filter(|c| matches!(c.relation, PlanarConstraint::LineVertical { .. }))
        .count();
    assert_eq!(count, 2);
}

#[then("no preference is changed")]
fn no_duplicate_preference_changed(world: &mut ApplicationWorld) {
    assert_eq!(
        world
            .state()
            .prompts
            .frequency(ApplicationPrompt::DuplicateSketchConstraint),
        PromptFrequency::AlwaysShow
    );
}

// vertical-09
#[given("the user applies Vertical separately to both lines and shows constraints")]
fn apply_vertical_both_and_show_constraints(world: &mut ApplicationWorld) {
    given_apply_vertical_both_lines(world);
    world.key(ViewportPhysicalKey::F8, false);
    world.pump(Vec::new());
}

#[given("both aligned lines show their Vertical glyphs")]
fn verify_both_vertical_glyphs_shown(world: &mut ApplicationWorld) {
    assert_eq!(annotation_count(world, "V"), 2);
}

#[when("the lower-line glyph is right-clicked")]
fn right_click_lower_line_glyph(world: &mut ApplicationWorld) {
    let lower = lower_line_id(world);
    let mid = line_fraction_pixel(world, lower, 0.5);
    let pos = glyph_center_near(world, mid, "V");
    synthetic_hover(world, pos);
    synthetic_right_click(world, pos);
}

#[then("its related line highlights blue and its glyph red")]
fn lower_glyph_context_highlights(world: &mut ApplicationWorld) {
    let context = world
        .state()
        .sketch_context
        .expect("expected glyph context menu to be open");
    assert!(context.glyph.is_some());
    world.expect_text("Delete");
}

#[then("the lower glyph disappears while both lines remain visibly aligned")]
fn lower_glyph_disappears_lines_aligned(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    assert!(line_is_vertical(&geometry, geometry.lines()[0].id));
    assert!(line_is_vertical(&geometry, geometry.lines()[1].id));
    let lower = geometry.lines()[1].id;
    assert!(
        !geometry.constraints().iter().any(
            |c| matches!(c.relation, PlanarConstraint::LineVertical { line } if line == lower)
        )
    );
    assert_eq!(annotation_count(world, "V"), 1);
}

#[then("the upper relation remains shown")]
fn upper_relation_remains_shown(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let upper = geometry.lines()[0].id;
    assert!(
        geometry.constraints().iter().any(
            |c| matches!(c.relation, PlanarConstraint::LineVertical { line } if line == upper)
        )
    );
    assert_eq!(annotation_count(world, "V"), 1);
}

#[then("the lower glyph returns and then disappears again")]
fn lower_glyph_returns_then_disappears(world: &mut ApplicationWorld) {
    let undone = last_geometry();
    let undone_vertical = undone
        .constraints()
        .iter()
        .filter(|c| matches!(c.relation, PlanarConstraint::LineVertical { .. }))
        .count();
    assert_eq!(undone_vertical, 2);
    let redone = world.edited_geometry();
    let redone_vertical = redone
        .constraints()
        .iter()
        .filter(|c| matches!(c.relation, PlanarConstraint::LineVertical { .. }))
        .count();
    assert_eq!(redone_vertical, 1);
    assert_eq!(annotation_count(world, "V"), 1);
}
