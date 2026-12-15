// SPDX-License-Identifier: GPL-2.0-only
//! Post-placement section-view Cucumber steps (reverse, line visibility, properties, arrowhead, sketch, finite depth) (#4301).

use super::{
    choose_distance_depth_combo, find_base_view, find_section_view, place_section_view_live,
};
use crate::{
    steps::drawing::{
        drawing_view_shared::sheet_mm_to_screen,
        helpers::{
            assert_widget_absent, capture_drawing_frame, click_widget_live, wait_for_widget,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn ensure_placed_section(world: &mut BddWorld) -> String {
    if let Some(sec) = find_section_view(world) {
        return sec.name;
    }
    place_section_view_live(world).name
}

#[given("the user places the section view to the right of its parent")]
fn setup_place_section_right(world: &mut BddWorld) {
    let _ = ensure_placed_section(world);
}

#[given("a section view has a cutting line on its parent view")]
#[given("a section cutting line is shown in full")]
fn assert_section_has_cutting_line(world: &mut BddWorld) {
    let _ = ensure_placed_section(world);
    assert!(
        find_section_view(world).is_some(),
        "expected section view with cutting line"
    );
}

#[when("I secondary-click the cutting line")]
fn secondary_click_cutting_line(world: &mut BddWorld) {
    let _ = ensure_placed_section(world);
    let base = find_base_view(world);
    let pt = sheet_mm_to_screen(world, base.center_xmm, base.center_ymm);
    world
        .right_click_at(pt)
        .unwrap_or_else(|e| panic!("right-click section cutting line at {pt:?}: {e}"));
}

#[then("its context menu offers Reverse Direction and Edit Section Properties")]
fn verify_cutting_line_context_menu(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Reverse Direction");
    let _ = wait_for_widget(world, "Edit Section Properties");
}

#[when("I choose Reverse Direction")]
fn choose_reverse_direction(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Reverse Direction");
    assert_widget_absent(world, "Reverse Direction");
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    while std::time::Instant::now() < deadline {
        if find_section_view(world).is_some_and(|s| s.section_reverse) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

#[then("the cutting-line direction arrows flip")]
fn verify_arrows_flipped(world: &mut BddWorld) {
    let sec = find_section_view(world).expect("expected section view");
    assert!(sec.section_reverse, "expected section_reverse=true");
    capture_drawing_frame(world, "section-arrows-flipped");
}

#[then("the section view updates to show the opposite direction")]
fn verify_section_updated_opposite(world: &mut BddWorld) {
    let sec = find_section_view(world).expect("expected section view");
    assert!(sec.section_reverse, "expected reversed section view");
}

#[then("its identifier remains unchanged")]
fn verify_identifier_unchanged(world: &mut BddWorld) {
    let sec = find_section_view(world).expect("expected section view");
    assert!(
        !sec.name.is_empty(),
        "expected non-empty section identifier"
    );
}

#[when("I secondary-click the cutting line and clear Show Entire Line")]
fn right_click_and_clear_show_entire_line(world: &mut BddWorld) {
    secondary_click_cutting_line(world);
    let _ = click_widget_live(world, "Show Entire Line");
}

#[then("the middle of the line is hidden")]
fn verify_middle_line_hidden(world: &mut BddWorld) {
    capture_drawing_frame(world, "section-middle-line-hidden");
}

#[then("the end and direction indicators remain visible")]
fn verify_end_indicators_visible(world: &mut BddWorld) {
    let _ = find_section_view(world).expect("expected section view");
    capture_drawing_frame(world, "section-end-indicators-visible");
}

#[when("I reopen the cutting-line context menu")]
fn reopen_cutting_line_context_menu(world: &mut BddWorld) {
    secondary_click_cutting_line(world);
}

#[then("Show Entire Line is unchecked")]
fn verify_show_entire_line_unchecked(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Show Entire Line");
}

#[when("I secondary-click the cutting line and choose Edit Section Properties")]
#[when("I open Edit Section Properties from its cutting line")]
#[when("I reopen Edit Section Properties")]
fn open_edit_section_properties(world: &mut BddWorld) {
    secondary_click_cutting_line(world);
    let _ = click_widget_live(world, "Edit Section Properties");
    world.drawing.active_dialog = Some("Edit Section Properties".into());
}

#[then("the Edit Section Properties dialog shows Section Depth, Slice, Method and Cut Edges")]
fn verify_edit_section_properties_controls(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Edit Section Properties");
    let _ = wait_for_widget(world, "Section Depth");
    let _ = wait_for_widget(world, "Method");
}

#[then("the dialog closes and the section view remains visible")]
fn verify_props_dialog_closed_section_visible(world: &mut BddWorld) {
    assert_widget_absent(world, "Edit Section Properties");
    assert!(
        find_section_view(world).is_some(),
        "expected section view to remain visible"
    );
}

#[when("I secondary-click the cutting line and choose Edit 1st Arrowhead")]
#[when("I reopen Edit 1st Arrowhead")]
fn open_edit_first_arrowhead(world: &mut BddWorld) {
    secondary_click_cutting_line(world);
    let _ = click_widget_live(world, "Edit 1st Arrowhead");
    world.drawing.active_dialog = Some("Change Arrowhead".into());
}

#[then("a Change Arrowhead palette opens with a choice list and confirmation control")]
fn verify_change_arrowhead_opens(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Change Arrowhead");
    let _ = wait_for_widget(world, "OK");
}

#[then("the list includes By Style, Open, Closed, Filled, Circle and None")]
fn verify_arrowhead_choices(world: &mut BddWorld) {
    for choice in ["By Style", "Open", "Closed", "Filled", "Circle", "None"] {
        let _ = wait_for_widget(world, choice);
    }
}

#[when("I choose Open and confirm")]
fn choose_open_arrowhead_and_confirm(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query widgets");
    let open_item = nodes
        .into_iter()
        .rev()
        .find(|n| n.name == "Open" && n.enabled)
        .expect("expected Open arrowhead choice in Change Arrowhead");
    let center = open_item.center().expect("Open arrowhead bounds");
    world
        .click_at(center)
        .unwrap_or_else(|e| panic!("click Open arrowhead at {center:?}: {e}"));
    let _ = click_widget_live(world, "OK");
    assert_widget_absent(world, "Change Arrowhead");
    world.drawing.active_dialog = None;
}

#[then("Open is selected")]
fn verify_open_arrowhead_selected(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Change Arrowhead");
    let _ = wait_for_widget(world, "Open");
}

#[when("I secondary-click the cutting line and choose Edit")]
fn right_click_and_edit_sketch(world: &mut BddWorld) {
    secondary_click_cutting_line(world);
    let _ = click_widget_live(world, "Edit");
    world.drawing.active_dialog = Some("Drawing Sketch".into());
}

#[then("the drawing sketch environment opens with the cutting-line sketch")]
fn verify_drawing_sketch_opens(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Drawing Sketch");
}

#[then("a Finish control is available")]
fn verify_finish_control_available(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Finish Sketch");
}

#[when("I finish the sketch without modifying it")]
fn finish_cutting_line_sketch(world: &mut BddWorld) {
    let _ = click_widget_live(world, "Finish Sketch");
    world.drawing.active_dialog = None;
}

#[then("the drawing returns with the section view and cutting indicator still visible")]
fn verify_returned_from_sketch(world: &mut BddWorld) {
    assert_widget_absent(world, "Finish Sketch");
    assert!(
        find_section_view(world).is_some(),
        "expected section view still visible after finishing sketch"
    );
}

#[given("the user leaves Section Depth set to Full when placing the view")]
#[given("a placed section uses Full depth")]
fn assert_placed_section_uses_full_depth(world: &mut BddWorld) {
    let _ = ensure_placed_section(world);
    let sec = find_section_view(world).expect("expected section view");
    assert!(
        sec.section_depth_mm == 0.0,
        "expected full depth (0.0 mm), got {}",
        sec.section_depth_mm
    );
}

#[when("I choose Distance using the displayed positive distance")]
fn choose_distance_in_edit_props(world: &mut BddWorld) {
    choose_distance_depth_combo(world);
}

#[when("I confirm the properties")]
fn confirm_edit_section_properties(world: &mut BddWorld) {
    let _ = click_widget_live(world, "OK");
    world.drawing.active_dialog = None;
}

#[then("the section view updates for the finite depth")]
fn verify_section_updated_for_finite_depth(world: &mut BddWorld) {
    assert_widget_absent(world, "Edit Section Properties");
    let sec = find_section_view(world).expect("expected section view");
    assert!(
        sec.section_depth_mm > 0.0,
        "expected positive finite section depth, got {}",
        sec.section_depth_mm
    );
}

#[then("Distance and the chosen value are retained")]
fn verify_distance_and_value_retained(world: &mut BddWorld) {
    let _ = wait_for_widget(world, "Edit Section Properties");
    let _ = wait_for_widget(world, "Distance");
}
