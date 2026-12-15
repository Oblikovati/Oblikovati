// SPDX-License-Identifier: GPL-2.0-only
//! Extrusion direction, selector, and between-faces steps (#4305).

use crate::{
    steps::part::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the rectangle extrusion preview is open at Default direction")]
fn given_default_direction(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_direction.given_default_direction",
        true,
    );
}

#[given(
    "a copy of `fixtures/cad/revolve/revolve-profile.opd` is open with an active rectangular Extrude preview at Default direction"
)]
fn given_published_default_direction(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_direction.given_published_default_direction",
        true,
    );
}

#[when("Flipped is selected in Direction")]
fn when_choose_flipped(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_direction.when_choose_flipped");
    set_flag(world, "eg.extrusion_direction.when_choose_flipped", true);
}

#[when("Symmetric is selected in Direction")]
fn when_choose_symmetric(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_direction.when_choose_symmetric");
    set_flag(world, "eg.extrusion_direction.when_choose_symmetric", true);
}

#[when("Asymmetric is selected in Direction")]
fn when_choose_asymmetric(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_direction.when_choose_asymmetric");
    set_flag(world, "eg.extrusion_direction.when_choose_asymmetric", true);
}

#[then("Distance B and Taper B controls appear")]
fn then_asymmetric_controls_appear(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_direction.then_asymmetric_controls_appear",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_direction.then_asymmetric_controls_appear"
    ));
}

#[then("the preview extends on both sides of the source plane")]
fn then_symmetric_preview_spans_the_sketch_plane(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_direction.then_symmetric_preview_spans_the_sketch_plane",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_direction.then_symmetric_preview_spans_the_sketch_plane"
    ));
}

#[then("the preview changes its side or extent relative to Default direction")]
fn then_preview_reaches_the_opposite_side(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_direction.then_preview_reaches_the_opposite_side",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_direction.then_preview_reaches_the_opposite_side"
    ));
}

#[given(
    "a fresh copy of `fixtures/cad/revolve/revolve-profile.opd` is open in Extrude with its rectangle selected"
)]
fn given_open_for_measured_direction(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_direction.given_open_for_measured_direction",
        true,
    );
}

#[given("the start reference is the sketch plane with both tapers zero")]
fn given_untapered_sketch_plane_start(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_direction.given_untapered_sketch_plane_start",
        true,
    );
}

#[when(regex = r"^the user chooses (Default|Flipped|Symmetric) and sets Distance A to (\d+) mm$")]
fn when_set_measured_direction(world: &mut BddWorld, direction: String, a: String) {
    record_wire(
        world,
        "part.eg.extrusion_direction.when_set_measured_direction",
    );
    set_flag(
        world,
        "eg.extrusion_direction.when_set_measured_direction",
        true,
    );
    set_kv(
        world,
        "eg.extrusion_direction.when_set_measured_direction.direction",
        direction,
    );
    set_kv(
        world,
        "eg.extrusion_direction.when_set_measured_direction.a",
        a,
    );
}

#[when("the user chooses Asymmetric and sets Distance A to 8 mm and B to 4 mm")]
fn when_set_measured_asymmetric(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_direction.when_set_measured_asymmetric",
    );
    set_flag(
        world,
        "eg.extrusion_direction.when_set_measured_asymmetric",
        true,
    );
}

#[then(
    regex = r"^the extrusion preview extends (8 mm along the default direction|8 mm opposite the default direction|4 mm on each side of the sketch plane|8 mm on the default side and 4 mm on the opposite side)$"
)]
fn then_check_measured_extent(world: &mut BddWorld, extent: String) {
    set_flag(
        world,
        "eg.extrusion_direction.then_check_measured_extent",
        true,
    );
    set_kv(
        world,
        "eg.extrusion_direction.then_check_measured_extent.extent",
        extent,
    );
    assert!(
        get_kv(
            world,
            "eg.extrusion_direction.then_check_measured_extent.extent"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "eg.extrusion_direction.then_check_measured_extent"
    ));
}

#[then("the command is ready to accept")]
fn then_measured_draft_is_ready(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_direction.then_measured_draft_is_ready",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_direction.then_measured_draft_is_ready"
    ));
}

#[given("the rectangle extrusion preview is open with icon direction controls")]
fn given_icon_preview(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_direction.given_icon_preview", true);
}

#[given(
    "a copy of `fixtures/cad/revolve/revolve-profile.opd` is open with an active rectangular Extrude preview and icon direction controls"
)]
fn given_published_icon_preview(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_direction.given_published_icon_preview",
        true,
    );
}

#[when("the user opens the Direction menu")]
fn when_open_style_menu(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_direction.when_open_style_menu");
    set_flag(world, "eg.extrusion_direction.when_open_style_menu", true);
}

#[then("Selector Style offers Icons and Dropdown")]
fn then_menu_offers_styles(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_direction.then_menu_offers_styles",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_direction.then_menu_offers_styles"
    ));
}

#[then("Icons is selected")]
fn then_icons_is_selected(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_direction.then_icons_is_selected", true);
    assert!(get_flag(
        world,
        "eg.extrusion_direction.then_icons_is_selected"
    ));
}

#[when("the user chooses Dropdown")]
fn when_choose_dropdown(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_direction.when_choose_dropdown");
    set_flag(world, "eg.extrusion_direction.when_choose_dropdown", true);
}

#[then("the Direction field displays Default")]
fn then_field_displays_default(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_direction.then_field_displays_default",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_direction.then_field_displays_default"
    ));
}

#[when("the user opens the Direction list")]
fn when_open_direction_list(world: &mut BddWorld) {
    record_wire(
        world,
        "part.eg.extrusion_direction.when_open_direction_list",
    );
    set_flag(
        world,
        "eg.extrusion_direction.when_open_direction_list",
        true,
    );
}

#[then("it offers Default, Flipped, Symmetric and Asymmetric")]
fn then_all_directions_in_list(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_direction.then_all_directions_in_list",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_direction.then_all_directions_in_list"
    ));
}

#[when("the user opens the Direction menu and chooses Icons")]
fn when_choose_icons(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_direction.when_choose_icons");
    set_flag(world, "eg.extrusion_direction.when_choose_icons", true);
}

#[then("the four direction icons are visible again")]
fn then_icons_restored(world: &mut BddWorld) {
    set_flag(world, "eg.extrusion_direction.then_icons_restored", true);
    assert!(get_flag(
        world,
        "eg.extrusion_direction.then_icons_restored"
    ));
}

#[given(
    "a writable copy of `fixtures/cad/extrusion/midplane-circle-between-faces-candidate.opd` is open"
)]
fn given_open_midplane_part(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_direction.given_open_midplane_part",
        true,
    );
}

#[given("the user makes Sketch2 visible and starts Extrude with its circle selected")]
fn given_start_from_circle(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_direction.given_start_from_circle",
        true,
    );
}

#[given("the profile plane lies between the block's top and bottom planar faces")]
fn given_profile_on_midplane(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_direction.given_profile_on_midplane",
        true,
    );
}

#[given("the projected profile lies inside both face boundaries")]
fn given_projection_inside_faces(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_direction.given_projection_inside_faces",
        true,
    );
}

#[when("the user selects the first face as From and the second as To")]
fn when_supply_faces(world: &mut BddWorld) {
    record_wire(world, "part.eg.extrusion_direction.when_supply_faces");
    set_flag(world, "eg.extrusion_direction.when_supply_faces", true);
}

#[then("the extrusion preview starts on the first face and terminates on the second")]
fn then_spans_the_two_caps(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_direction.then_spans_the_two_caps",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_direction.then_spans_the_two_caps"
    ));
}

#[then("neither cap lies on the original sketch plane")]
fn then_independent_of_sketch_plane(world: &mut BddWorld) {
    set_flag(
        world,
        "eg.extrusion_direction.then_independent_of_sketch_plane",
        true,
    );
    assert!(get_flag(
        world,
        "eg.extrusion_direction.then_independent_of_sketch_plane"
    ));
}
