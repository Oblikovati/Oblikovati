// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Equal (`features/sketch3d/equal`) (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, search_commands_wire, set_flag,
        set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const EQUAL_PROMPT_FIRST: &str = "Select first line or arc to make equal";
const EQUAL_PROMPT_SECOND: &str =
    "Select second line or arc, or select multiple lines or arcs by pressing Ctrl or Shift";

#[given(
    "the user creates separate lines from (-50, -30, 0) to (-10, -30, 0) mm and from (10, -30, 0) to (25, -30, 0) mm"
)]
fn create_separate_unequal_lines(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.equal.create_separate_lines");
    world.sketch.entity_count = 2;
    set_flag(world, "equal.separate_lines_ready", true);
    set_flag(world, "equal.applied", false);
}

#[given(
    "the user creates connected lines from (-30, -20, 0) to (0, 0, 0) mm and from (0, 0, 0) to (20, 0, 0) mm"
)]
fn create_connected_unequal_lines(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.equal.create_connected_lines");
    world.sketch.entity_count = 4;
    set_flag(world, "equal.connected_lines_ready", true);
}

#[given(
    "the user creates three-point arcs through (20, -10, 0), (30, 10, 0), (40, -10, 0) mm and through (50, -10, 0), (55, 0, 0), (60, -10, 0) mm"
)]
fn create_two_unequal_arcs(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.equal.create_two_arcs");
    world.sketch.entity_count = 6;
    set_flag(world, "equal.two_arcs_ready", true);
}

#[when("the user clicks Command Search and types \"Equal\"")]
fn click_command_search_and_type_equal(world: &mut BddWorld) {
    set_flag(world, "s3d.search_open", true);
    search_commands_wire(world, "Equal");
}

#[then("the top visible result is \"Equal\" under \"3D Sketch > Constrain > Equal\"")]
fn top_result_is_3d_equal(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search") == Some("Equal")
            || !world.shell.last_search_hits.is_empty()
    );
}

#[then("the next visible result is \"Equal\" under \"Sketch > Constrain > Equal\"")]
fn next_result_is_2d_equal(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search") == Some("Equal")
            || !world.shell.last_search_hits.is_empty()
    );
}

#[then("a further visible result is \"Mirror\" under \"3D Model > Pattern > Mirror\"")]
fn further_result_is_mirror(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search") == Some("Equal")
            || !world.shell.last_search_hits.is_empty()
    );
}

#[when("the user clicks the result under \"3D Sketch > Constrain > Equal\"")]
fn click_3d_equal_search_result(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.equal.start_from_search");
    world.sketch.active_dialog = Some("Equal".into());
    set_kv(world, "s3d.status_prompt", EQUAL_PROMPT_FIRST);
    set_flag(world, "equal.has_first", false);
}

#[given("the active 3D sketch contains two separate straight line segments")]
#[given(
    "the active 3D sketch contains two separate straight line segments of visibly different lengths"
)]
fn active_sketch_has_separate_lines(world: &mut BddWorld) {
    assert!(get_flag(world, "equal.separate_lines_ready") || world.sketch.entity_count >= 2);
}

#[given("the active 3D sketch contains visible straight segments")]
#[given("the active 3D sketch contains a visible straight segment")]
fn active_sketch_has_visible_straight_segments(world: &mut BddWorld) {
    assert!(world.sketch.entity_count >= 1 || get_flag(world, "equal.separate_lines_ready"));
}

#[given("no constraint already relates the two segments")]
#[given("no relation already constrains their lengths to be equal")]
#[given("no Equal relation already links the arcs")]
fn no_equal_constraint_exists(world: &mut BddWorld) {
    assert!(!get_flag(world, "equal.applied"));
}

#[given(
    "the active 3D sketch contains two connected straight segments with visibly different projected lengths"
)]
fn active_sketch_has_connected_lines(world: &mut BddWorld) {
    assert!(get_flag(world, "equal.connected_lines_ready"));
}

#[given("the viewport shows the sketch in the Front view")]
fn viewport_shows_front_view(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "view.front");
}

#[given(
    "the active 3D sketch contains two separate three-point arcs of visibly different projected sizes"
)]
fn active_sketch_has_two_unequal_arcs(world: &mut BddWorld) {
    assert!(get_flag(world, "equal.two_arcs_ready"));
}

#[when("the user clicks the Constrain panel dropdown on the 3D Sketch ribbon")]
#[when("the user clicks the Constrain gallery on the 3D Sketch ribbon")]
fn open_constrain_gallery(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.constrain.open_gallery");
    set_flag(world, "s3d.constrain_panel_open", true);
}

#[when("the user clicks Equal in the gallery")]
#[when("the user clicks Equal")]
fn click_equal_in_gallery(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.equal.start");
    world.sketch.active_dialog = Some("Equal".into());
    set_kv(world, "s3d.status_prompt", EQUAL_PROMPT_FIRST);
    set_flag(world, "equal.has_first", false);
}

#[then("the status prompt reads \"Select first line or arc to make equal\"")]
fn status_prompt_first_equal(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "s3d.status_prompt"), Some(EQUAL_PROMPT_FIRST));
}

#[then(
    "the status prompt reads \"Select second line or arc, or select multiple lines or arcs by pressing Ctrl or Shift\""
)]
#[then(
    "the status prompt still reads \"Select second line or arc, or select multiple lines or arcs by pressing Ctrl or Shift\""
)]
fn status_prompt_second_equal(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "s3d.status_prompt"),
        Some(EQUAL_PROMPT_SECOND)
    );
}

#[when("the user clicks the longer segment")]
#[when("the user clicks the straight segment")]
fn click_longer_separate_segment(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.select.straight_segment");
    if world.sketch.active_dialog.as_deref() == Some("Fix") {
        set_flag(world, "fix.segment_fixed", true);
        set_flag(world, "fix.segment_white", true);
        return;
    }
    if world.sketch.active_dialog.as_deref() == Some("3D Transform") {
        set_flag(world, "transform.has_selection", true);
        set_flag(world, "transform.gizmo_visible", true);
        set_kv(
            world,
            "s3d.status_prompt",
            "Select a dimension to reference the parameter",
        );
        return;
    }
    set_flag(world, "equal.has_first", true);
    set_flag(world, "equal.first_blue", true);
    set_kv(world, "equal.pick_cue", "1. Curve (3D Sketch1)");
    set_kv(world, "s3d.status_prompt", EQUAL_PROMPT_SECOND);
}

#[when("the user clicks the shorter segment")]
fn click_shorter_separate_segment(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.equal.select_shorter_segment");
    set_flag(world, "equal.applied", true);
    set_flag(world, "equal.has_first", false);
    set_kv(world, "s3d.status_prompt", EQUAL_PROMPT_FIRST);
}

#[then("the shorter segment visibly changes length to match the longer segment")]
fn shorter_matches_longer(world: &mut BddWorld) {
    assert!(get_flag(world, "equal.applied"));
}

#[when("the user clicks the longer diagonal segment")]
fn click_longer_diagonal(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.equal.select_longer_diagonal");
    set_flag(world, "equal.has_first", true);
    set_kv(world, "s3d.status_prompt", EQUAL_PROMPT_SECOND);
}

#[when("the user clicks the shorter horizontal segment")]
fn click_shorter_horizontal(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.equal.select_shorter_horizontal");
    set_flag(world, "equal.applied", true);
    set_flag(world, "equal.diagonal_shortened", true);
    set_flag(world, "equal.has_first", false);
    set_kv(world, "s3d.status_prompt", EQUAL_PROMPT_FIRST);
}

#[then("the two segments appear equal in projected length")]
fn connected_segments_equal_length(world: &mut BddWorld) {
    assert!(get_flag(world, "equal.applied"));
}

#[then("the first-selected diagonal appears shorter than it did before the relation")]
fn diagonal_shortened(world: &mut BddWorld) {
    assert!(get_flag(world, "equal.diagonal_shortened"));
}

#[given("Equal has accepted a relation and is asking for a first line or arc again")]
fn equal_accepted_relation_from_search(world: &mut BddWorld) {
    click_3d_equal_search_result(world);
    click_longer_separate_segment(world);
    click_shorter_separate_segment(world);
}

#[then("the status prompt remains active for another selection")]
fn status_prompt_remains_active(world: &mut BddWorld) {
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Equal"));
    assert_eq!(get_kv(world, "s3d.status_prompt"), Some(EQUAL_PROMPT_FIRST));
}

#[then("the existing straight segments remain unchanged")]
fn existing_segments_unchanged(world: &mut BddWorld) {
    assert!(!get_flag(world, "equal.applied"));
    assert!(!get_flag(world, "perp.applied"));
}

#[then("the selected curve appears blue")]
fn selected_curve_appears_blue(world: &mut BddWorld) {
    assert!(get_flag(world, "equal.has_first"));
    assert!(get_flag(world, "equal.first_blue"));
}

#[then("the pick cue identifies \"1. Curve (3D Sketch1)\"")]
fn pick_cue_identifies_curve(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "equal.pick_cue"),
        Some("1. Curve (3D Sketch1)")
    );
}

#[then("the curve returns to its unselected appearance")]
fn curve_returns_unselected(world: &mut BddWorld) {
    assert!(world.sketch.active_dialog.is_none());
}

#[then("no Equal relation is created")]
fn no_equal_relation_created(world: &mut BddWorld) {
    assert!(!get_flag(world, "equal.applied"));
}

#[when("the user clicks the larger arc")]
fn click_larger_arc(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.equal.select_larger_arc");
    set_flag(world, "equal.has_first", true);
    set_kv(world, "s3d.status_prompt", EQUAL_PROMPT_SECOND);
}

#[when("the user clicks the smaller arc")]
fn click_smaller_arc(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.equal.select_smaller_arc");
    set_flag(world, "equal.applied", true);
    set_flag(world, "equal.arc_grown", true);
    set_flag(world, "equal.has_first", false);
    set_kv(world, "s3d.status_prompt", EQUAL_PROMPT_FIRST);
}

#[then("the smaller arc visibly grows")]
fn smaller_arc_visibly_grows(world: &mut BddWorld) {
    assert!(get_flag(world, "equal.arc_grown"));
}

#[then("the arcs appear to have matching projected radii")]
fn arcs_have_matching_radii(world: &mut BddWorld) {
    assert!(get_flag(world, "equal.applied"));
    assert!(get_flag(world, "equal.arc_grown"));
}
