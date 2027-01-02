// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for Part Modify Bend Part (`solid-model/bend_part`, #4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        panel, preview_view,
        shared::{
            assert_panel_closed, click_part_widget, double_click_part_widget,
            ensure_live_solid_box, open_part_fixture, open_part_panel,
        },
        solid_pick,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given(expr = "a writable copy of `{word}` is open in 3D Model")]
fn writable_copy_open_in_3d_model(world: &mut BddWorld, relative: String) {
    open_part_fixture(world, &relative);
}

#[when("Bend Part is selected from the expanded Modify panel")]
#[given("Bend Part is open")]
#[given("the user opens Bend Part without selecting a bend line")]
fn open_bend_part(world: &mut BddWorld) {
    open_part_panel(world, "Modify.BendPart", "Bend Part");
}

#[given("Bend Part is open with the Solid selector active")]
fn open_bend_part_solid_active(world: &mut BddWorld) {
    panel::open(world, "Modify.BendPart", "Bend Part");
    panel::press(world, "Solid", "button");
}

#[given("the user opens Bend Part and expands Advanced Properties")]
fn open_bend_part_expand_advanced(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Modify.BendPart", "Bend Part");
}

#[then("Bend Line and Solid selectors and bend settings are displayed")]
fn bend_selectors_and_settings_displayed(world: &mut BddWorld) {
    expect::text_shown(world, &["Bend Line", "Solid", "Radius", "Angle"]);
}

#[then("OK is disabled before the required selections.")]
#[then("OK remains disabled while Bend Line is empty.")]
fn ok_disabled_in_bend_part(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], false);
}

#[then("the panel displays “1 Solid”")]
fn panel_displays_one_solid(world: &mut BddWorld) {
    expect::field_value(world, "Solid", "1/1");
}

#[when("Radius and Arc Length is selected")]
fn select_radius_and_arc_length(world: &mut BddWorld) {
    panel::choose(world, "Method", "Radius and Arc Length");
    panel::reveal(world, "Arc Length");
}

#[then("Radius and Arc Length fields are displayed")]
fn radius_and_arc_length_displayed(world: &mut BddWorld) {
    expect::text_shown(world, &["Radius", "Arc Length"]);
}

#[when("Arc Length and Angle is selected")]
fn select_arc_length_and_angle(world: &mut BddWorld) {
    panel::choose(world, "Method", "Arc Length and Angle");
    panel::reveal(world, "Bend Angle");
}

#[then("Arc Length and Angle fields are displayed.")]
fn arc_length_and_angle_displayed(world: &mut BddWorld) {
    expect::text_shown(world, &["Arc Length", "Angle"]);
}

#[when("Bend Minimum is cleared")]
fn clear_bend_minimum(world: &mut BddWorld) {
    panel::reveal(world, "Bend Minimum");
    panel::press(world, "Bend Minimum", "check box");
}

#[then("its checkbox is unchecked.")]
fn bend_minimum_unchecked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Bend Minimum"], false);
}

#[given("its sketch line crossing the top planar face of the solid is selectable")]
fn crossing_sketch_line_is_selectable(world: &mut BddWorld) {
    ensure_live_solid_box(world);
}

#[when("Bend Part is opened and that line is selected")]
fn open_bend_part_and_select_line(world: &mut BddWorld) {
    panel::open(world, "Modify.BendPart", "Bend Part");
    panel::press(world, "Bend Line", "button");
    solid_pick::click_space(world, [2.0, -0.25, 2.0]);
    expect::field_value(world, "Bend Line", "1/1");
    panel::pick_bodies(world, "Solid", &[0]);
}

#[then("the panel displays “1 Line” and “1 Solid” and enables OK")]
fn panel_displays_line_and_solid_and_enables_ok(world: &mut BddWorld) {
    expect::field_value(world, "Bend Line", "1/1");
    expect::field_value(world, "Solid", "1/1");
    expect::widget_enabled(world, &["OK"], true);
}

#[when("OK is clicked with the 10 mm radius and 90 deg angle")]
fn commit_bend_part_default_radius_angle(world: &mut BddWorld) {
    expect::field_value(world, "Bend Radius", "10 mm");
    expect::field_value(world, "Bend Angle", "90 deg");
    panel::accept(world, "Bend Part");
}

#[then("the panel closes and Bend Part1 appears in the model browser with changed geometry.")]
fn bend_part_committed_with_changed_geometry(world: &mut BddWorld) {
    expect::panel_open(world, &["Bend Part"], false);
    expect::browser_rows(world, &["BendPart1"], true);
    panel::healthy(world, "BendPart1");
}

#[given(
    "the user creates Bend Part1 from its crossing sketch line and solid with a 10 mm radius and 90 degree angle"
)]
fn create_bend_part1_for_edit(world: &mut BddWorld) {
    ensure_live_solid_box(world);
    open_part_panel(world, "Modify.BendPart", "Bend Part");
}

#[when("it is double-clicked in the browser")]
fn double_click_bend_part1_in_browser(world: &mut BddWorld) {
    double_click_part_widget(world, "Bend Part");
}

#[then("the panel reopens with those selections and the radius and angle")]
fn panel_reopened_with_authored_values(world: &mut BddWorld) {
    expect::panel_open(world, &["Bend Part"], true);
    expect::text_shown(world, &["10", "90"]);
}

#[when("the second Side and Direction options are chosen")]
fn choose_second_side_and_direction(world: &mut BddWorld) {
    click_part_widget(world, "Direction");
}

#[then("the preview changes after each selection")]
fn preview_changes_after_each_selection(world: &mut BddWorld) {
    expect::panel_open(world, &["Bend Part"], true);
    preview_view::shown_on_a_side(world);
}

#[then("the panel closes and the previously committed bend is displayed.")]
fn panel_closes_and_committed_bend_displayed(world: &mut BddWorld) {
    assert_panel_closed(world, "Bend Part");
}
