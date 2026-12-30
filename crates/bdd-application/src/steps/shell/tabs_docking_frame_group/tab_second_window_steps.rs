// SPDX-License-Identifier: GPL-2.0-only
//! Steps for two windows of one part, each with its own view (#4308).

use super::{ops, tab_driver as tabs, tab_home_steps as home, tab_sketch_steps as sketches};
use crate::{
    a11y::A11yNode, steps::shell::live_shell::capture_and_verify_vulkan_frame, world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{ISO_TOP_RIGHT_VIEW_ORIENTATION, TOP_VIEW_ORIENTATION, ViewOrientationTypeEnum},
    wire::{CameraView, SetOrientationArgs},
};
use tabs::OpenTab;

const ZOOM_CLICKS: i16 = 4;
/// Two views are the same when each coordinate agrees to a micrometer (the unit is cm).
const SAME_PLACE_CM: f64 = 1e-4; // tol:view comparison of cameras that no input moved
/// The part of the view direction along a model axis that counts as "not along this axis".
const OFF_AXIS: f64 = 1e-6; // tol:angular direction cosine of a standard view

fn part(world: &BddWorld) -> OpenTab {
    tabs::opened_kind(world, "part")
}

fn window_name(world: &BddWorld, number: u32) -> String {
    format!("{}:{number}", part(world).name)
}

fn assert_window_in_front(world: &BddWorld, number: u32) {
    let name = window_name(world, number);
    tabs::eventually("window in front", || {
        let tab = tabs::control(world, "tab", &name)?;
        let front = tab.checked.then_some(());
        front.ok_or_else(|| format!("expected the tab {name:?} in front"))
    });
}

fn show_window(world: &mut BddWorld, number: u32) {
    let name = window_name(world, number);
    tabs::click(world, "tab", &name);
    assert_window_in_front(world, number);
}

fn show_window_through_home(world: &mut BddWorld, number: u32) {
    home::show_home(world);
    show_window(world, number);
}

fn camera(world: &BddWorld) -> CameraView {
    let client = world.client().expect("wire client");
    client.view().camera().expect("view.camera")
}

fn turn_view(world: &BddWorld, orientation: ViewOrientationTypeEnum) {
    let request = SetOrientationArgs {
        orientation,
        fit: true,
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let turned = client.view().set_orientation(&request);
    turned.expect("view.setOrientation");
}

/// From the eye to the target, along the three model axes.
fn sight_line(view: &CameraView) -> [f64; 3] {
    let (eye, target) = (&view.eye, &view.target);
    [target.x - eye.x, target.y - eye.y, target.z - eye.z]
}

fn distance(view: &CameraView) -> f64 {
    sight_line(view)
        .iter()
        .map(|part| part * part)
        .sum::<f64>()
        .sqrt()
}

/// How many model axes the view direction leans to: 1 in a standard view, 3 in an isometric one.
fn axes_in_sight(view: &CameraView) -> usize {
    let length = distance(view);
    let along = sight_line(view).map(|part| (part / length).abs() > OFF_AXIS);
    along.into_iter().filter(|seen| *seen).count()
}

fn assert_same_view(world: &BddWorld, expected: &CameraView) {
    tabs::eventually("camera of the window", || {
        let now = camera(world);
        let moved = |a: &CameraView, b: &CameraView| {
            let (a, b) = (sight_line(a), sight_line(b));
            a.iter().zip(b).any(|(a, b)| (a - b).abs() > SAME_PLACE_CM)
        };
        if moved(&now, expected) || (now.eye.x - expected.eye.x).abs() > SAME_PLACE_CM {
            return Err(format!("expected {expected:?}, got {now:?}"));
        }
        Ok(())
    });
}

/// The Quick Access bar has a New button too; the button of the ribbon is below the tabs.
fn new_window_button(world: &BddWorld) -> Result<A11yNode, String> {
    let tab = tabs::control(world, "tab", "View")?;
    let below = |node: &&A11yNode| tabs::center(node)[1] > tabs::center(&tab)[1];
    let nodes = tabs::nodes(world);
    let mut new = nodes
        .iter()
        .filter(|node| node.role == "button" && node.name == "New");
    let found = new.find(below).cloned();
    found.ok_or_else(|| "expected the button New below the ribbon tabs".to_owned())
}

#[when("the user chooses New in the View tab's Windows group")]
#[when("I choose New in the View tab's Windows group")]
#[given("the user creates a second window for the part through View New")]
#[given("the user creates a second window for the profile part through View New")]
fn open_second_window(world: &mut BddWorld) {
    tabs::click(world, "tab", "View");
    let new = tabs::eventually("New in the ribbon", || new_window_button(world));
    tabs::click_node(world, &new);
    assert_window_in_front(world, 2);
}

#[given("the second window is active")]
#[then("a second window for the same part becomes active")]
#[then("the part's second window becomes active")]
fn second_window_is_in_front(world: &mut BddWorld) {
    assert_window_in_front(world, 2);
}

#[then("the new window has a numbered document tab")]
#[then("the second window remains open")]
fn second_window_has_its_tab(world: &mut BddWorld) {
    let name = window_name(world, 2);
    let _ = tabs::await_control(world, "tab", &name);
}

#[then("the application title identifies the second window number")]
fn title_has_window_number(world: &mut BddWorld) {
    let name = window_name(world, 2);
    tabs::eventually("application title", || {
        let nodes = tabs::nodes(world);
        let title = nodes.iter().find(|node| node.name.ends_with("Oblikovati"));
        let title = title.map(|node| node.name.clone()).unwrap_or_default();
        let named = title.contains(&name).then_some(());
        named.ok_or_else(|| format!("expected {name:?} in the title, got {title:?}"))
    });
}

#[then("the part's model browser is displayed")]
fn part_browser_is_shown(world: &mut BddWorld) {
    let part = part(world);
    tabs::assert_browser_shows(world, &part);
}

#[then("the original part window is listed with a different window number")]
fn first_window_is_listed(world: &mut BddWorld) {
    let name = window_name(world, 1);
    let _ = tabs::await_control(world, "list item", &name);
}

#[when("the user selects the original part window")]
#[when("I select the original part window")]
fn choose_first_window(world: &mut BddWorld) {
    let name = window_name(world, 1);
    tabs::click(world, "list item", &name);
}

#[when("the user selects the first window from the View tab's Switch menu")]
#[when("I select the first window from the View tab's Switch menu")]
fn choose_first_window_from_switch(world: &mut BddWorld) {
    tabs::click(world, "tab", "View");
    tabs::click(world, "button", "Switch");
    choose_first_window(world);
}

#[then("the original sketch viewport is displayed")]
fn first_window_shows_the_sketch(world: &mut BddWorld) {
    sketches::assert_sketch_environment(world);
    capture_and_verify_vulkan_frame(world, "first-window");
}

#[then("the original numbered document tab is active")]
#[given("the first window is active")]
fn first_window_is_in_front(world: &mut BddWorld) {
    show_window(world, 1);
}

#[given("Home is the first tab and a part's second window is the last tab")]
fn home_is_first_and_second_window_last(world: &mut BddWorld) {
    let last = window_name(world, 2);
    let place = |name: &str| tabs::center(&tabs::await_control(world, "tab", name));
    let (home, last) = (place("Home"), place(&last));
    let others = tabs::nodes(world);
    let strip = others
        .iter()
        .filter(|node| node.role == "tab" && tabs::center(node)[1] == home[1])
        .map(|node| tabs::center(node)[0]);
    let strip: Vec<i16> = strip.collect();
    assert_eq!(strip.iter().min(), Some(&home[0]), "Home is first");
    assert_eq!(strip.iter().max(), Some(&last[0]), "the new window is last");
}

#[given("the first window displays the sketch in an orthogonal view")]
fn first_window_looks_along_an_axis(world: &mut BddWorld) {
    show_window(world, 1);
    turn_view(world, TOP_VIEW_ORIENTATION);
    assert_eq!(axes_in_sight(&camera(world)), 1);
}

#[given("the second window displays the part in an isometric view")]
fn second_window_looks_isometric(world: &mut BddWorld) {
    show_window(world, 2);
    turn_view(world, ISO_TOP_RIGHT_VIEW_ORIENTATION);
    assert_eq!(axes_in_sight(&camera(world)), 3);
}

#[given("the second window is active after switching from Home")]
#[when("the user switches to the second window through Home")]
fn second_window_through_home(world: &mut BddWorld) {
    show_window_through_home(world, 2);
}

#[when("the user switches back to the first window through Home")]
fn first_window_through_home(world: &mut BddWorld) {
    show_window_through_home(world, 1);
}

#[then("the second window displays its isometric view")]
fn second_view_is_isometric(world: &mut BddWorld) {
    assert_eq!(axes_in_sight(&camera(world)), 3);
    capture_and_verify_vulkan_frame(world, "second-window");
}

#[then("the first window displays its orthogonal sketch view")]
fn first_view_is_orthogonal(world: &mut BddWorld) {
    assert_eq!(axes_in_sight(&camera(world)), 1);
    capture_and_verify_vulkan_frame(world, "first-window-again");
}

#[given("the first window has an active sketch editing environment")]
fn first_window_edits_the_sketch(world: &mut BddWorld) {
    show_window(world, 1);
    sketches::assert_sketch_environment(world);
}

/// The view of the first window is the oldest kept camera of the scenario.
#[given("the first window displays an active sketch")]
fn first_window_keeps_its_view(world: &mut BddWorld) {
    first_window_edits_the_sketch(world);
    let view = camera(world);
    world.shell.cameras_before_navigation = vec![view];
    show_window(world, 2);
}

#[when("the user presses Control+F4")]
#[when("I press Control+F4")]
fn press_control_f4(world: &mut BddWorld) {
    ops::press_live_combo(world, "Control", "F4");
}

#[then("the second window closes without a save prompt")]
fn second_window_is_closed(world: &mut BddWorld) {
    let name = window_name(world, 2);
    tabs::await_absent(world, "tab", &name);
    tabs::await_absent(world, "dialog", "Save changes");
}

#[then("the remaining part tab no longer has a window number")]
fn last_window_has_no_number(world: &mut BddWorld) {
    let part = part(world);
    tabs::assert_open(world, &part);
    let name = window_name(world, 1);
    tabs::await_absent(world, "tab", &name);
}

#[when("the user selects the remaining part tab")]
#[when("I select the remaining part tab")]
fn select_last_window(world: &mut BddWorld) {
    let part = part(world);
    tabs::click_tab(world, &part);
}

#[then("the original sketch viewport and model browser are displayed")]
fn sketch_and_browser_are_shown(world: &mut BddWorld) {
    let part = part(world);
    tabs::assert_active(world, &part);
    tabs::assert_browser_shows(world, &part);
    capture_and_verify_vulkan_frame(world, "remaining-window");
}

#[when("the user scrolls to zoom in within the second window")]
#[when("I scroll to zoom in within the second window")]
fn zoom_second_window(world: &mut BddWorld) {
    let before = camera(world);
    world.shell.cameras_before_navigation.push(before);
    let home = tabs::await_control(world, "tab", "Home");
    let [left, top] = tabs::center(&home);
    // Over the model, away from the browser, the view cube, and the tab strip.
    let scrolled = world.scroll_at(left + 420, top - 300, ZOOM_CLICKS);
    scrolled.expect("scroll in the viewport");
}

#[then("its displayed geometry appears enlarged")]
fn second_view_is_enlarged(world: &mut BddWorld) {
    let before = world.shell.cameras_before_navigation.last().cloned();
    let before = distance(&before.expect("the view before the zoom"));
    let now = tabs::eventually("closer camera", || {
        let now = camera(world);
        let closer = distance(&now) < before;
        closer
            .then_some(now)
            .ok_or_else(|| format!("expected a camera closer than {before} cm"))
    });
    world.shell.cameras_before_navigation.push(now);
}

#[then("the first window retains its previous sketch view and scale")]
fn first_view_is_kept(world: &mut BddWorld) {
    assert_window_in_front(world, 1);
    let kept = world.shell.cameras_before_navigation[0].clone();
    assert_same_view(world, &kept);
}

#[when("the user returns to the second window")]
#[when("I return to the second window")]
fn return_to_second_window(world: &mut BddWorld) {
    show_window(world, 2);
}

#[then("the second window retains its zoomed-in view")]
fn second_view_is_kept(world: &mut BddWorld) {
    let kept = world.shell.cameras_before_navigation.last().cloned();
    assert_same_view(world, &kept.expect("the zoomed view"));
}
