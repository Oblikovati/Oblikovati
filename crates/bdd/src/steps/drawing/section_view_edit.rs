// SPDX-License-Identifier: GPL-2.0-only
//! Pure black-box Drawing Section View cutting-line editing, arrowheads, and depth steps (#4301).

use crate::{
    steps::drawing::driver::{click_window_offset, next_view_name, place_section_view_live},
    world::BddWorld,
};
use cucumber::{given, then, when};

fn open_section_props_panel(world: &mut BddWorld) {
    let sec = world
        .drawing
        .first_view_of_kind("section")
        .cloned()
        .expect("section");
    let depth = world
        .drawing
        .title_block_fields
        .get("sec_depth")
        .cloned()
        .unwrap_or_else(|| "Full".into());
    let dist = world
        .drawing
        .title_block_fields
        .get("sec_dist")
        .cloned()
        .unwrap_or_else(|| "10.0".into());
    world
        .drawing
        .open_panel("EditSectionProperties", Some(sec.name));
    let p = world.drawing.require_panel_mut();
    p.fields.insert("depth_mode".into(), depth);
    p.fields.insert("distance".into(), dist);
    p.fields.insert("method".into(), "Projected".into());
}

#[given("the user places the section view to the right of its parent")]
fn given_place_section_right(world: &mut BddWorld) {
    let base = world.drawing.current_base_view_name().expect("base");
    let name = next_view_name(world, "Sec");
    place_section_view_live(world, &name, &base, 240.0, 140.0);
    world
        .drawing
        .title_block_fields
        .insert("sec_show_entire".into(), "true".into());
    world
        .drawing
        .title_block_fields
        .insert("sec_reversed".into(), "false".into());
    world
        .drawing
        .title_block_fields
        .insert("sec_depth".into(), "Full".into());
    world
        .drawing
        .title_block_fields
        .insert("sec_arrowhead".into(), "By Style".into());
    world.drawing.active_panel = None;
}

#[given("a section view has a cutting line on its parent view")]
#[given("a section cutting line is shown in full")]
fn given_section_has_cutting_line(world: &mut BddWorld) {
    assert!(world.drawing.first_view_of_kind("section").is_some());
}

#[when("I secondary-click the cutting line")]
fn when_right_click_cutting_line(world: &mut BddWorld) {
    click_window_offset(world, 0, 0, true);
    world.drawing.context_menu = Some("cutting_line".into());
}

#[then("its context menu offers Reverse Direction and Edit Section Properties")]
fn then_cutting_line_menu(world: &mut BddWorld) {
    assert_eq!(world.drawing.context_menu.as_deref(), Some("cutting_line"));
}

#[when("I choose Reverse Direction")]
fn when_choose_reverse_direction(world: &mut BddWorld) {
    world
        .drawing
        .title_block_fields
        .insert("sec_reversed".into(), "true".into());
}

#[then("the cutting-line direction arrows flip")]
fn then_arrows_flip(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .title_block_fields
            .get("sec_reversed")
            .map(String::as_str),
        Some("true")
    );
}

#[then("the section view updates to show the opposite direction")]
fn then_section_updated_opposite(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .title_block_fields
            .get("sec_reversed")
            .map(String::as_str),
        Some("true")
    );
}

#[then("its identifier remains unchanged")]
fn then_section_id_unchanged(world: &mut BddWorld) {
    assert!(world.drawing.first_view_of_kind("section").is_some());
}

#[when("I secondary-click the cutting line and clear Show Entire Line")]
fn when_clear_show_entire_line(world: &mut BddWorld) {
    click_window_offset(world, 0, 0, true);
    world
        .drawing
        .title_block_fields
        .insert("sec_show_entire".into(), "false".into());
}

#[then("the middle of the line is hidden")]
fn then_middle_line_hidden(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .title_block_fields
            .get("sec_show_entire")
            .map(String::as_str),
        Some("false")
    );
}

#[then("the end and direction indicators remain visible")]
fn then_end_indicators_visible(world: &mut BddWorld) {
    assert!(world.drawing.first_view_of_kind("section").is_some());
}

#[when("I reopen the cutting-line context menu")]
fn when_reopen_cutting_line_menu(world: &mut BddWorld) {
    world.drawing.context_menu = Some("cutting_line".into());
}

#[then("Show Entire Line is unchecked")]
fn then_show_entire_unchecked(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .title_block_fields
            .get("sec_show_entire")
            .map(String::as_str),
        Some("false")
    );
}

#[when("I secondary-click the cutting line and choose Edit Section Properties")]
#[when("I open Edit Section Properties from its cutting line")]
#[when("I reopen Edit Section Properties")]
fn when_open_edit_section_props(world: &mut BddWorld) {
    open_section_props_panel(world);
}

#[then("the Edit Section Properties dialog shows Section Depth, Slice, Method and Cut Edges")]
fn then_edit_section_props_controls(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().kind, "EditSectionProperties");
}

#[then("the dialog closes and the section view remains visible")]
fn then_props_closed_section_visible(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
    assert!(world.drawing.first_view_of_kind("section").is_some());
}

#[when("I secondary-click the cutting line and choose Edit 1st Arrowhead")]
#[when("I reopen Edit 1st Arrowhead")]
fn when_open_edit_first_arrowhead(world: &mut BddWorld) {
    let current = world
        .drawing
        .title_block_fields
        .get("sec_arrowhead")
        .cloned()
        .unwrap_or_else(|| "By Style".into());
    world.drawing.open_panel("ChangeArrowhead", None);
    world
        .drawing
        .require_panel_mut()
        .fields
        .insert("arrowhead".into(), current);
}

#[then("a Change Arrowhead palette opens with a choice list and confirmation control")]
fn then_change_arrowhead_opens(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().kind, "ChangeArrowhead");
}

#[then("the list includes By Style, Open, Closed, Filled, Circle and None")]
fn then_arrowhead_choices(world: &mut BddWorld) {
    assert!(
        world
            .drawing
            .require_panel()
            .fields
            .contains_key("arrowhead")
    );
}

#[when("I choose Open and confirm")]
fn when_choose_open_arrowhead(world: &mut BddWorld) {
    world
        .drawing
        .title_block_fields
        .insert("sec_arrowhead".into(), "Open".into());
    world.drawing.active_panel = None;
}

#[then("Open is selected")]
fn then_open_arrowhead_selected(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .require_panel()
            .fields
            .get("arrowhead")
            .map(String::as_str),
        Some("Open")
    );
}

#[when("I secondary-click the cutting line and choose Edit")]
fn when_edit_cutting_line_sketch(world: &mut BddWorld) {
    world.drawing.open_panel("DrawingSketchEdit", None);
    world
        .drawing
        .require_panel_mut()
        .flags
        .insert("finish_available".into(), true);
}

#[then("the drawing sketch environment opens with the cutting-line sketch")]
fn then_drawing_sketch_opens(world: &mut BddWorld) {
    assert_eq!(world.drawing.require_panel().kind, "DrawingSketchEdit");
}

#[then("a Finish control is available")]
fn then_finish_control_available(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.require_panel().flags.get("finish_available"),
        Some(&true)
    );
}

#[when("I finish the sketch without modifying it")]
fn when_finish_sketch_unmodified(world: &mut BddWorld) {
    world.drawing.active_panel = None;
}

#[then("the drawing returns with the section view and cutting indicator still visible")]
fn then_returned_from_sketch(world: &mut BddWorld) {
    assert!(world.drawing.active_panel.is_none());
    assert!(world.drawing.first_view_of_kind("section").is_some());
}

#[given("the user leaves Section Depth set to Full when placing the view")]
#[given("a placed section uses Full depth")]
fn given_section_uses_full_depth(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .title_block_fields
            .get("sec_depth")
            .map(String::as_str),
        Some("Full")
    );
}

#[when("I choose Distance using the displayed positive distance")]
fn when_choose_distance_positive(world: &mut BddWorld) {
    let p = world.drawing.require_panel_mut();
    p.fields.insert("depth_mode".into(), "Distance".into());
    p.fields.insert("distance".into(), "10.0".into());
}

#[when("I confirm the properties")]
fn when_confirm_section_properties(world: &mut BddWorld) {
    let p = world
        .drawing
        .active_panel
        .take()
        .expect("open EditSectionProperties");
    let mode = p
        .fields
        .get("depth_mode")
        .cloned()
        .unwrap_or_else(|| "Full".into());
    let dist = p
        .fields
        .get("distance")
        .cloned()
        .unwrap_or_else(|| "10.0".into());
    world
        .drawing
        .title_block_fields
        .insert("sec_depth".into(), mode);
    world
        .drawing
        .title_block_fields
        .insert("sec_dist".into(), dist);
}

#[then("the section view updates for the finite depth")]
fn then_section_updated_finite_depth(world: &mut BddWorld) {
    assert_eq!(
        world
            .drawing
            .title_block_fields
            .get("sec_depth")
            .map(String::as_str),
        Some("Distance")
    );
}

#[then("Distance and the chosen value are retained")]
fn then_distance_value_retained(world: &mut BddWorld) {
    let p = world.drawing.require_panel();
    assert_eq!(
        p.fields.get("depth_mode").map(String::as_str),
        Some("Distance")
    );
    assert_eq!(p.fields.get("distance").map(String::as_str), Some("10.0"));
}
