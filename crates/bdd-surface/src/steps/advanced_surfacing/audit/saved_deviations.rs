// SPDX-License-Identifier: GPL-2.0-only
//! The locators with a smallest and a largest deviation, in the view and in the file (#4405).

use super::{
    collections::{add_flat_patch, add_level_patch},
    deviation_places::{
        assert_comb, assert_limits, assert_same_limits, assert_same_places, keep_limits,
        limit_places, limits, look_from_below, look_from_front,
    },
    drawn_panels::{click_place, look_down_at},
    notes::{recall, remember},
    saved_labels::{DEVIATION, drag_measured},
    saved_planes::{create_offset_plane, move_offset_plane},
};
use crate::{
    steps::advanced_surfacing::{
        domain_checks::{create_keypoint_line, save_close_and_reopen_active_part},
        edit_panel::set_open_choice,
        eval_ext1::locators::add_curve_deviation,
        eval_ext2::locators::{
            PLANE, add_level_plane_locator, add_nearly_planar_curve,
            when_add_object_to_plane_locator,
        },
        geometry_probe::Point3,
        label_drag::{assert_label_dragged, drag_label, spaces_in_line},
        locator_text::{
            MM, assert_label_at, assert_label_count, assert_row_at, assert_value_shown,
        },
        shared::{add_named_feature, click_ui_widget, exec_cmd, start_named_tool},
        studio_locators::{add_two_curves, compare_curves},
        tool_windows::fill_field,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

/// The places in cm where the comb of each scene must be, in a view from above or from the front.
struct Scene {
    is_front: bool,
    comb: [Point3; 2],
    /// Height in pixels of the area with the needles.
    height: i16,
}

const CURVES: usize = 0;
const CURVE_SURFACE: usize = 1;
const SURFACES: usize = 2;
const TO_PLANE: usize = 3;
const SCENES: [Scene; 4] = [
    Scene {
        is_front: false,
        comb: [[5.5, 0.06, 0.0], [7.3, 0.06, 0.0]],
        height: 5,
    },
    Scene {
        is_front: true,
        comb: [[4.5, 5.0, 0.126], [6.3, 5.0, 0.126]],
        height: 5,
    },
    Scene {
        is_front: true,
        comb: [[6.6, 5.0, 0.05], [8.9, 5.0, 0.05]],
        // The needles are in rows before and behind these places.
        height: 170,
    },
    Scene {
        is_front: true,
        comb: [[0.4, 0.9, 0.02], [1.7, 0.9, 0.02]],
        height: 5,
    },
];
const SCENE: &str = "deviation-scene";
/// The camera of a view from above is 40 cm above its target, thus it is 5 cm above the curves.
const CLOSE_VIEW_CM: f64 = -35.0;
/// Where the user clicks the two curves that differ by 0 to 2 mm.
const ON_CURVES: [Point3; 2] = [[9.0, 0.0, 0.0], [9.0, 0.18, 0.0]];
/// The end of the first curve in cm, which is farthest from the second one.
const FAR_END: Point3 = [10.0, 0.0, 0.0];

fn assert_scene_comb(world: &mut BddWorld, scene: usize, is_shown: bool) {
    let Scene { comb, height, .. } = &SCENES[scene];
    assert_comb(world, (*comb, *height), is_shown);
}

fn look_at_comb(world: &BddWorld, scene: usize) {
    let Scene { is_front, comb, .. } = &SCENES[scene];
    let middle: Point3 = std::array::from_fn(|axis| (comb[0][axis] + comb[1][axis]) / 2.0);
    match is_front {
        true => look_from_front(world, middle),
        false => look_down_at(world, [middle[0], middle[1], CLOSE_VIEW_CM]),
    }
}

/// Look at the full curves. The labels of the two limits are far from each other here.
fn look_at_all(world: &BddWorld) {
    look_down_at(world, [-3.0, 0.0, 0.0]);
}

/// Change the mean value and switch the comb off in the open panel, and accept it.
fn accept_without_comb(world: &mut BddWorld, scene: usize) {
    look_at_comb(world, scene);
    assert_scene_comb(world, scene, true);
    for switch in ["Show Mean", "Show Comb"] {
        click_ui_widget(world, switch);
    }
    assert_scene_comb(world, scene, false);
    click_ui_widget(world, "OK");
    remember(world, SCENE, &[scene as f64]);
}

fn assert_no_comb(world: &mut BddWorld) {
    let scene = recall(world, SCENE)[0] as usize;
    look_at_comb(world, scene);
    assert_scene_comb(world, scene, false);
}

#[then("the locator shows the mean value and no comb")]
fn then_mean_and_no_comb(world: &mut BddWorld) {
    assert_no_comb(world);
    assert_label_count(world, "Mean: ", 1);
}

#[then("the locator shows no mean value and no comb")]
fn then_no_mean_and_no_comb(world: &mut BddWorld) {
    assert_no_comb(world);
    assert_label_count(world, "Max: ", 1);
    assert_label_count(world, "Mean: ", 0);
}

fn start_curves(world: &mut BddWorld) {
    add_two_curves(world);
    compare_curves(world, ON_CURVES);
}

#[given("a curve-to-curve locator that reports a minimum near 0 mm and a maximum near 2 mm")]
#[given("a minimum and maximum deviation locator between two curves")]
fn given_curve_locator(world: &mut BddWorld) {
    start_curves(world);
    click_ui_widget(world, "OK");
    look_at_all(world);
    assert_limits(world, [0.0, 2.0]);
    keep_limits(world);
}

#[given("a curve-to-curve locator with Show Mean on and Show Comb off")]
fn given_curve_locator_without_comb(world: &mut BddWorld) {
    start_curves(world);
    accept_without_comb(world, CURVES);
}

#[given("a curve-to-curve locator whose range is limited to Start 0.25 and End 0.75")]
fn given_curve_locator_with_range(world: &mut BddWorld) {
    start_curves(world);
    fill_field(world, "Start", "0.25");
    fill_field(world, "End", "0.75");
    click_ui_widget(world, "OK");
}

#[then("the locator measures the \"from\" curve between 0.25 and 0.75 only")]
fn then_part_of_curve_is_measured(world: &mut BddWorld) {
    assert_limits(world, [0.5, 1.5]);
    let starts = ["Min", "Max"].map(|name| limit_places(world, name)[0]);
    assert_eq!(starts, [25.0, 75.0], "places in mm on the first curve");
}

/// The curves are 50 mm apart, and 30 mm from above.
#[given("a curve-to-curve locator created with Length Projected in the top view")]
fn given_projected_curve_locator(world: &mut BddWorld) {
    create_keypoint_line(world, "LowCurve", [0.0; 3], [10.0, 0.0, 0.0]);
    create_keypoint_line(world, "HighCurve", [0.0, 3.0, 4.0], [10.0, 3.0, 4.0]);
    start_named_tool(world, "Curve to Curve");
    set_open_choice(world, "Length", "Projected");
    look_at_all(world);
    for place in [[5.0, 0.0, 0.0], [5.0, 3.0, 4.0]] {
        click_place(world, place);
    }
    click_ui_widget(world, "OK");
}

#[when("I save the document, reopen it and switch to the front view")]
fn when_reopened_from_front(world: &mut BddWorld) {
    save_close_and_reopen_active_part(world);
    exec_cmd(world, "View.Orient.Front");
}

/// A click beside the middle of the view is not parallel to the axis of the view, but the locator
/// uses only the axis.
#[then("the locator still reports the deviation projected onto the plane of the top view")]
fn then_projected_deviation(world: &mut BddWorld) {
    assert_limits(world, [30.0, 30.0]);
    assert_value_shown(world, 30.0, MM);
}

fn drag_largest(world: &mut BddWorld) {
    look_at_all(world);
    drag_label(world, "Max: ", FAR_END);
}

#[given("a curve-to-curve locator whose maximum label was dragged aside")]
fn given_curve_locator_with_dragged_label(world: &mut BddWorld) {
    given_curve_locator(world);
    drag_largest(world);
}

#[when("I drag its maximum label aside")]
fn when_drag_largest(world: &mut BddWorld) {
    drag_largest(world);
}

#[then(
    "the maximum label is at the dragged position and the minimum label is at its default position"
)]
#[then("the maximum label moves and the minimum label stays where it was")]
fn then_only_largest_is_dragged(world: &mut BddWorld) {
    look_at_all(world);
    assert_label_dragged(world, "Max: ", FAR_END);
    assert_label_at(world, "Min: ", [0.0; 3]);
}

#[then("the locator reports the same minimum and maximum")]
#[then("the locator reports the same minimum and maximum distances")]
fn then_same_limits(world: &mut BddWorld) {
    assert_same_limits(world);
}

#[then("each value is marked at the same place on both curves as before")]
#[then("each value is marked at the same place on both surfaces as before")]
#[then("each value is marked at the same place on the curve and on the surface as before")]
fn then_same_places(world: &mut BddWorld) {
    look_at_all(world);
    assert_same_places(world);
}

/// The curve rises from 2 mm to 3 mm above a flat surface.
#[given("a curve lying near a surface")]
fn given_curve_near_surface(world: &mut BddWorld) {
    add_flat_patch(world, "NearSurface", [0.0, 10.0], [0.0, 10.0]);
    create_keypoint_line(world, "NearCurve", [1.0, 5.0, 0.2], [9.0, 5.0, 0.3]);
}

#[when("I add a curve-to-surface locator")]
fn when_add_curve_to_surface(world: &mut BddWorld) {
    measure_curve_to_surface(world);
    click_ui_widget(world, "OK");
}

/// The open panel shows the locator, and the browser has it after OK.
fn measure_curve_to_surface(world: &mut BddWorld) {
    start_named_tool(world, "Curve to Surface");
    look_at_all(world);
    for place in [[5.0, 5.0, 0.25], [5.0, 2.0, 0.0]] {
        click_place(world, place);
    }
}

#[then("the locator reports the minimum and maximum distances from the curve to the surface")]
fn then_curve_to_surface_limits(world: &mut BddWorld) {
    assert_limits(world, [2.0, 3.0]);
    assert_label_at(world, "Min: 2 mm", [1.0, 5.0, 0.2]);
    assert_label_at(world, "Max: 3 mm", [9.0, 5.0, 0.3]);
}

#[given("a curve-to-surface locator on a curve lying near a surface")]
fn given_curve_to_surface_locator(world: &mut BddWorld) {
    given_curve_near_surface(world);
    when_add_curve_to_surface(world);
    keep_limits(world);
}

#[given("a curve-to-surface locator with Show Mean on and Show Comb off")]
fn given_curve_to_surface_without_comb(world: &mut BddWorld) {
    given_curve_near_surface(world);
    measure_curve_to_surface(world);
    accept_without_comb(world, CURVE_SURFACE);
}

/// The copy has the borders of the patch, and its middle is 1 mm higher: the middle control point of
/// a curve of degree 2 lifts the curve by one half of its own height.
#[given("a patch and its rebuilt copy")]
fn given_patch_and_copy(world: &mut BddWorld) {
    add_flat_patch(world, "Patch", [0.0, 10.0], [0.0, 10.0]);
    let row = |y: f64, middle: f64| [[0.0, y, 0.0], [5.0, y, middle], [10.0, y, 0.0]];
    let args = json!({ "uCurves": [row(0.0, 0.0), row(5.0, 0.2), row(10.0, 0.0)] });
    add_named_feature(world, "networkSurface", args, "RebuiltCopy");
}

/// The lower surface is in front from below, and the other one is in front from above.
fn compare_surfaces(world: &mut BddWorld) {
    start_named_tool(world, "Surface to Surface");
    let at = [4.0, 4.0, 0.0];
    look_from_below(world, at);
    click_place(world, at);
    look_down_at(world, at);
    click_place(world, at);
}

#[when("I add a surface-to-surface locator")]
fn when_add_surface_to_surface(world: &mut BddWorld) {
    compare_surfaces(world);
    click_ui_widget(world, "OK");
}

/// The nearest place of a sloped surface is not directly above, thus 1 mm is the upper limit.
#[then("the locator reports the minimum and maximum distances between them")]
fn then_surface_limits(world: &mut BddWorld) {
    let [least, most] = limits(world);
    let is_correct = least.abs() < 0.001 && (0.99..=1.0).contains(&most);
    assert!(
        is_correct,
        "expected 0 and about 1 mm, got {least} and {most}"
    );
    assert_label_at(world, "Max: ", [5.0, 5.0, 0.0]);
}

#[given("a surface-to-surface locator between a patch and its rebuilt copy")]
fn given_surface_locator(world: &mut BddWorld) {
    given_patch_and_copy(world);
    compare_surfaces(world);
    click_ui_widget(world, "OK");
    keep_limits(world);
}

#[given("a surface-to-surface locator with Show Mean on and Show Comb off")]
fn given_surface_locator_without_comb(world: &mut BddWorld) {
    given_patch_and_copy(world);
    compare_surfaces(world);
    accept_without_comb(world, SURFACES);
}

#[given("an object-to-plane locator with Show Mean off and Show Comb off")]
fn given_plane_locator_without_comb(world: &mut BddWorld) {
    add_level_plane_locator(world);
    accept_without_comb(world, TO_PLANE);
}

#[given("an object-to-plane locator between a curve and a construction plane")]
fn given_plane_locator(world: &mut BddWorld) {
    add_nearly_planar_curve(world);
    create_offset_plane(world, PLANE);
    when_add_object_to_plane_locator(world);
    click_ui_widget(world, "OK");
    keep_limits(world);
}

#[when("I save the document, reopen it and move the construction plane 1 mm along its normal")]
fn when_plane_moves(world: &mut BddWorld) {
    save_close_and_reopen_active_part(world);
    move_offset_plane(world, "1 mm");
}

/// The plane goes up, thus the curve is 1 mm lower from it.
#[then("the reported minimum and maximum each change by 1 mm")]
fn then_limits_change(world: &mut BddWorld) {
    assert_limits(world, [-1.0, -0.5]);
}

/// The curve goes from the middle of the surface to 40 mm beyond its border.
#[given("a curve extending beyond a trimmed surface")]
fn given_curve_beyond_surface(world: &mut BddWorld) {
    add_flat_patch(world, "NearSurface", [0.0, 10.0], [0.0, 10.0]);
    create_keypoint_line(world, "LongCurve", [5.0, 5.0, 0.2], [14.0, 5.0, 0.2]);
}

/// The scenario has no step that measures, thus this step does it. The comb has 32 needles at equal
/// distances. The needle 8 is above the surface, and the needle 19 goes to the border.
#[then("samples beyond the trim show dashed needles to the boundary")]
fn then_needles_have_dashes(world: &mut BddWorld) {
    measure_curve_to_surface(world);
    let start = |needle: f64| [5.0 + 9.0 * (needle + 0.5) / 32.0, 5.0, 0.2];
    let [above, beyond] = [start(8.0), start(19.0)];
    look_from_front(world, above);
    let full = spaces_in_line(world, [above, [above[0], 5.0, 0.0]]);
    look_from_front(world, beyond);
    // All these needles go to one place, thus only their first half is free of other needles.
    let half = [(beyond[0] + 10.0) / 2.0, 5.0, 0.1];
    let dashes = spaces_in_line(world, [beyond, half]);
    assert!(
        full <= 1 && dashes >= 2,
        "expected a full needle and dashes, got {full} and {dashes} spaces"
    );
}

#[given("surface B is a 1 mm offset of A")]
fn given_offset_surface(world: &mut BddWorld) {
    add_flat_patch(world, "SurfaceA", [0.0, 10.0], [0.0, 10.0]);
    add_level_patch(world, "SurfaceB", [[0.0, 10.0], [0.0, 10.0]], 0.1);
}

/// The scenario has no step that measures, thus this step does it.
#[then("the maximum deviation shows 1")]
fn then_largest_is_one(world: &mut BddWorld) {
    when_add_surface_to_surface(world);
    assert_limits(world, [1.0, 1.0]);
    assert_value_shown(world, 1.0, MM);
}

#[given("a deviation locator placed at the middle of a curve")]
fn given_deviation_at_middle(world: &mut BddWorld) {
    add_curve_deviation(world);
}

#[then("the locator shows the same deviation at the middle of the curve")]
fn then_same_deviation(world: &mut BddWorld) {
    let (words, at) = DEVIATION;
    assert_row_at(world, "Point-on-Curve Locator", [at[0], 0.0, 0.0]);
    look_at_all(world);
    assert_label_at(world, words, at);
}

#[given("a deviation locator whose label was dragged aside")]
fn given_dragged_deviation(world: &mut BddWorld) {
    add_curve_deviation(world);
    look_at_all(world);
    drag_measured(world, DEVIATION);
}
