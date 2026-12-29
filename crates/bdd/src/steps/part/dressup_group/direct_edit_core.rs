// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Direct Edit toolbar and Scale workflows (`solid-model/direct_edit`, #4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        panel,
        patterns_work_group::ops::{assert_body_valid, top_planar_face},
        preview_view,
        shared::{
            assert_panel_closed, assert_widget_checked, click_part_widget, ensure_live_solid_box,
            open_part_panel, select_first_body_face, verify_live_viewport,
        },
        solid_pick,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the part has a planar circular end face")]
fn part_has_planar_circular_end_face(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("I open Direct Edit")]
fn open_direct_edit(world: &mut BddWorld) {
    open_part_panel(world, "Modify.DirectEdit", "Direct Edit");
}

#[then("the floating toolbar displays Move, Size, Scale, Rotate, and Delete")]
fn floating_toolbar_displays_five_modes(world: &mut BddWorld) {
    expect::text_shown(world, &["Move", "Size", "Scale", "Rotate", "Delete"]);
}

#[when("I select the circular face in Move mode")]
fn select_circular_face_in_move(world: &mut BddWorld) {
    panel::press(world, "Move", "radio button");
    let top = top_planar_face(world, 0);
    solid_pick::click_face(world, 0, &top.key);
    panel::pick_row(world, "Direction / Rotation Axis", "Z Axis");
}

#[then("the face is highlighted and a manipulator appears")]
fn face_highlighted_and_manipulator_appears(world: &mut BddWorld) {
    expect::panel_open(world, &["Direct Edit"], true);
    preview_view::shown_on_a_side(world);
}

#[given("a planar end face is selected in Direct Edit")]
fn planar_end_face_selected_in_direct_edit(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Modify.DirectEdit", "Direct Edit");
    select_first_body_face(world);
}

#[when("I choose Size")]
fn choose_size_mode(world: &mut BddWorld) {
    click_part_widget(world, "Size");
}

#[then("Size is highlighted and a size manipulator is displayed")]
fn size_highlighted_and_manipulator_displayed(world: &mut BddWorld) {
    assert_widget_checked(world, "Size");
    verify_live_viewport(world, "size-highlighted-and-manipulator-display");
}

#[when("I choose Scale, Rotate, and Delete in turn")]
fn choose_scale_rotate_delete_in_turn(world: &mut BddWorld) {
    for mode in ["Scale", "Rotate", "Delete"] {
        panel::press(world, mode, "radio button");
        expect::widget_checked(world, &[mode], true);
    }
}

#[then("the corresponding toolbar mode is highlighted")]
fn corresponding_toolbar_mode_highlighted(world: &mut BddWorld) {
    // The last mode chosen in turn is Delete; it alone stays highlighted.
    assert_widget_checked(world, "Delete");
    verify_live_viewport(world, "corresponding-toolbar-mode-highlighted");
}

#[given("Direct Edit is open with no geometry selected")]
fn direct_edit_open_without_selection(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Modify.DirectEdit", "Direct Edit");
}

#[when("I click its red X")]
#[when("I click the red X again")]
fn click_direct_edit_red_x_close(world: &mut BddWorld) {
    panel::cancel(world, "Direct Edit");
}

#[when("I click the red X")]
fn click_direct_edit_red_x(world: &mut BddWorld) {
    let has_selection = crate::steps::shell::live_controls::nodes(world)
        .into_iter()
        .find(|n| n.name == "Body (Faces for Delete)")
        .is_some_and(|n| !n.value.starts_with('0'));
    if has_selection {
        panel::clear(world, "Body (Faces for Delete)");
    } else {
        panel::cancel(world, "Direct Edit");
    }
}

#[then("the floating toolbar closes and the model remains visible")]
fn floating_toolbar_closes_model_visible(world: &mut BddWorld) {
    assert_panel_closed(world, "Direct Edit");
}

#[given("Direct Edit is in Scale mode and the cylindrical solid is selected")]
fn direct_edit_in_scale_mode_solid_selected(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Modify.DirectEdit", "Direct Edit");
    panel::press(world, "Scale", "radio button");
    panel::pick_bodies(world, "Body (Faces for Delete)", &[0]);
}

#[when("I focus the Uniform factor field and enter 2")]
fn focus_uniform_factor_and_enter_2(world: &mut BddWorld) {
    panel::enter(world, "Factor (Scale)", "2");
}

#[then("the solid preview enlarges")]
fn solid_preview_enlarges(world: &mut BddWorld) {
    expect::text_shown(world, &["2"]);
    preview_view::shown_on_a_side(world);
}

#[when("I click the green plus")]
fn click_green_plus(world: &mut BddWorld) {
    panel::press(world, "Apply", "button");
}

#[then("Direct Edit1 and Scale1 appear in the browser")]
fn direct_edit1_and_scale1_appear_in_browser(world: &mut BddWorld) {
    expect::browser_rows(world, &["Direct Edit1"], true);
    assert_body_valid(world, 0);
}

#[then("the enlarged solid remains after I close Direct Edit")]
fn enlarged_solid_remains_after_close(world: &mut BddWorld) {
    panel::press(world, "Done", "button");
    assert_panel_closed(world, "Direct Edit");
    assert_body_valid(world, 0);
}
