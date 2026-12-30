// SPDX-License-Identifier: GPL-2.0-only
//! Steps of the Display menu: Template, Toggle Visibility, Toggles and Transparency (#4304).

use crate::steps::advanced_surfacing::{
    audit::{
        collections::{add_flat_patch, add_level_patch},
        drawn_panels::{area_at, assert_drawn, click_place, look_down_at, pixel_of},
        notes::{recall, remember},
        saved_visibility::hide_surface,
    },
    domain_checks::create_keypoint_line,
    drawn_marks::{assert_marks, remember_places, steps_across, window_area},
    eval::blackbox::ensure_part_doc,
    geometry_probe::Point3,
    locator_text::assert_label_at,
    nav_pick::view_pick::{assert_reported, pick_place_with},
    shared::{click_ui_widget, start_named_tool},
    tool_windows::{fill_tool, open_tool},
};
use crate::steps::{drawing::frame_probe::pictures_at, expect};
use crate::world::BddWorld;
use cucumber::{given, then, when};

/// The curve that these steps and the X-ray steps pick, and its middle in cm.
pub(super) const CURVE: &str = "MarkedLine";
pub(super) const ON_CURVE: Point3 = [5.0, 5.0, -1.0];
/// Two panels of 10 cm that are apart.
pub(super) const PAIR: [&str; 2] = ["PanelA", "PanelB"];
const TEMPLATE: &str = "Template";
const FRONT: &str = "FrontSrf";
/// Places in cm on the front surface, with and without another surface behind it.
const OVER_AND_BESIDE: [Point3; 2] = [[2.5, 5.0, 1.0], [7.5, 5.0, 1.0]];

/// Add the curve along X, 1 cm below the XY plane.
pub(super) fn add_curve(world: &mut BddWorld) {
    let [_, y, z] = ON_CURVE;
    create_keypoint_line(world, CURVE, [0.0, y, z], [10.0, y, z]);
}

/// Click the middle of the curve from the top.
pub(super) fn click_curve(world: &mut BddWorld) {
    look_down_at(world, ON_CURVE);
    click_place(world, ON_CURVE);
}

pub(super) fn add_pair(world: &mut BddWorld) {
    add_flat_patch(world, PAIR[0], [0.0, 10.0], [0.0, 10.0]);
    add_flat_patch(world, PAIR[1], [15.0, 25.0], [0.0, 10.0]);
}

#[given("a picked curve")]
fn given_a_picked_curve(world: &mut BddWorld) {
    add_curve(world);
    remember_places(world, CURVE, &[ON_CURVE]);
    click_curve(world);
}

#[when("I template it")]
fn when_template_it(world: &mut BddWorld) {
    start_named_tool(world, TEMPLATE);
}

/// The kept picture has the usual colour of a curve that is not picked.
#[then("it is drawn as reference and cannot be picked with Pick Object")]
fn then_drawn_as_reference_not_pickable(world: &mut BddWorld) {
    pick_place_with(world, "Pick Object", ON_CURVE);
    assert_reported(world, &[]);
    assert_marks(world, CURVE, &[ON_CURVE], true);
}

#[given("a templated curve")]
fn given_a_templated_curve(world: &mut BddWorld) {
    given_a_picked_curve(world);
    when_template_it(world);
}

#[when("I click on it with the Pick tool")]
fn when_click_with_pick_tool(world: &mut BddWorld) {
    pick_place_with(world, "Pick Object", ON_CURVE);
}

#[then("it is not picked, but curve snap still snaps to it")]
fn then_not_picked_but_snappable(world: &mut BddWorld) {
    assert_reported(world, &[]);
    start_named_tool(world, "Curve Snap");
    let [x, y] = pixel_of(world, ON_CURVE);
    let moved = world.hover_at([x, y + 5]);
    moved.unwrap_or_else(|e| panic!("hover beside the curve: {e}"));
    assert_label_at(world, "On curve", ON_CURVE);
}

#[given("one visible and one invisible surface")]
#[given("surface A visible and surface B invisible")]
fn given_one_visible_one_invisible(world: &mut BddWorld) {
    add_pair(world);
    hide_surface(world, PAIR[1]);
}

#[when("I toggle visibility")]
fn when_toggle_visibility(world: &mut BddWorld) {
    start_named_tool(world, "Toggle Visibility");
}

#[then("the visible surface is hidden and the hidden one is shown")]
#[then("A is invisible and B is visible")]
fn then_visibility_swapped(world: &mut BddWorld) {
    assert_drawn(world, PAIR[0], false);
    assert_drawn(world, PAIR[1], true);
}

/// The full view of the model.
fn view_area(world: &BddWorld) -> [i16; 4] {
    window_area(world, "Viewport")
}

#[given("the grid is displayed")]
fn given_grid_displayed(world: &mut BddWorld) {
    ensure_part_doc(world);
    open_tool(world, "Toggles");
    expect::widget_checked(world, &["Grid"], true);
    let area = view_area(world);
    let steps = steps_across(world, area);
    remember(world, "grid-steps", &[steps as f64]);
}

#[when("I toggle the grid")]
fn when_toggle_grid(world: &mut BddWorld) {
    click_ui_widget(world, "Grid");
}

#[then("the grid is hidden")]
fn then_grid_hidden(world: &mut BddWorld) {
    expect::widget_checked(world, &["Grid"], false);
    let before = recall(world, "grid-steps")[0];
    let area = view_area(world);
    let after = steps_across(world, area) as f64;
    assert!(
        after < before,
        "lines across the view: {before} before, {after} after"
    );
}

#[given("Toggle Type Grid and Current Window")]
fn given_toggle_type_grid_current_window(world: &mut BddWorld) {
    ensure_part_doc(world);
    open_tool(world, "Toggles");
    for option in ["Grid", "Current Window"] {
        click_ui_widget(world, option);
    }
    click_ui_widget(world, "OK");
}

#[when(regex = r"^I invoke Toggles in the (\w+) window$")]
fn when_invoke_toggles_in_window(world: &mut BddWorld, win_name: String) {
    let [left, top, width, height] = window_area(world, &win_name);
    let clicked = world.click_at([left + width / 4, top + height / 4]);
    clicked.unwrap_or_else(|e| panic!("click in the window {win_name:?}: {e}"));
    start_named_tool(world, "Toggles");
}

#[then(regex = r"^the grid is hidden only in the (\w+) window$")]
fn then_grid_hidden_only_in_window(world: &mut BddWorld, win_name: String) {
    let areas = [win_name.as_str(), "Perspective"].map(|name| window_area(world, name));
    let [hidden, shown] = areas.map(|area| steps_across(world, area));
    assert_eq!(hidden, 0, "grid lines across the window {win_name:?}");
    assert!(shown > 0, "expected grid lines in the Perspective window");
}

/// The second surface is behind one half of the front surface.
#[given("opaque shaded surfaces")]
fn given_opaque_shaded_surfaces(world: &mut BddWorld) {
    add_level_patch(world, FRONT, [[0.0, 10.0], [0.0, 10.0]], 1.0);
    add_level_patch(world, "BehindSrf", [[0.0, 5.0], [0.0, 10.0]], -1.0);
    let contrast = contrast_of_halves(world);
    assert!(
        contrast < 12,
        "an opaque surface has a contrast of {contrast}"
    );
}

/// Largest difference in one colour channel between the two halves of the front surface.
fn contrast_of_halves(world: &mut BddWorld) -> u8 {
    look_down_at(world, [5.0, 5.0, 1.0]);
    std::thread::sleep(std::time::Duration::from_millis(500));
    let areas = OVER_AND_BESIDE.map(|at| area_at(world, at));
    let pictures = pictures_at(world, &areas, 1);
    let pairs = pictures[0][0].iter().zip(pictures[1][0]);
    let differences = pairs.map(|(a, b)| a.abs_diff(b));
    differences.max().unwrap_or_default()
}

#[when(regex = r"^I set surface transparency to (\d+) percent$")]
fn when_set_surface_transparency(world: &mut BddWorld, percent: u32) {
    fill_tool(world, "Transparency", &[("Surfaces", &percent.to_string())]);
}

#[then("surfaces are drawn semi-transparent")]
fn then_surfaces_semi_transparent(world: &mut BddWorld) {
    let contrast = contrast_of_halves(world);
    assert!(
        contrast >= 12,
        "the surface behind has a contrast of {contrast}"
    );
}

#[given("surfaces at 100 percent transparency in front of a curve")]
fn given_fully_transparent_surface_in_front_of_curve(world: &mut BddWorld) {
    add_curve(world);
    add_level_patch(world, FRONT, [[0.0, 10.0], [0.0, 10.0]], 1.0);
    when_set_surface_transparency(world, 100);
}

#[when("I click on the curve through the surface")]
fn when_click_curve_through_surface(world: &mut BddWorld) {
    click_curve(world);
}
