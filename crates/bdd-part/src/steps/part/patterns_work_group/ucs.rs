// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for User Coordinate System (UCS) (#4305, #4432).

use super::datum_check::select_row;
use crate::{
    steps::{
        camera_view::Space,
        drawing::frame_probe::colors_at,
        expect,
        part::{
            panel,
            patterns_work_group::ops::assert_body_count_at_least,
            shared::{assert_panel_closed, click_part_widget},
            solid_pick,
        },
        shell::live_controls::expect_mark,
        sketch::pick::ink::{around, selection_color},
    },
    wait::wait_for,
    world::BddWorld,
};
use cucumber::{given, then, when};
use std::time::Duration;

const CMD: &str = "Work.UCS";
const TITLE: &str = "UCS";
/// The distance (pixels) from the left border of a browser row to the middle of its arrow.
const ARROW_CENTER: i16 = 8;
const SHOW_TIME: Duration = Duration::from_secs(5);

#[given("the rectangular solid has a selectable model vertex")]
fn rectangular_solid_has_selectable_vertex(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
}

#[when("the user starts UCS and selects the vertex")]
fn start_ucs_and_select_vertex(world: &mut BddWorld) {
    panel::open(world, CMD, TITLE);
    pick_corner(world, "Origin Point", None);
}

/// Click the corner of the box that is nearest to the viewer, or its neighbour along an axis.
/// The view looks at the part from the positive side of each axis.
fn pick_corner(world: &mut BddWorld, field: &str, along: Option<usize>) {
    let [lowest, highest] = solid_pick::body_box(world, 0);
    let mut corner = highest;
    if let Some(axis) = along {
        corner[axis] = lowest[axis];
    }
    panel::press(world, field, "button");
    solid_pick::click_space(world, corner);
    panel::field_holds(world, field, "1/1");
}

#[then("the MCAD Software displays a triad at the selected location")]
fn displays_triad_at_selected_location(world: &mut BddWorld) {
    expect::panel_open(world, &[TITLE], true);
    expect::field_value(world, "Origin Point", "1/1");
    expect::widget_enabled(world, &["OK"], true);
}

#[then("prompts for the X-axis direction")]
fn prompts_for_x_axis_direction(world: &mut BddWorld) {
    panel::field_holds(world, "Point on X Axis", "0/1");
}

#[given("UCS has been started at a solid vertex and is prompting for the X-axis direction")]
fn ucs_started_and_prompting_x(world: &mut BddWorld) {
    start_ucs_and_select_vertex(world);
    prompts_for_x_axis_direction(world);
}

#[when("the user chooses the displayed X direction")]
fn choose_displayed_x_direction(world: &mut BddWorld) {
    pick_corner(world, "Point on X Axis", Some(0));
}

#[then("the MCAD Software prompts for the Y-axis direction")]
fn prompts_for_y_axis_direction(world: &mut BddWorld) {
    panel::field_holds(world, "Point on Y Side", "0/1");
}

#[given("UCS has been started at a solid vertex and displays its triad")]
fn ucs_started_and_displays_triad(world: &mut BddWorld) {
    start_ucs_and_select_vertex(world);
}

#[when(
    "the user clicks the displayed triad handle and the MCAD Software prompts for the Y-axis direction"
)]
fn click_triad_handle_prompt_y(world: &mut BddWorld) {
    choose_displayed_x_direction(world);
    prompts_for_y_axis_direction(world);
}

#[when("the user clicks near the displayed Y direction")]
fn click_near_displayed_y_direction(world: &mut BddWorld) {
    pick_corner(world, "Point on Y Side", Some(1));
    panel::accept(world, TITLE);
}

#[then("the MCAD Software returns to Ready and UCS1 appears in the browser")]
fn returns_ready_and_ucs1_in_browser(world: &mut BddWorld) {
    assert_panel_closed(world, TITLE);
    expect::browser_rows(world, &["UCS1"], true);
    panel::healthy(world, "UCS1");
    frame_is_correct(world);
}

/// A place on each axis of the new system. X and Y go along the edges of the box to the corners
/// that the user clicked, thus Z goes up from the first corner.
fn axis_places(world: &BddWorld) -> [Space; 3] {
    /// The view shows 2 cm of each axis.
    const ALONG: f64 = 1.5;
    let [_, corner] = solid_pick::body_box(world, 0);
    let mut places = [corner; 3];
    for (axis, place) in places.iter_mut().enumerate() {
        place[axis] += if axis == 2 { ALONG } else { -ALONG };
    }
    places
}

/// Each axis of the system gets the color of the selection only when the user selects its row.
fn frame_is_correct(world: &mut BddWorld) {
    let wanted = selection_color(world);
    let lines = axis_places(world).map(|place| around(solid_pick::free_pixel(world, place)));
    for line in lines {
        let seen = colors_at(world, line);
        let is_free = !seen.iter().any(|color| is_axis_color(*color, wanted));
        assert!(is_free, "{line:?} before the selection: got {seen:?}");
    }
    select_row(world, "UCS1");
    for line in lines {
        axis_becomes_selected(world, line, wanted);
    }
}

fn axis_becomes_selected(world: &mut BddWorld, line: [i16; 4], wanted: [u8; 3]) {
    let mut seen = Vec::new();
    let found = wait_for(SHOW_TIME, || {
        seen = colors_at(world, line);
        let mut colors = seen.iter();
        colors
            .any(|color| is_axis_color(*color, wanted))
            .then_some(())
    });
    assert!(
        found.is_some(),
        "axis at pixels {line:?}: expected about {wanted:?}, got {seen:?}"
    );
}

/// The axes X and Y are on edges of the box, thus their pixels have a part of the color of the
/// edge.
fn is_axis_color(color: [u8; 3], wanted: [u8; 3]) -> bool {
    const EDGE_SHARE: i32 = 48;
    let mut channels = color.into_iter().zip(wanted);
    channels.all(|(seen, wanted)| (i32::from(seen) - i32::from(wanted)).abs() <= EDGE_SHARE)
}

#[when("the user expands UCS1")]
fn user_expands_ucs1(world: &mut BddWorld) {
    let [_, middle] = panel::feature_row(world, "UCS1");
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let mut rows = nodes.iter().filter(|node| node.role == "tree item");
    let row = rows.find(|node| node.name == "UCS1");
    let [left, ..] = row.and_then(|node| node.bounds).expect("the UCS1 row");
    let arrow = [left + ARROW_CENTER, middle];
    world.click_at(arrow).expect("click the arrow of UCS1");
}

#[then("the browser lists its YZ, XZ, and XY planes, X, Y, and Z axes, and center point")]
fn browser_lists_ucs_children(world: &mut BddWorld) {
    // The origin of the part has rows with the same names, thus the name tells the owner.
    let items = [
        "YZ Plane",
        "XZ Plane",
        "XY Plane",
        "X Axis",
        "Y Axis",
        "Z Axis",
        "Center Point",
    ];
    for item in items {
        let _ = panel::feature_row(world, &format!("{item} (UCS1)"));
    }
}

#[given("the user starts UCS at a selectable solid vertex")]
fn user_starts_ucs_at_vertex(world: &mut BddWorld) {
    start_ucs_and_select_vertex(world);
}

#[given(
    "the user selects the displayed X direction and then the displayed Y direction to create UCS1"
)]
fn select_x_then_y_to_create_ucs1(world: &mut BddWorld) {
    choose_displayed_x_direction(world);
    click_near_displayed_y_direction(world);
    expect::browser_rows(world, &["UCS1"], true);
}

#[given("UCS1 is visible and expanded in the browser")]
fn ucs1_visible_and_expanded(world: &mut BddWorld) {
    user_expands_ucs1(world);
    browser_lists_ucs_children(world);
}

#[when("the user opens its context menu and clicks Visibility")]
fn open_ucs_menu_and_click_visibility(world: &mut BddWorld) {
    let row = panel::feature_row(world, "UCS1");
    world.right_click_at(row).expect("right-click UCS1");
    click_part_widget(world, "Visibility");
}

#[when("the user clicks Visibility again")]
fn click_visibility_again(world: &mut BddWorld) {
    let [.., above] = axis_places(world);
    let axis = around(solid_pick::free_pixel(world, above));
    let hidden = colors_at(world, axis);
    // The menu from the last check is still open.
    click_part_widget(world, "Visibility");
    let shown = wait_for(SHOW_TIME, || {
        (colors_at(world, axis) != hidden).then_some(())
    });
    assert!(
        shown.is_some(),
        "Z axis of UCS1 at {axis:?}: expected new colors, got {hidden:?}"
    );
}

#[then("the UCS triad is visible in the part display")]
fn ucs_triad_visible_in_part_display(world: &mut BddWorld) {
    let row = panel::feature_row(world, "UCS1");
    world.right_click_at(row).expect("right-click UCS1");
    expect_mark(world, "Visibility", true);
}

#[given("UCS1 exists in the browser")]
fn ucs1_exists_in_browser(world: &mut BddWorld) {
    expect::browser_rows(world, &["UCS1"], true);
}

#[when("the user opens its context menu and chooses Redefine Feature")]
fn open_ucs_menu_and_redefine(world: &mut BddWorld) {
    let row = panel::feature_row(world, "UCS1");
    world.right_click_at(row).expect("right-click UCS1");
    // The toolbar of the selection in the view has a button with the same name, and it moves (#4405).
    panel::press(world, "Edit Feature", "list item");
    expect::panel_open(world, &[TITLE], true);
}
