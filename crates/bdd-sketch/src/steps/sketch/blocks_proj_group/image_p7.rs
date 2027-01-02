// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch Cucumber steps for `image` (#4306).

use super::image_frame;
use super::image_tool::{self, LOWER_RIGHT};
use super::ops;
use crate::steps::expect;
use crate::steps::shell::browser_tree::tree;
use crate::steps::shell::live_controls::click;
use crate::steps::sketch::image_view;
use crate::steps::sketch::view_colors::{self, Color};
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// The name of the button of the basic red in the window Color.
const BASIC_RED: &str = "basic color 9 (255, 0, 0)";

#[given(
    "the user inserts a writable copy of i.bmp, opens Image Properties and selects the reflected orientation with Not transparent"
)]
fn insert_writable_i_bmp_reflected(world: &mut BddWorld) {
    image_tool::insert(world, ("i.bmp", false), LOWER_RIGHT, "Image1");
    image_tool::open_properties(world, "Image1");
    click(world, "button", "Flip Horizontal");
}

#[given("the reflected asymmetric image has Not transparent selected")]
fn reflected_asymmetric_not_transparent(world: &mut BddWorld) {
    expect::radio_chosen(world, "Not transparent");
    let area = image_tool::area_at(world, LOWER_RIGHT);
    let reflected = [
        image_view::GREEN,
        image_view::RED,
        image_view::WHITE,
        image_view::BLUE,
    ];
    image_view::corners_are(world, area, reflected);
}

fn color_is_shown(world: &mut BddWorld, color: Color, shown: bool) {
    let area = image_tool::area_at(world, LOWER_RIGHT);
    view_colors::area_shows(world, area, color, shown);
}

#[then("its white corner becomes background-colored")]
fn white_corner_masked(world: &mut BddWorld) {
    color_is_shown(world, image_view::WHITE, false);
}

#[when("the user open Set Chroma Key and select basic red and accept Color")]
fn open_chroma_select_basic_red_accept(world: &mut BddWorld) {
    click(world, "button", "Set Chroma Key");
    click(world, "button", BASIC_RED);
    click(world, "button", "OK");
    expect::panel_open(world, &["Color"], false);
}

#[then("the white corner returns and the fixture red remains visible")]
fn white_returns_fixture_red_visible(world: &mut BddWorld) {
    color_is_shown(world, image_view::WHITE, true);
    color_is_shown(world, image_view::RED, true);
}

#[when("the user inspect Properties and Set Chroma Key")]
fn inspect_properties_and_chroma_key(world: &mut BddWorld) {
    image_tool::open_properties(world, "Image1");
    expect::radio_chosen(world, "Use Mask");
    click(world, "button", "Set Chroma Key");
    click(world, "button", "Define Custom Colors");
}

#[then("Use Mask and the red selection are retained")]
fn use_mask_and_red_retained(world: &mut BddWorld) {
    expect::radio_chosen(world, "Use Mask");
    for (field, value) in [("Red", "255"), ("Green", "0"), ("Blue", "0")] {
        expect::field_value(world, field, value);
    }
}

#[given("the restored linked Image2 at its original bounds and count 263")]
fn restored_linked_image2_263(world: &mut BddWorld) {
    image_tool::is_linked(world, "Image2");
    expect::dimensions_needed(world, 263);
    image_frame::note(world);
}

#[when("the user perform interior and corner drags separately")]
fn interior_and_corner_drags(world: &mut BddWorld) {
    image_frame::drag_interior_and_corner(world);
}

#[then("its visible bounds remain unchanged in those trials")]
fn visible_bounds_unchanged(world: &mut BddWorld) {
    image_frame::is_original(world);
    expect::dimensions_needed(world, 263);
}

#[when("the user select Image2 in the browser and invoke Move")]
fn select_image2_invoke_move(world: &mut BddWorld) {
    tree::choose(world, "Image2");
    image_frame::open_tool(world, "Move");
}

#[when("select its right boundary and activate Base Point")]
fn move_select_right_boundary_and_base_point(world: &mut BddWorld) {
    image_frame::take_more_than_one(world);
    image_frame::click_right_side(world);
    image_frame::request_base(world);
}

#[then("Select base point appears")]
fn select_base_point_appears(world: &mut BddWorld) {
    expect::status(world, &["Select base point"]);
}

#[when("the user click its lower-left corner and an endpoint 100 pixels above it")]
fn move_click_lower_left_and_100px_above(world: &mut BddWorld) {
    image_frame::click_corner(world);
    expect::status(world, &["Select endpoint"]);
    image_frame::click_above_corner(world);
}

#[then("the whole checkerboard moves upward and Select geometry to move appears")]
fn checkerboard_moves_upward_select_geometry(world: &mut BddWorld) {
    expect::status(world, &["geometry to move"]);
    image_frame::is_lifted(world);
}

/// Escape ends the step, and the panel can close with it. Done is there only when it stays open.
#[when("the user press Escape and then click Done separately")]
fn press_escape_then_done(world: &mut BddWorld) {
    ops::tap_key(world, "Escape");
    let nodes = world.query_widgets().expect("query widgets");
    if nodes.iter().any(|node| node.name == "Done") {
        click(world, "button", "Done");
    }
}

#[then("Move closes and the relocated image remains with count 263")]
fn move_closes_relocated_263(world: &mut BddWorld) {
    expect::panel_open(world, &["Move"], false);
    expect::dimensions_needed(world, 263);
    image_frame::is_lifted(world);
}

#[then("the original image location returns")]
#[then("the original location is restored")]
fn original_image_location_returns(world: &mut BddWorld) {
    image_frame::is_original(world);
}
