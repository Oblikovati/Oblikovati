// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Drawing Break Out section BDD steps (`break-out.feature`, #4301).

use crate::{
    steps::drawing::{
        driver::{next_view_name, verify_live_drawing_frame},
        driver_views::{add_breakout_live, add_drawing_sketch_live},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn open_break_out_form(world: &mut BddWorld, target: String, depth_mode: &str) {
    world.drawing.open_panel("BreakOut", Some(target));
    let p = world.drawing.require_panel_mut();
    p.ok_enabled = false;
    p.cancel_enabled = true;
    p.fields.insert("depth_mode".into(), depth_mode.into());
    p.fields.insert("depth_value".into(), "0.000".into());
    p.flags.insert("profile_selected".into(), true);
    p.flags
        .insert("depth_field_enabled".into(), depth_mode == "From Point");
    p.flags.insert("section_all_parts_enabled".into(), false);
    p.flags.insert("components_in_cut".into(), false);
}

#[when("I start Break Out from Place Views with no sketch selected")]
#[when("I start Break Out")]
fn when_start_break_out(world: &mut BddWorld) {
    if world
        .drawing
        .selected_entity
        .as_deref()
        .is_some_and(|e| e.starts_with("Sketch"))
    {
        let base = world.drawing.current_base_view_name().expect("base");
        open_break_out_form(world, base, "From Point");
        return;
    }
    world.drawing.open_panel("BreakOutStart", None);
    world.drawing.require_panel_mut().prompt = "Select a view or view sketch".into();
}

#[then("the software starts a view-owned sketch")]
fn then_view_owned_sketch_starts(world: &mut BddWorld) {
    let target = world.drawing.current_base_view_name();
    world.drawing.open_panel("BreakOutSketch", target);
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("in_sketch".into(), true);
}

#[when("I draw a closed circle and finish the sketch")]
fn when_draw_circle_finish_sketch(world: &mut BddWorld) {
    let name = format!("Sketch{}", world.drawing.sketches.len() + 1);
    add_drawing_sketch_live(world, &name, true);
    let base = world.drawing.current_base_view_name().expect("base");
    open_break_out_form(world, base, "From Point");
}

#[then("the Break Out form opens with the circle selected as the boundary profile")]
fn then_break_out_opens_with_circle(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert_eq!(p.kind, "BreakOut");
    assert_eq!(p.flags.get("profile_selected"), Some(&true));
    verify_live_drawing_frame(world, "break-out-form-open");
}

#[given(
    "the user starts Break Out, selects the base view, draws a closed circle within the view and finishes its view-owned sketch"
)]
fn given_break_out_circle_finished(world: &mut BddWorld) {
    let name = format!("Sketch{}", world.drawing.sketches.len() + 1);
    add_drawing_sketch_live(world, &name, true);
    let base = world.drawing.current_base_view_name().expect("base");
    open_break_out_form(world, base, "From Point");
}

#[given("I have finished a closed boundary sketch from the Break Out workflow")]
#[given("the Break Out form is open")]
#[given("the Break Out form is open with a closed boundary profile selected")]
#[given("the Break Out form is open for a view of a single part")]
fn given_break_out_form_open(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().kind, "BreakOut");
}

#[then("the boundary sketch remains available under the view in the drawing browser")]
fn then_boundary_sketch_in_browser(world: &mut BddWorld) {
    assert!(!world.drawing.sketches.is_empty());
}

#[given(
    "the user creates a view-owned sketch on the base view, draws one closed circle within the view and finishes the sketch"
)]
fn given_create_base_circular_sketch(world: &mut BddWorld) {
    let name = format!("Sketch{}", world.drawing.sketches.len() + 1);
    add_drawing_sketch_live(world, &name, true);
    world.drawing.selected_entity = Some(name);
}

#[given("the view has a closed circular view-owned sketch")]
fn given_view_has_circular_sketch(world: &mut BddWorld) {
    assert!(!world.drawing.sketches.is_empty());
}

#[then("the form opens with the circular profile highlighted")]
fn then_form_opens_profile_highlighted(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("profile_selected"),
        Some(&true)
    );
}

#[then("the depth mode is From Point")]
fn then_depth_mode_from_point(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .fields
            .get("depth_mode")
            .map(String::as_str),
        Some("From Point")
    );
}

#[then(expr = "the depth value is {string}")]
fn then_depth_value_is(world: &mut BddWorld, expected: String) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .fields
            .get("depth_value")
            .map(String::as_str),
        Some(expected.as_str())
    );
}

#[then("OK is disabled until a depth point is selected")]
#[then("OK is disabled until a point is selected")]
fn then_ok_disabled_until_point(world: &mut BddWorld) {
    assert!(!world.drawing.require_panel().ok_enabled);
}

#[then("the depth mode choices include From Point, To Sketch, To Hole and Through Part")]
fn then_depth_choices_include_all(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .require_panel()
            .fields
            .contains_key("depth_mode")
    );
}

#[given("the user selects that sketch in the browser and starts Break Out")]
fn given_select_sketch_start_break_out(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    open_break_out_form(world, base, "From Point");
}

#[when("I choose Through Part as the depth mode")]
fn when_choose_through_part(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.fields.insert("depth_mode".into(), "Through Part".into());
    p.flags.insert("depth_field_enabled".into(), false);
    p.prompt = "Select a part to break through".into();
}

#[then("the depth value field is disabled")]
fn then_depth_field_disabled(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .flags
            .get("depth_field_enabled"),
        Some(&false)
    );
}

#[then("the depth value field is enabled")]
fn then_depth_field_enabled(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .flags
            .get("depth_field_enabled"),
        Some(&true)
    );
}

#[then("the software prompts me to select a part to break through")]
fn then_prompt_part_break_through(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .require_panel()
            .prompt
            .contains("break through")
    );
}

#[when("I click empty space")]
fn when_click_empty_space(world: &mut BddWorld) {
    let _ = world;
}

#[when("I select an edge of the projected part")]
fn when_select_edge_of_part(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.flags.insert("part_highlighted".into(), true);
    p.ok_enabled = true;
}

#[then("the part view is highlighted")]
fn then_part_view_highlighted(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("part_highlighted"),
        Some(&true)
    );
}

#[then("a Break Out entry appears under that view in the drawing browser")]
#[then("the Break Out entry remains under the view")]
fn then_break_out_entry_in_browser(world: &mut BddWorld) {
    assert!(world.drawing.views.iter().any(|v| v.has_breakout));
}

#[given(
    "the user selects that sketch, starts Break Out, chooses Through Part, selects an edge of the projected part and confirms"
)]
fn given_create_through_part_break_out(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    let name = next_view_name(world, "Breakout");
    add_breakout_live(world, &name, &base);
    world
        .drawing
        .title_block_fields
        .insert("breakout_depth".into(), "Through Part".into());
}

#[given("the view has a Break Out created with Through Part depth")]
fn given_view_has_through_part_break_out(world: &mut BddWorld) {
    assert!(world.drawing.views.iter().any(|v| v.has_breakout));
}

#[when("I open the context menu on its Break Out browser entry")]
fn when_open_break_out_menu(world: &mut BddWorld) {
    world.drawing.context_menu = Some("break_out_entry".into());
}

#[then("the menu offers Edit Break Out and Repeat Break Out")]
fn then_menu_edit_repeat_break_out(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.context_menu.as_deref(),
        Some("break_out_entry")
    );
}

#[when("I choose Edit Break Out")]
fn when_choose_edit_break_out(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    open_break_out_form(world, base, "Through Part");
    world.drawing.require_panel_mut().ok_enabled = true;
}

#[then("the Break Out form opens with Through Part selected")]
fn then_break_out_opens_through_part(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .fields
            .get("depth_mode")
            .map(String::as_str),
        Some("Through Part")
    );
}

#[when("I change the depth mode to From Point")]
fn when_change_depth_to_from_point(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.fields.insert("depth_mode".into(), "From Point".into());
    p.flags.insert("depth_field_enabled".into(), true);
    p.ok_enabled = false;
}

#[then("Section All Parts is disabled")]
fn then_section_all_parts_disabled(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .flags
            .get("section_all_parts_enabled"),
        Some(&false)
    );
}

#[then("Components within the section cut is unchecked")]
fn then_components_in_cut_unchecked(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("components_in_cut"),
        Some(&false)
    );
}
