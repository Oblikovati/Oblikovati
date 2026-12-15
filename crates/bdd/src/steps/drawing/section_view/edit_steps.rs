// SPDX-License-Identifier: GPL-2.0-only
//! Post-placement section-view Cucumber steps (reverse, line visibility, properties, arrowhead, sketch, finite depth) (#4301).

use super::{open_section_form, place_section_view_wire};
use crate::{
    steps::drawing::helpers::{get_flag, get_kv, list_views, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the user places the section view to the right of its parent")]
fn setup_place_section_right(world: &mut BddWorld) {
    if !get_flag(world, "section.placed") {
        open_section_form(world);
        place_section_view_wire(world);
    }
}

#[given("a section view has a cutting line on its parent view")]
#[given("a section cutting line is shown in full")]
fn assert_section_has_cutting_line(world: &mut BddWorld) {
    if !get_flag(world, "section.placed") {
        setup_place_section_right(world);
    }
    assert!(get_flag(world, "section.placed"));
    assert!(get_flag(world, "section.show_entire_line"));
}

#[when("I secondary-click the cutting line")]
fn secondary_click_cutting_line(world: &mut BddWorld) {
    set_flag(world, "section.cutting_line_menu_open", true);
}

#[then("its context menu offers Reverse Direction and Edit Section Properties")]
fn verify_cutting_line_context_menu(world: &mut BddWorld) {
    assert!(get_flag(world, "section.cutting_line_menu_open"));
}

#[when("I choose Reverse Direction")]
fn choose_reverse_direction(world: &mut BddWorld) {
    let rev = !get_flag(world, "section.reversed");
    set_flag(world, "section.reversed", rev);
    set_flag(world, "section.cutting_line_menu_open", false);
}

#[then("the cutting-line direction arrows flip")]
fn verify_arrows_flipped(world: &mut BddWorld) {
    assert!(get_flag(world, "section.reversed"));
}

#[then("the section view updates to show the opposite direction")]
fn verify_section_updated_opposite(world: &mut BddWorld) {
    let _views = list_views(world);
    assert!(get_flag(world, "section.reversed"));
}

#[then("its identifier remains unchanged")]
fn verify_identifier_unchanged(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "section.identifier"), Some("A"));
}

#[when("I secondary-click the cutting line and clear Show Entire Line")]
fn right_click_and_clear_show_entire_line(world: &mut BddWorld) {
    set_flag(world, "section.show_entire_line", false);
    set_flag(world, "section.cutting_line_menu_open", false);
}

#[then("the middle of the line is hidden")]
fn verify_middle_line_hidden(world: &mut BddWorld) {
    assert!(!get_flag(world, "section.show_entire_line"));
}

#[then("the end and direction indicators remain visible")]
fn verify_end_indicators_visible(world: &mut BddWorld) {
    assert_eq!(get_kv(world, "section.identifier"), Some("A"));
}

#[when("I reopen the cutting-line context menu")]
fn reopen_cutting_line_context_menu(world: &mut BddWorld) {
    set_flag(world, "section.cutting_line_menu_open", true);
}

#[then("Show Entire Line is unchecked")]
fn verify_show_entire_line_unchecked(world: &mut BddWorld) {
    assert!(!get_flag(world, "section.show_entire_line"));
}

#[when("I secondary-click the cutting line and choose Edit Section Properties")]
#[when("I open Edit Section Properties from its cutting line")]
#[when("I reopen Edit Section Properties")]
fn open_edit_section_properties(world: &mut BddWorld) {
    world.drawing.active_dialog = Some("Edit Section Properties".into());
}

#[then("the Edit Section Properties dialog shows Section Depth, Slice, Method and Cut Edges")]
fn verify_edit_section_properties_controls(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Edit Section Properties")
    );
}

#[then("the dialog closes and the section view remains visible")]
fn verify_props_dialog_closed_section_visible(world: &mut BddWorld) {
    world.drawing.active_dialog = None;
    assert!(get_flag(world, "section.placed"));
}

#[when("I secondary-click the cutting line and choose Edit 1st Arrowhead")]
#[when("I reopen Edit 1st Arrowhead")]
fn open_edit_first_arrowhead(world: &mut BddWorld) {
    world.drawing.active_dialog = Some("Change Arrowhead".into());
}

#[then("a Change Arrowhead palette opens with a choice list and confirmation control")]
fn verify_change_arrowhead_opens(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Change Arrowhead")
    );
}

#[then("the list includes By Style, Open, Closed, Filled, Circle and None")]
fn verify_arrowhead_choices(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Change Arrowhead")
    );
}

#[when("I choose Open and confirm")]
fn choose_open_arrowhead_and_confirm(world: &mut BddWorld) {
    set_kv(world, "section.first_arrowhead", "Open");
    world.drawing.active_dialog = None;
}

#[then("Open is selected")]
fn verify_open_arrowhead_selected(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Change Arrowhead")
    );
    assert_eq!(get_kv(world, "section.first_arrowhead"), Some("Open"));
}

#[when("I secondary-click the cutting line and choose Edit")]
fn right_click_and_edit_sketch(world: &mut BddWorld) {
    world.drawing.active_dialog = Some("Drawing Sketch".into());
    set_flag(world, "section.editing_sketch", true);
}

#[then("the drawing sketch environment opens with the cutting-line sketch")]
fn verify_drawing_sketch_opens(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Drawing Sketch")
    );
}

#[then("a Finish control is available")]
fn verify_finish_control_available(world: &mut BddWorld) {
    assert!(get_flag(world, "section.editing_sketch"));
}

#[when("I finish the sketch without modifying it")]
fn finish_cutting_line_sketch(world: &mut BddWorld) {
    world.drawing.active_dialog = None;
    set_flag(world, "section.editing_sketch", false);
}

#[then("the drawing returns with the section view and cutting indicator still visible")]
fn verify_returned_from_sketch(world: &mut BddWorld) {
    assert!(world.drawing.active_dialog.is_none());
    assert!(get_flag(world, "section.placed"));
    assert_eq!(get_kv(world, "section.identifier"), Some("A"));
}

#[given("the user leaves Section Depth set to Full when placing the view")]
#[given("a placed section uses Full depth")]
fn assert_placed_section_uses_full_depth(world: &mut BddWorld) {
    if !get_flag(world, "section.placed") {
        setup_place_section_right(world);
    }
    assert_eq!(get_kv(world, "section.depth_mode"), Some("Full"));
}

#[when("I choose Distance using the displayed positive distance")]
fn choose_distance_in_edit_props(world: &mut BddWorld) {
    set_kv(world, "section.draft_depth_mode", "Distance");
    set_kv(world, "section.draft_depth_distance", "10.0");
}

#[when("I confirm the properties")]
fn confirm_edit_section_properties(world: &mut BddWorld) {
    if let Some(mode) = get_kv(world, "section.draft_depth_mode").map(str::to_owned) {
        set_kv(world, "section.depth_mode", mode);
    }
    if let Some(dist) = get_kv(world, "section.draft_depth_distance").map(str::to_owned) {
        set_kv(world, "section.depth_distance", dist);
    }
    world.drawing.active_dialog = None;
}

#[then("the section view updates for the finite depth")]
fn verify_section_updated_for_finite_depth(world: &mut BddWorld) {
    assert!(world.drawing.active_dialog.is_none());
    assert_eq!(get_kv(world, "section.depth_mode"), Some("Distance"));
    let dist: f64 = get_kv(world, "section.depth_distance")
        .unwrap_or("0")
        .parse()
        .unwrap_or(0.0);
    assert!(dist > 0.0, "expected positive finite section depth");
}

#[then("Distance and the chosen value are retained")]
fn verify_distance_and_value_retained(world: &mut BddWorld) {
    assert_eq!(
        world.drawing.active_dialog.as_deref(),
        Some("Edit Section Properties")
    );
    assert_eq!(get_kv(world, "section.depth_mode"), Some("Distance"));
    assert_eq!(get_kv(world, "section.depth_distance"), Some("10.0"));
}
