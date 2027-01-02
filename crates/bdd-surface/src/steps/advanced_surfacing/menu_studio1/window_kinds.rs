// SPDX-License-Identifier: GPL-2.0-only
//! Steps of the Display menu: Toggles and Show, for one of two windows side by side (#4405).

use super::display_b_1::{CURVE, ON_CURVE, add_curve};
use crate::steps::{
    advanced_surfacing::{
        audit::{
            drawn_panels::look_down_at,
            notes::{recall, remember},
        },
        drawn_marks::{steps_across, view_area},
        eval::blackbox::ensure_part_doc,
        nav_pick::view_pick::assert_reported,
        shared::{click_ui_widget, start_named_tool},
        tool_windows::{open_tool, set_checked},
    },
    drawing::frame_probe::pictures_at,
    expect,
    shell::live_controls::{click, eventually},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{Point, Vector},
    wire::SetCameraArgs,
};

const TOGGLES: &str = "Toggles";
const SHOW: &str = "Show";
/// The two windows, and the end of the title that the application gives to each.
const WINDOWS: [(&str, &str); 2] = [("Top", ":1"), ("Perspective", ":2")];
/// Side in pixels of the picture at the middle of a window, where the curve is.
const MIDDLE_PX: i16 = 24;
/// Smallest difference in one colour channel between a curve and the background.
const CONTRAST: u8 = 40;

/// The part of the screen below the title bar of the window `name`.
fn window_area(world: &BddWorld, name: &str) -> [i16; 4] {
    let end = WINDOWS.iter().find(|(window, _)| *window == name);
    let (_, end) = end.unwrap_or_else(|| panic!("window {name:?}: expected one of {WINDOWS:?}"));
    let [_, view_top, _, view_height] = view_area(world);
    let bar = eventually("the title bar of the window", || {
        let nodes = world.query_widgets()?;
        let is_bar = |node: &&crate::a11y::A11yNode| {
            node.name.starts_with("Window ") && node.name.ends_with(end)
        };
        let found = nodes.iter().find(is_bar).and_then(|node| node.bounds);
        found.ok_or_else(|| format!("expected a title bar with the number {end:?}"))
    });
    let [left, top, width, height] = bar;
    [
        left,
        top + height,
        width,
        view_top + view_height - top - height,
    ]
}

fn middle_of([left, top, width, height]: [i16; 4]) -> [i16; 2] {
    [left + width / 2, top + height / 2]
}

/// Look at the middle of the curve from a place that is not above it.
fn look_from_corner(world: &BddWorld) {
    let [x, y, z] = ON_CURVE;
    let camera = SetCameraArgs {
        eye: Point {
            x: x + 20.0,
            y: y - 25.0,
            z: z + 20.0,
        },
        target: Point { x, y, z },
        up: Vector {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        fov: std::f64::consts::FRAC_PI_4,
        ..Default::default()
    };
    let set = world
        .client()
        .expect("wire client")
        .view()
        .set_camera(&camera);
    set.unwrap_or_else(|e| panic!("view.setCamera({camera:?}): {e}"));
}

/// Put the part in the middle of the window. The camera of the API uses the middle of the screen.
fn fit_view(world: &mut BddWorld) {
    start_named_tool(world, "ZOOM");
    world.settle_input();
}

/// Open a second window of the part, and put the two side by side. Each keeps its own camera.
fn open_both_windows(world: &mut BddWorld) {
    ensure_part_doc(world);
    look_down_at(world, ON_CURVE);
    fit_view(world);
    click(world, "tab", "View");
    click(world, "button", "New");
    eventually("the second window", || {
        let nodes = world.query_widgets()?;
        let has_second = nodes.iter().any(|node| node.name.ends_with(":2"));
        has_second
            .then_some(())
            .ok_or_else(|| "expected a tab with the number 2".into())
    });
    look_from_corner(world);
    fit_view(world);
    click_ui_widget(world, "Documents");
    click_ui_widget(world, "Vertical Tile");
}

/// A click on the title bar brings the window to the front, and picks nothing.
fn go_to_window(world: &mut BddWorld, name: &str) {
    let [left, top, width, _] = window_area(world, name);
    let clicked = world.click_at([left + width / 2, top - 8]);
    clicked.unwrap_or_else(|e| panic!("click the title bar of the window {name:?}: {e}"));
    world.settle_input();
}

/// The pixels at the middle of the window that are not as its background.
fn marks_in_middle(world: &mut BddWorld, name: &str) -> usize {
    world.settle_input();
    let [x, y] = middle_of(window_area(world, name)).map(|value| value - MIDDLE_PX / 2);
    let area = [x, y, MIDDLE_PX, MIDDLE_PX];
    let picture = pictures_at(world, &[area], MIDDLE_PX as usize).concat();
    let background = picture[0];
    let differs = |colour: &&[u8; 3]| {
        let mut channels = colour.iter().zip(background);
        channels.any(|(a, b)| a.abs_diff(b) >= CONTRAST)
    };
    picture.iter().filter(differs).count()
}

fn assert_curve(world: &mut BddWorld, window: &str, is_shown: bool) {
    eventually("the curve in the window", || {
        let marks = marks_in_middle(world, window);
        let is_right = (marks > 0) == is_shown;
        let message = || format!("{window}: expected the curve {is_shown}, got {marks} pixels");
        is_right.then_some(()).ok_or_else(message)
    });
}

/// A picture of a window behind the front one comes some frames later.
fn assert_grid(world: &mut BddWorld, window: &str, is_shown: bool) {
    eventually("the grid in the window", || {
        let area = window_area(world, window);
        let steps = steps_across(world, area);
        let is_right = (steps > 0) == is_shown;
        let message = || format!("{window}: expected the grid {is_shown}, got {steps} steps");
        is_right.then_some(()).ok_or_else(message)
    });
}

fn set_grid(world: &mut BddWorld, is_shown: bool) {
    open_tool(world, TOGGLES);
    set_checked(world, "Grid", is_shown);
    click_ui_widget(world, "OK");
}

fn grid_steps(world: &mut BddWorld) -> f64 {
    let area = view_area(world);
    steps_across(world, area) as f64
}

/// A new part has no grid, thus the step turns it on.
#[given("the grid is displayed")]
fn given_grid_displayed(world: &mut BddWorld) {
    ensure_part_doc(world);
    look_down_at(world, [0.0; 3]);
    let empty = grid_steps(world);
    set_grid(world, true);
    let steps = grid_steps(world);
    assert!(
        steps > empty,
        "{empty} steps without and {steps} with a grid"
    );
    remember(world, "steps-without-grid", &[empty]);
}

#[when("I toggle the grid")]
fn when_toggle_grid(world: &mut BddWorld) {
    set_grid(world, false);
}

#[then("the grid is hidden")]
fn then_grid_hidden(world: &mut BddWorld) {
    let steps = grid_steps(world);
    assert_eq!(
        [steps],
        *recall(world, "steps-without-grid"),
        "steps across the view"
    );
    open_tool(world, TOGGLES);
    expect::widget_checked(world, &["Grid"], false);
}

/// The panel keeps the choice of the windows, and the grid is in both windows at the start.
#[given("Toggle Type Grid and Current Window")]
fn given_toggle_type_grid_current_window(world: &mut BddWorld) {
    open_both_windows(world);
    set_grid(world, true);
    open_tool(world, TOGGLES);
    click(world, "radio button", "Current Window");
    click_ui_widget(world, "OK");
    for (window, _) in WINDOWS {
        assert_grid(world, window, true);
    }
}

#[when(regex = r"^I invoke Toggles in the (\w+) window$")]
fn when_invoke_toggles_in_window(world: &mut BddWorld, window: String) {
    go_to_window(world, &window);
    set_grid(world, false);
}

#[then(regex = r"^the grid is hidden only in the (\w+) window$")]
fn then_grid_hidden_only_in_window(world: &mut BddWorld, hidden: String) {
    for (window, _) in WINDOWS {
        assert_grid(world, window, window != hidden);
    }
}

#[given("a top window and a perspective window")]
fn given_top_and_perspective_windows(world: &mut BddWorld) {
    add_curve(world);
    open_both_windows(world);
    for (window, _) in WINDOWS {
        assert_curve(world, window, true);
    }
}

#[when("I hide curves in the top window only")]
fn when_hide_curves_in_top_only(world: &mut BddWorld) {
    go_to_window(world, "Top");
    open_tool(world, SHOW);
    set_checked(world, "All Windows", false);
    set_checked(world, "Curves", false);
    click_ui_widget(world, "OK");
}

#[then("curves disappear from the top window and remain in the perspective window")]
fn then_curves_hidden_top_visible_persp(world: &mut BddWorld) {
    assert_curve(world, "Top", false);
    assert_curve(world, "Perspective", true);
}

fn click_middle(world: &mut BddWorld, window: &str) {
    let place = middle_of(window_area(world, window));
    let clicked = world.click_at(place);
    clicked.unwrap_or_else(|e| panic!("click {place:?} in the window {window:?}: {e}"));
    world.settle_input();
}

/// The same click picks the curve while the window shows it.
#[given("curves are hidden in the Top window")]
fn given_curves_hidden_in_top(world: &mut BddWorld) {
    given_top_and_perspective_windows(world);
    go_to_window(world, "Top");
    click_middle(world, "Top");
    assert_reported(world, &[CURVE]);
    when_hide_curves_in_top_only(world);
}

#[when("I click where a curve lies in the Top window")]
fn when_click_curve_in_top(world: &mut BddWorld) {
    click_middle(world, "Top");
}

#[then("the curve is not picked")]
fn then_curve_not_picked(world: &mut BddWorld) {
    assert_reported(world, &[]);
}
