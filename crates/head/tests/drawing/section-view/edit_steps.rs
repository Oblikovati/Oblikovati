// SPDX-License-Identifier: GPL-2.0-only
//! Post-placement section-view BDD step definitions (reverse, line visibility, properties, arrowhead, sketch, finite depth).
use super::super::*;
use super::helpers::*;
use cucumber::{given, then, when};
use oblikovati_model::drawing::{SectionArrowheadStyle, SectionDepthMode};

#[given("the user places the section view to the right of its parent")]
fn setup_place_section_right(world: &mut ApplicationWorld) {
    place_section_right_of_parent(world);
}

#[given("a section view has a cutting line on its parent view")]
#[given("a section cutting line is shown in full")]
fn assert_section_has_cutting_line(world: &mut ApplicationWorld) {
    let sections = section_views(world);
    assert_eq!(sections.len(), 1);
    assert!(sections[0].section.as_ref().expect("spec").show_entire_line);
}

#[when("I secondary-click the cutting line")]
fn secondary_click_cutting_line(world: &mut ApplicationWorld) {
    right_click_first_cutting_line(world);
}

#[then("its context menu offers Reverse Direction and Edit Section Properties")]
fn verify_cutting_line_context_menu(world: &mut ApplicationWorld) {
    world.expect_text("Reverse Direction");
    world.expect_text("Edit Section Properties");
}

#[when("I choose Reverse Direction")]
fn choose_reverse_direction(world: &mut ApplicationWorld) {
    click_text_wayland(world, "Reverse Direction");
    world.pump(Vec::new());
}

#[then("the cutting-line direction arrows flip")]
fn verify_arrows_flipped(world: &mut ApplicationWorld) {
    let spec = section_views(world)[0].section.clone().expect("spec");
    assert!(spec.reversed, "expected cutting-line direction reversed");
}

#[then("the section view updates to show the opposite direction")]
fn verify_section_updated_opposite(world: &mut ApplicationWorld) {
    let sec = &section_views(world)[0];
    let frame = sec.auxiliary_frame.expect("section projection frame");
    assert!(
        frame.normal[0] < 0.0 || frame.normal[1] != 0.0 || frame.normal[2] != 0.0,
        "expected updated section viewing frame"
    );
    let proj = active_projection(world);
    assert!(
        proj.lines
            .iter()
            .any(|l| l.view_name.as_deref() == Some(sec.name.as_str())),
        "expected section view lines rendered after reversal"
    );
}

#[then("its identifier remains unchanged")]
fn verify_identifier_unchanged(world: &mut ApplicationWorld) {
    let spec = section_views(world)[0].section.clone().expect("spec");
    assert_eq!(spec.identifier, "A");
}

#[when("I secondary-click the cutting line and clear Show Entire Line")]
fn right_click_and_clear_show_entire_line(world: &mut ApplicationWorld) {
    right_click_first_cutting_line(world);
    click_text_wayland(world, "Show Entire Line");
    world.pump(Vec::new());
}

#[then("the middle of the line is hidden")]
fn verify_middle_line_hidden(world: &mut ApplicationWorld) {
    let spec = section_views(world)[0].section.clone().expect("spec");
    assert!(
        !spec.show_entire_line,
        "expected Show Entire Line to be cleared"
    );
}

#[then("the end and direction indicators remain visible")]
fn verify_end_indicators_visible(world: &mut ApplicationWorld) {
    let spec = section_views(world)[0].section.clone().expect("spec");
    world.expect_text(&spec.identifier);
}

#[when("I reopen the cutting-line context menu")]
fn reopen_cutting_line_context_menu(world: &mut ApplicationWorld) {
    right_click_first_cutting_line(world);
}

#[then("Show Entire Line is unchecked")]
fn verify_show_entire_line_unchecked(world: &mut ApplicationWorld) {
    world.expect_text("Show Entire Line");
    let spec = section_views(world)[0].section.clone().expect("spec");
    assert!(!spec.show_entire_line);
}

#[when("I secondary-click the cutting line and choose Edit Section Properties")]
#[when("I open Edit Section Properties from its cutting line")]
#[when("I reopen Edit Section Properties")]
fn open_edit_section_properties(world: &mut ApplicationWorld) {
    right_click_first_cutting_line(world);
    click_text_wayland(world, "Edit Section Properties");
    world.pump(Vec::new());
}

#[then("the Edit Section Properties dialog shows Section Depth, Slice, Method and Cut Edges")]
fn verify_edit_section_properties_controls(world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Edit Section Properties").is_some(),
        "expected Edit Section Properties dialog open"
    );
    world.expect_text("Section Depth");
    world.expect_text("Include Slice");
    world.expect_text("Method");
    world.expect_text("Cut Edges");
}

#[then("the dialog closes and the section view remains visible")]
fn verify_props_dialog_closed_section_visible(world: &mut ApplicationWorld) {
    assert!(window_geometry("Edit Section Properties").is_none());
    assert_eq!(section_views(world).len(), 1);
}

#[when("I secondary-click the cutting line and choose Edit 1st Arrowhead")]
#[when("I reopen Edit 1st Arrowhead")]
fn open_edit_first_arrowhead(world: &mut ApplicationWorld) {
    right_click_first_cutting_line(world);
    click_text_wayland(world, "Edit 1st Arrowhead");
    world.pump(Vec::new());
}

#[then("a Change Arrowhead palette opens with a choice list and confirmation control")]
fn verify_change_arrowhead_opens(world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Change Arrowhead").is_some(),
        "expected Change Arrowhead palette open"
    );
    world.expect_text("OK");
}

#[then("the list includes By Style, Open, Closed, Filled, Circle and None")]
fn verify_arrowhead_choices(world: &mut ApplicationWorld) {
    for label in ["By Style", "Open", "Closed", "Filled", "Circle", "None"] {
        world.expect_text(label);
    }
}

#[when("I choose Open and confirm")]
fn choose_open_arrowhead_and_confirm(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Change Arrowhead", "Open");
    world.pump(Vec::new());
    click_label_in_window(world, "Change Arrowhead", "OK");
    world.pump(Vec::new());
}

#[then("Open is selected")]
fn verify_open_arrowhead_selected(world: &mut ApplicationWorld) {
    assert!(window_geometry("Change Arrowhead").is_some());
    let spec = section_views(world)[0].section.clone().expect("spec");
    assert_eq!(spec.first_arrowhead, SectionArrowheadStyle::Open);
    world.expect_text("Open");
}

#[when("I secondary-click the cutting line and choose Edit")]
fn right_click_and_edit_sketch(world: &mut ApplicationWorld) {
    right_click_first_cutting_line(world);
    click_text_wayland(world, "Edit");
    world.pump(Vec::new());
}

#[then("the drawing sketch environment opens with the cutting-line sketch")]
fn verify_drawing_sketch_opens(world: &mut ApplicationWorld) {
    assert!(
        window_geometry("Drawing Sketch").is_some(),
        "expected Drawing Sketch window open"
    );
    world.expect_text("Cutting Line Sketch");
}

#[then("a Finish control is available")]
fn verify_finish_control_available(world: &mut ApplicationWorld) {
    world.expect_text("Finish Sketch");
}

#[when("I finish the sketch without modifying it")]
fn finish_cutting_line_sketch(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Drawing Sketch", "Finish Sketch");
    world.pump(Vec::new());
}

#[then("the drawing returns with the section view and cutting indicator still visible")]
fn verify_returned_from_sketch(world: &mut ApplicationWorld) {
    assert!(window_geometry("Drawing Sketch").is_none());
    let sections = section_views(world);
    assert_eq!(sections.len(), 1);
    world.expect_text(&sections[0].section.as_ref().expect("spec").identifier);
}

#[given("the user leaves Section Depth set to Full when placing the view")]
#[given("a placed section uses Full depth")]
fn assert_placed_section_uses_full_depth(world: &mut ApplicationWorld) {
    let spec = section_views(world)[0].section.clone().expect("spec");
    assert_eq!(spec.depth_mode, SectionDepthMode::Full);
}

#[when("I choose Distance using the displayed positive distance")]
fn choose_distance_in_edit_props(world: &mut ApplicationWorld) {
    open_combo_in_window(world, "Edit Section Properties", "Section Depth");
    click_text_wayland(world, "Distance");
    world.pump(Vec::new());
}

#[when("I confirm the properties")]
fn confirm_edit_section_properties(world: &mut ApplicationWorld) {
    click_label_in_window(world, "Edit Section Properties", "OK");
    world.pump(Vec::new());
}

#[then("the section view updates for the finite depth")]
fn verify_section_updated_for_finite_depth(world: &mut ApplicationWorld) {
    assert!(window_geometry("Edit Section Properties").is_none());
    let sec = &section_views(world)[0];
    let spec = sec.section.as_ref().expect("spec");
    assert_eq!(spec.depth_mode, SectionDepthMode::Distance);
    assert!(spec.depth_distance_mm > 0.0);
    let proj = active_projection(world);
    assert!(
        proj.lines
            .iter()
            .any(|l| l.view_name.as_deref() == Some(sec.name.as_str())),
        "expected finite-depth section lines rendered"
    );
}

#[then("Distance and the chosen value are retained")]
fn verify_distance_and_value_retained(world: &mut ApplicationWorld) {
    assert!(window_geometry("Edit Section Properties").is_some());
    let spec = section_views(world)[0].section.clone().expect("spec");
    assert_eq!(spec.depth_mode, SectionDepthMode::Distance);
    assert!(spec.depth_distance_mm > 0.0);
    world.expect_text("Distance");
    world.expect_text(&format!("{:.1}", spec.depth_distance_mm));
}
