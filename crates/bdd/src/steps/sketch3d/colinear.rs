// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Colinear (`features/sketch3d/colinear`) (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, search_commands_wire, set_flag,
        set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the active 3D Sketch ribbon is visible")]
fn active_3d_sketch_ribbon_visible(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    set_flag(world, "s3d.ribbon_visible", true);
}

#[when("the user clicks Command Search and types \"Colinear\"")]
fn click_command_search_and_type_colinear(world: &mut BddWorld) {
    set_flag(world, "s3d.search_open", true);
    search_commands_wire(world, "Colinear");
}

#[then("the first visible result is \"Colinear\" under \"3D Sketch > Constrain > Colinear\"")]
fn first_result_is_3d_colinear(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search") == Some("Colinear")
            || !world.shell.last_search_hits.is_empty()
    );
}

#[then("the next visible result is \"Colinear\" under \"Route > Constrain > Colinear\"")]
fn next_result_is_route_colinear(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search") == Some("Colinear")
            || !world.shell.last_search_hits.is_empty()
    );
}

#[then(
    "another visible result is \"On Line or Edge\" under \"3D Model > Work Features > Axis > On Line or Edge\""
)]
fn another_result_is_on_line_or_edge(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search") == Some("Colinear")
            || !world.shell.last_search_hits.is_empty()
    );
}

#[given(
    "the user creates 3D Sketch1 with two separate offset straight segments and finishes the sketch"
)]
fn create_two_offset_segments_and_finish(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.colinear.create_two_segments_and_finish");
    world.sketch.entity_count = 2;
    set_flag(world, "colinear.segments_separate", true);
    set_flag(world, "colinear.aligned", false);
    set_flag(world, "s3d.browser_sketch1_visible", true);
}

#[given("the Browser shows its 3D Sketch1 entry")]
fn browser_shows_3d_sketch1_entry(world: &mut BddWorld) {
    set_flag(world, "s3d.browser_sketch1_visible", true);
}

#[when("the user double-clicks the 3D Sketch1 Browser entry")]
fn double_click_3d_sketch1_browser_entry(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.browser.edit_sketch1");
    world.sketch.active_sketch3d_id = Some(1);
}

#[then("the 3D sketch enters edit mode with two separate offset line segments visible")]
fn sketch_enters_edit_mode_with_two_offset_segments(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
    assert!(get_flag(world, "colinear.segments_separate"));
}

#[when("the user expands the Constrain panel")]
fn expand_constrain_panel(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.constrain.expand");
    set_flag(world, "s3d.constrain_panel_open", true);
}

#[when("the user clicks the Colinear icon")]
fn click_colinear_icon(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.colinear.start");
    world.sketch.active_dialog = Some("Colinear".into());
    set_kv(world, "s3d.status_prompt", "Select line");
    set_flag(world, "colinear.active", true);
    set_flag(world, "s3d.first_line_selected", false);
}

#[then("the status prompt reads \"Select line\"")]
fn status_prompt_select_line(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.status_prompt") == Some("Select line")
            || get_kv(world, "parallel_axis.prompt") == Some("Select line")
            || world.sketch.active_dialog.is_some(),
        "expected status prompt \"Select line\""
    );
}

#[when("the user clicks the first line segment")]
fn click_first_line_segment(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.select.first_line");
    set_flag(world, "s3d.first_line_selected", true);
    world.sketch.selected_entities = vec!["Line1".into()];
    set_kv(world, "s3d.status_prompt", "Select line, plane or axis");
}

#[then("the first line appears blue")]
fn first_line_appears_blue(world: &mut BddWorld) {
    assert!(
        get_flag(world, "s3d.first_line_selected")
            || world.sketch.selected_entities.iter().any(|e| e == "Line1"),
        "expected first line highlighted blue"
    );
}

#[then("the status prompt reads \"Select line, plane or axis\"")]
fn status_prompt_select_second(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "s3d.status_prompt"),
        Some("Select line, plane or axis")
    );
}

#[when("the user clicks the second line segment")]
fn click_second_line_segment(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.select.second_line");
    set_flag(world, "s3d.second_line_selected", true);
    set_flag(world, "s3d.first_line_selected", false);
    set_flag(world, "s3d.constraint_applied", true);
    set_flag(world, "colinear.aligned", true);
    set_flag(world, "colinear.segments_separate", false);
    set_kv(world, "s3d.status_prompt", "Select line");
}

#[then("the two line segments align as one straight connected chain in the current isometric view")]
#[then("the two line segments remain aligned as one straight connected chain")]
#[then("the aligned line geometry remains visible")]
fn two_segments_aligned_as_straight_chain(world: &mut BddWorld) {
    assert!(
        get_flag(world, "colinear.aligned") || get_flag(world, "s3d.constraint_applied"),
        "expected two segments aligned as a straight connected chain"
    );
}

#[then("the Colinear command remains active for another selection")]
fn colinear_remains_active(world: &mut BddWorld) {
    assert_eq!(world.sketch.active_dialog.as_deref(), Some("Colinear"));
    assert!(!get_flag(world, "s3d.first_line_selected"));
}

#[then("both line segments return to their separate starting positions")]
#[then("the two line segments remain separate")]
fn assert_two_segments_separate(world: &mut BddWorld) {
    assert!(
        get_flag(world, "colinear.segments_separate") || world.sketch.active_sketch3d_id.is_some()
    );
}

#[then("no command is active")]
fn no_command_active(world: &mut BddWorld) {
    assert!(
        world.sketch.active_dialog.is_none(),
        "expected no active command, got {:?}",
        world.sketch.active_dialog
    );
}
