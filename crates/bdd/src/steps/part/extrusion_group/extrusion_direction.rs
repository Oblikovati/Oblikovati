// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion direction and selector steps (#4305).

use super::extrude_ops::{
    DIRECTION, FIRST, TAPER, accept, ends_at, keep_preview, open_rectangle, preview_changed, reopen,
};
use crate::{
    steps::{
        expect,
        part::{
            panel, preview_view,
            shared::{ensure_live_sketch_rect, open_part_panel},
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the rectangle extrusion preview is open at Default direction")]
fn given_default_direction(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
    open_part_panel(world, "Part.Extrude", "Extrude");
}

#[given(
    "a copy of `fixtures/cad/revolve/revolve-profile.opd` is open with an active rectangular Extrude preview at Default direction"
)]
fn given_published_default_direction(world: &mut BddWorld) {
    open_rectangle(world);
    panel::field_holds(world, DIRECTION, "Default");
    keep_preview(world);
}

#[when("Flipped is selected in Direction")]
fn when_choose_flipped(world: &mut BddWorld) {
    panel::choose(world, DIRECTION, "Flipped");
}

#[when("Symmetric is selected in Direction")]
fn when_choose_symmetric(world: &mut BddWorld) {
    panel::choose(world, DIRECTION, "Symmetric");
}

#[when("Asymmetric is selected in Direction")]
fn when_choose_asymmetric(world: &mut BddWorld) {
    panel::choose(world, DIRECTION, "Asymmetric");
}

#[then("Distance B and Taper B controls appear")]
fn then_asymmetric_controls_appear(world: &mut BddWorld) {
    expect::text_shown(world, &["Distance B", "Taper B"]);
}

#[then("the preview extends on both sides of the source plane")]
fn then_symmetric_preview_spans_the_sketch_plane(world: &mut BddWorld) {
    preview_changed(world);
    accept(world, FIRST);
    ends_at(world, -0.5, 0.5);
}

#[then("the preview changes its side or extent relative to Default direction")]
fn then_preview_reaches_the_opposite_side(world: &mut BddWorld) {
    preview_changed(world);
}

#[given(
    "a fresh copy of `fixtures/cad/revolve/revolve-profile.opd` is open in Extrude with its rectangle selected"
)]
fn given_open_for_measured_direction(world: &mut BddWorld) {
    open_rectangle(world);
}

#[given("the start reference is the sketch plane with both tapers zero")]
fn given_untapered_sketch_plane_start(world: &mut BddWorld) {
    panel::field_holds(world, "Extent", "Distance");
    panel::field_holds(world, TAPER, "0 deg");
}

#[when(regex = r"^the user chooses (Default|Flipped|Symmetric) and sets Distance A to (\d+) mm$")]
fn when_set_measured_direction(world: &mut BddWorld, direction: String, a: String) {
    panel::choose(world, DIRECTION, &direction);
    panel::enter(world, "Distance", &format!("{a} mm"));
}

#[when("the user chooses Asymmetric and sets Distance A to 8 mm and B to 4 mm")]
fn when_set_measured_asymmetric(world: &mut BddWorld) {
    panel::choose(world, DIRECTION, "Asymmetric");
    panel::enter(world, "Distance", "8 mm");
    panel::enter(world, "Distance B", "4 mm");
}

#[then(
    regex = r"^the extrusion preview extends (8 mm along the default direction|8 mm opposite the default direction|4 mm on each side of the sketch plane|8 mm on the default side and 4 mm on the opposite side)$"
)]
fn then_check_measured_extent(world: &mut BddWorld, extent: String) {
    let [low, high] = match extent.as_str() {
        "8 mm along the default direction" => [0.0, 0.8],
        "8 mm opposite the default direction" => [-0.8, 0.0],
        "4 mm on each side of the sketch plane" => [-0.4, 0.4],
        _ => [-0.4, 0.8],
    };
    preview_view::shown(world);
    // Only a body has exact heights: accept the preview, and open the same definition again.
    accept(world, FIRST);
    ends_at(world, low, high);
    reopen(world, FIRST);
}

#[then("the command is ready to accept")]
fn then_measured_draft_is_ready(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
}

#[given("the rectangle extrusion preview is open with icon direction controls")]
fn given_icon_preview(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
    open_part_panel(world, "Part.Extrude", "Extrude");
}

#[given(
    "a copy of `fixtures/cad/revolve/revolve-profile.opd` is open with an active rectangular Extrude preview and icon direction controls"
)]
fn given_published_icon_preview(world: &mut BddWorld) {
    open_rectangle(world);
}

#[when("the user opens the Direction menu")]
fn when_open_style_menu(world: &mut BddWorld) {
    panel::press(world, "Direction menu", "button");
}

#[then("Selector Style offers Icons and Dropdown")]
fn then_menu_offers_styles(world: &mut BddWorld) {
    expect::text_shown(world, &["Icons", "Dropdown"]);
}

#[then("Icons is selected")]
fn then_icons_is_selected(world: &mut BddWorld) {
    expect::widget_checked(world, &["Icons"], true);
    expect::widget_checked(world, &["Dropdown"], false);
}

#[when("the user chooses Dropdown")]
fn when_choose_dropdown(world: &mut BddWorld) {
    panel::press(world, "Dropdown", "list item");
}

#[then("the Direction field displays Default")]
fn then_field_displays_default(world: &mut BddWorld) {
    assert!(
        panel::is_list(world, DIRECTION),
        "Direction: expected a list"
    );
    panel::field_holds(world, DIRECTION, "Default");
}

#[when("the user opens the Direction list")]
fn when_open_direction_list(world: &mut BddWorld) {
    panel::press(world, DIRECTION, "list item");
}

#[then("it offers Default, Flipped, Symmetric and Asymmetric")]
fn then_all_directions_in_list(world: &mut BddWorld) {
    expect::text_shown(world, &["Default", "Flipped", "Symmetric", "Asymmetric"]);
}

#[when("the user opens the Direction menu and chooses Icons")]
fn when_choose_icons(world: &mut BddWorld) {
    // A click on the selected row closes the open list and changes nothing.
    panel::press(world, "Default", "list item");
    panel::press(world, "Direction menu", "button");
    panel::press(world, "Icons", "list item");
}

#[then("the four direction icons are visible again")]
fn then_icons_restored(world: &mut BddWorld) {
    expect::radio_chosen(world, "Default");
    assert!(
        !panel::is_list(world, DIRECTION),
        "Direction: expected icons"
    );
    expect::text_shown(world, &["Flipped", "Symmetric", "Asymmetric"]);
}
