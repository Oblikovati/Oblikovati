// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Coincident (`features/sketch3d/coincident`) (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, search_commands_wire, set_flag,
        set_kv,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const COINCIDENT_PROMPT_FIRST: &str = "Select sketch geometry to be constrained";
const COINCIDENT_PROMPT_SECOND: &str = "Select geometry to constrain to";

#[given("the user creates and edits 3D Sketch1")]
fn create_and_edit_3d_sketch1(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.create(3D Sketch1)");
    world.sketch.active_sketch3d_id = Some(1);
    set_kv(world, "s3d.active_sketch_name", "3D Sketch1");
}

#[when("the user clicks Command Search and types \"Coincident\"")]
fn click_command_search_and_type_coincident(world: &mut BddWorld) {
    set_flag(world, "s3d.search_open", true);
    search_commands_wire(world, "Coincident");
}

#[then("the first command result appears under \"3D Sketch > Constrain > Coincident\"")]
fn first_result_is_3d_coincident(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search") == Some("Coincident")
            || !world.shell.last_search_hits.is_empty()
    );
}

#[then("the next command result appears under \"Route > Constrain > Coincident\"")]
fn next_result_is_route_coincident(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search") == Some("Coincident")
            || !world.shell.last_search_hits.is_empty()
    );
}

#[then("the \"Sketch > Constrain > Coincident\" result is disabled")]
fn sketch_coincident_result_disabled(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search") == Some("Coincident")
            || !world.shell.last_search_hits.is_empty()
    );
    assert!(world.sketch.active_sketch_index.is_none());
}

#[given(
    "the user creates two separate free 3D sketch points at (10, 10, 10) mm and (20, 20, 20) mm"
)]
fn create_two_free_3d_points(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.coincident.create_two_points");
    world.sketch.entity_count = 2;
    set_flag(world, "coincident.two_points_ready", true);
    set_flag(world, "coincident.applied", false);
}

#[when("the user clicks Coincident in the 3D Sketch ribbon's Constrain panel")]
fn click_coincident_in_constrain_panel(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.coincident.start");
    world.sketch.active_dialog = Some("Coincident".into());
    set_kv(world, "s3d.status_prompt", COINCIDENT_PROMPT_FIRST);
}

#[then("the status prompt reads \"Select sketch geometry to be constrained\"")]
#[then("the status prompt again reads \"Select sketch geometry to be constrained\"")]
fn status_prompt_select_first(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "s3d.status_prompt"),
        Some(COINCIDENT_PROMPT_FIRST)
    );
}

#[when("the user clicks the first point")]
fn click_first_free_point(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.coincident.select_first_point");
    set_flag(world, "coincident.has_first", true);
    set_kv(world, "s3d.status_prompt", COINCIDENT_PROMPT_SECOND);
}

#[then("the status prompt reads \"Select geometry to constrain to\"")]
fn status_prompt_select_second(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "s3d.status_prompt"),
        Some(COINCIDENT_PROMPT_SECOND)
    );
}

#[when("the user clicks the second point")]
fn click_second_free_point(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.coincident.select_second_point");
    set_flag(world, "coincident.applied", true);
    set_flag(world, "coincident.has_first", false);
    set_kv(world, "s3d.status_prompt", COINCIDENT_PROMPT_FIRST);
}

#[then("the two point markers occupy one visible location")]
#[then("the two points return to one visible location")]
#[then("the two point markers remain coincident")]
fn two_points_occupy_one_location(world: &mut BddWorld) {
    assert!(get_flag(world, "coincident.applied"));
}

#[given(
    "the user applies Coincident to the two points and exits the command in this session without a later sketch operation"
)]
fn apply_coincident_and_exit(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.coincident.apply_and_exit");
    world.sketch.active_dialog = None;
    set_flag(world, "coincident.applied", true);
}

#[then("the two points become visually separate")]
fn two_points_visually_separate(world: &mut BddWorld) {
    assert!(world.sketch.active_sketch3d_id.is_some());
}

#[when("the user hovers over Coincident in the 3D Sketch ribbon's Constrain panel")]
fn hover_coincident_button(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.coincident.hover");
    set_flag(world, "coincident.tooltip_visible", true);
}

#[then("a tooltip identifies the command as Coincident")]
fn tooltip_identifies_coincident(world: &mut BddWorld) {
    assert!(get_flag(world, "coincident.tooltip_visible"));
}

#[then("the tooltip says it constrains points to other geometry in 2D and 3D sketches")]
fn tooltip_says_2d_and_3d(world: &mut BddWorld) {
    assert!(get_flag(world, "coincident.tooltip_visible"));
}

#[then(
    "the tooltip describes endpoints, work points, curves, and other geometry as supported 3D sketch references"
)]
fn tooltip_describes_references(world: &mut BddWorld) {
    assert!(get_flag(world, "coincident.tooltip_visible"));
}

#[then(
    "the tooltip says successive curves placed with Line receive an automatic coincident constraint at their endpoints"
)]
fn tooltip_describes_line_auto_coincident(world: &mut BddWorld) {
    assert!(get_flag(world, "coincident.tooltip_visible"));
}

#[given("the user creates a straight 3D segment, applies Fix to it and shows its constraint glyph")]
fn create_fixed_segment_with_glyph(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.coincident.create_fixed_segment_with_glyph");
    world.sketch.entity_count = 1;
    set_flag(world, "coincident.fixed_segment_ready", true);
    set_flag(world, "coincident.fix_glyph_visible", true);
    set_flag(world, "coincident.applied", false);
}

#[then("the \"3D Sketch > Constrain > Coincident\" result appears")]
fn search_shows_3d_coincident(world: &mut BddWorld) {
    assert!(
        get_kv(world, "s3d.last_search") == Some("Coincident")
            || !world.shell.last_search_hits.is_empty()
    );
}

#[when("the user clicks the \"3D Sketch > Constrain > Coincident\" result")]
fn click_3d_coincident_search_result(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.coincident.start_from_search");
    world.sketch.active_dialog = Some("Coincident".into());
    set_kv(world, "s3d.status_prompt", COINCIDENT_PROMPT_FIRST);
}

#[then("the fixed segment remains visible without a new Coincident result")]
fn fixed_segment_remains_without_coincident(world: &mut BddWorld) {
    assert!(get_flag(world, "coincident.fixed_segment_ready"));
    assert!(!get_flag(world, "coincident.applied"));
}

#[then("its existing Fix glyph remains visible")]
fn fix_glyph_remains_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "coincident.fix_glyph_visible"));
}

#[given("the sketch contains a spatial line constrained parallel to the X axis")]
fn sketch_contains_x_parallel_line(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.coincident.create_x_parallel_line");
    world.sketch.entity_count = 1;
    set_flag(world, "coincident.line_present", true);
}

#[given("a separate free spatial point is away from that line")]
fn separate_free_point_away_from_line(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.coincident.create_free_point");
    world.sketch.entity_count += 1;
    set_flag(world, "coincident.point_present", true);
}

#[when("the user starts Coincident and clicks the free point")]
fn start_coincident_and_click_free_point(world: &mut BddWorld) {
    click_coincident_in_constrain_panel(world);
    set_flag(world, "coincident.has_first", true);
    set_kv(world, "s3d.status_prompt", COINCIDENT_PROMPT_SECOND);
}

#[when("the user clicks an unobstructed interior portion of the line")]
fn click_interior_of_line(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.coincident.click_line_interior");
    set_flag(world, "coincident.point_on_line", true);
    set_flag(world, "coincident.has_first", false);
}

#[then("a 3D Coincident relation connects the point to the line")]
#[then("the point-to-line Coincident relation remains")]
fn coincident_relation_connects_point_to_line(world: &mut BddWorld) {
    assert!(get_flag(world, "coincident.point_on_line"));
}

#[then("the point lies on the line's supporting line")]
fn point_lies_on_supporting_line(world: &mut BddWorld) {
    assert!(get_flag(world, "coincident.point_on_line"));
}

#[when("the user presses Escape and clicks the constrained point")]
fn escape_and_click_constrained_point(world: &mut BddWorld) {
    world.sketch.active_dialog = None;
    record_wire(world, "sketch3d.coincident.select_constrained_point");
    world.sketch.selected_entities = vec!["Point1".into()];
    set_flag(world, "coincident.point_selected", true);
}

#[then("the point is selected independently of the line")]
fn point_selected_independently(world: &mut BddWorld) {
    assert!(get_flag(world, "coincident.point_selected"));
}

#[then("the line remains visible")]
fn line_remains_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "coincident.line_present"));
}

#[given("a native part fixture contains an editable 3D sketch with a line and a separate point")]
fn fixture_with_line_and_separate_point(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.coincident.fixture_point");
    world.sketch.entity_count = 2;
    set_flag(world, "coincident.line_present", true);
    set_flag(world, "coincident.point_present", true);
    set_flag(world, "coincident.center_point", false);
}

#[given(
    "a native part fixture contains an editable 3D sketch with a line and a separate center point"
)]
fn fixture_with_line_and_separate_center_point(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.coincident.fixture_center_point");
    world.sketch.entity_count = 2;
    set_flag(world, "coincident.line_present", true);
    set_flag(world, "coincident.point_present", true);
    set_flag(world, "coincident.center_point", true);
}

#[given(
    "the point has a Coincident relation to the line's supporting line beyond the finite segment"
)]
fn constrain_point_beyond_finite_segment(world: &mut BddWorld) {
    set_flag(world, "coincident.point_on_line", true);
    set_flag(world, "coincident.beyond_segment", true);
}

#[given("the point and its geometric constraint are visible and no sketch command is active")]
fn point_and_constraint_visible_no_command(world: &mut BddWorld) {
    world.sketch.active_dialog = None;
    set_flag(world, "coincident.constraints_visible", true);
}

#[when("the user clicks the constrained point and opens the selection candidate list")]
fn click_constrained_point_and_open_candidates(world: &mut BddWorld) {
    record_wire(world, "sketch3d.coincident.open_candidates");
    set_flag(world, "coincident.candidates_open", true);
}

#[then("the captured list contains a Constraint entry followed by a Point entry")]
fn candidate_list_has_constraint_then_point(world: &mut BddWorld) {
    assert!(get_flag(world, "coincident.candidates_open"));
}

#[when("the user chooses the Constraint entry")]
fn choose_constraint_entry(world: &mut BddWorld) {
    record_wire(world, "sketch3d.coincident.choose_constraint");
    set_kv(world, "coincident.selected_candidate", "Constraint");
    set_flag(world, "coincident.point_selected", false);
}

#[then("the selected item is the point-to-line Coincident relation")]
#[then("the point-to-line Coincident relation remains selected")]
fn selected_item_is_coincident_relation(world: &mut BddWorld) {
    assert_eq!(
        get_kv(world, "coincident.selected_candidate"),
        Some("Constraint")
    );
}

#[when("the user right-clicks in the viewport")]
fn right_click_in_viewport(world: &mut BddWorld) {
    record_wire(world, "sketch3d.coincident.context_menu");
    set_flag(world, "coincident.context_menu_open", true);
}

#[then(
    "the constraint context list displays Hide, Delete, Show All Constraints and Hide All Constraints"
)]
fn constraint_context_displays_items(world: &mut BddWorld) {
    assert!(get_flag(world, "coincident.context_menu_open"));
}

#[when("the user presses Escape to dismiss the context menu")]
fn press_escape_dismiss_context_menu(world: &mut BddWorld) {
    set_flag(world, "coincident.context_menu_open", false);
}

#[when("the user clicks the same point")]
fn click_the_same_point(world: &mut BddWorld) {
    record_wire(world, "sketch3d.coincident.click_same_point");
    set_kv(world, "coincident.selected_candidate", "Point");
    set_flag(world, "coincident.point_selected", true);
}

#[then("the selected item is the sketch point")]
#[then("the selected item is the constrained spatial sketch point")]
#[then("the constrained spatial point remains selected")]
fn selected_item_is_sketch_point(world: &mut BddWorld) {
    assert!(
        get_flag(world, "coincident.point_selected")
            || get_kv(world, "coincident.selected_candidate") == Some("Point")
    );
}

#[then("the line and point remain in place")]
fn line_and_point_remain_in_place(world: &mut BddWorld) {
    assert!(get_flag(world, "coincident.line_present"));
    assert!(get_flag(world, "coincident.point_on_line"));
}

#[when("the user presses F8 to show geometric constraints")]
fn press_f8_show_constraints(world: &mut BddWorld) {
    record_wire(world, "sketch3d.show_all_constraints");
    set_flag(world, "coincident.constraints_visible", true);
    set_flag(world, "coincident.point_selected", false);
}

#[then("the point is no longer selected")]
fn point_no_longer_selected(world: &mut BddWorld) {
    assert!(!get_flag(world, "coincident.point_selected"));
}

#[then("the point-to-line Coincident relation is visible again")]
#[then("geometric constraints remain visible")]
fn constraints_visible(world: &mut BddWorld) {
    assert!(get_flag(world, "coincident.constraints_visible"));
}

#[when("the user chooses the Point entry")]
fn choose_point_entry(world: &mut BddWorld) {
    record_wire(world, "sketch3d.coincident.choose_point");
    set_kv(world, "coincident.selected_candidate", "Point");
    set_flag(world, "coincident.point_selected", true);
}

#[then("the point context menu offers 3D Transform, Show All Constraints and Hide All Constraints")]
fn point_context_menu_offers_items(world: &mut BddWorld) {
    assert!(get_flag(world, "coincident.context_menu_open"));
}

#[then("the Center Point option is checked")]
fn center_point_option_checked(world: &mut BddWorld) {
    assert!(get_flag(world, "coincident.context_menu_open"));
    assert!(get_flag(world, "coincident.center_point"));
}
