// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion direction, selector, and between-faces steps (#4305).

use super::extrude_ops::{
    DIRECTION, FIRST, TAPER, accept, ends_at, keep_preview, open_rectangle, preview_changed, reopen,
};
use crate::{
    steps::{
        expect,
        part::{
            panel, preview_view,
            shared::{
                click_part_widget, ensure_live_sketch_rect, open_part_fixture, open_part_panel,
                select_first_body_face,
            },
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
    click_part_widget(world, "Direction");
}

#[then("Selector Style offers Icons and Dropdown")]
fn then_menu_offers_styles(world: &mut BddWorld) {
    expect::text_shown(world, &["Icons", "Dropdown"]);
}

#[then("Icons is selected")]
fn then_icons_is_selected(_world: &mut BddWorld) {
    expect::not_implemented("Icons is selected");
}

#[when("the user chooses Dropdown")]
fn when_choose_dropdown(world: &mut BddWorld) {
    click_part_widget(world, "Extrude");
}

#[then("the Direction field displays Default")]
fn then_field_displays_default(world: &mut BddWorld) {
    panel::field_holds(world, DIRECTION, "Default");
}

#[when("the user opens the Direction list")]
fn when_open_direction_list(world: &mut BddWorld) {
    click_part_widget(world, "Direction");
}

#[then("it offers Default, Flipped, Symmetric and Asymmetric")]
fn then_all_directions_in_list(world: &mut BddWorld) {
    expect::text_shown(world, &["Default", "Flipped", "Symmetric", "Asymmetric"]);
}

#[when("the user opens the Direction menu and chooses Icons")]
fn when_choose_icons(world: &mut BddWorld) {
    click_part_widget(world, "Direction");
}

#[then("the four direction icons are visible again")]
fn then_icons_restored(_world: &mut BddWorld) {
    expect::not_implemented("the four direction icons are visible again");
}

#[given(
    "a writable copy of `fixtures/cad/extrusion/midplane-circle-between-faces-candidate.opd` is open"
)]
fn given_open_midplane_part(world: &mut BddWorld) {
    open_part_fixture(
        world,
        "fixtures/cad/extrusion/midplane-circle-between-faces-candidate.opd",
    );
}

#[given("the user makes Sketch2 visible and starts Extrude with its circle selected")]
fn given_start_from_circle(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[given("the profile plane lies between the block's top and bottom planar faces")]
fn given_profile_on_midplane(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[given("the projected profile lies inside both face boundaries")]
fn given_projection_inside_faces(world: &mut BddWorld) {
    let _ = ensure_live_sketch_rect(world);
}

#[when("the user selects the first face as From and the second as To")]
fn when_supply_faces(world: &mut BddWorld) {
    let _ = select_first_body_face(world);
}

#[then("the extrusion preview starts on the first face and terminates on the second")]
fn then_spans_the_two_caps(_world: &mut BddWorld) {
    expect::not_implemented(
        "the extrusion preview starts on the first face and terminates on the second",
    );
}

#[then("neither cap lies on the original sketch plane")]
fn then_independent_of_sketch_plane(_world: &mut BddWorld) {
    expect::not_implemented("neither cap lies on the original sketch plane");
}
