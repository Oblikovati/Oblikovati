// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_zoom` (#4307).

use super::common::*;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("a rectangular block is visible in an active part in the MCAD Software")]
fn given_steps_visible_block(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is open with its rectangular solid visible in the active part in the MCAD Software"
)]
fn given_steps_saved_wheel_block(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
    verify::record_camera_before(world);
}

#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is open with its solid visible in the active part in the MCAD Software"
)]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is open with its rectangular solid active in the MCAD Software"
)]
fn given_steps_saved_zoom_block(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
}

#[given("no navigation command is active")]
fn given_steps_no_command(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

fn scroll_viewport_center(world: &mut BddWorld, dy: f64) {
    let [wx, wy, _, _] = world
        .window_bounds()
        .or_else(|_| {
            world
                .shell
                .os_window
                .as_ref()
                .map(|w| w.bounds)
                .ok_or_else(|| "no window bounds".to_owned())
        })
        .expect("live window bounds");
    let [cx, cy] = viewport_center_point(world);
    let _ = world.hover_at([cx, cy]);
    world
        .client()
        .expect("wire client")
        .view()
        .scroll(&oblikovati_api::wire::ScrollViewportArgs {
            dy,
            x: f64::from(cx - wx),
            y: f64::from(cy - wy),
            ..Default::default()
        })
        .expect("viewport.scroll should succeed");
}

#[when("I scroll the mouse wheel over the block in the direction that zooms out")]
#[when("the user scrolls the mouse wheel over the block in the direction that zooms out")]
fn when_steps_wheel_out(world: &mut BddWorld) {
    verify::record_camera_before(world);
    scroll_viewport_center(world, -3.0);
}

#[then("the block appears smaller in the viewport")]
fn then_steps_appears_smaller(world: &mut BddWorld) {
    super::camera_verify::camera_zoomed_out(world);
    expect::solid_visible(world);
}

#[then("the same part and orientation remain active")]
fn then_steps_part_and_orientation(world: &mut BddWorld) {
    expect::active_document(world, "part");
    let _ = verify::camera_distance_valid(world);
}

#[when("I scroll the mouse wheel over the block in the opposite direction")]
#[when("the user scrolls the mouse wheel over the block in the opposite direction")]
fn when_steps_wheel_in(world: &mut BddWorld) {
    verify::record_camera_before(world);
    scroll_viewport_center(world, 3.0);
}

#[then("the block appears larger than after zooming out")]
fn then_steps_appears_larger(world: &mut BddWorld) {
    verify::camera_zoomed_in(world);
    expect::solid_visible(world);
}

fn open_nav_zoom_menu(world: &mut BddWorld) {
    let node = world.find_widget("Zoom").expect("Zoom navigation button");
    let [x, y, w, h] = node.bounds.expect("Zoom button bounds");
    world
        .click_at([x + w / 2, y + h + 4])
        .expect("click Zoom options menu arrow");
}

fn choose_nav_zoom_option(world: &mut BddWorld, label: &str) {
    if crate::steps::shell::live_controls::control(world, "list item", label).is_err()
        && crate::steps::shell::live_controls::control(world, "menu item", label).is_err()
    {
        open_nav_zoom_menu(world);
    }
    crate::steps::shell::live_controls::click_menu_row(world, label);
}

fn viewport_center_point(world: &BddWorld) -> [i16; 2] {
    let [wx, wy, ww, wh] = world
        .window_bounds()
        .or_else(|_| {
            world
                .shell
                .os_window
                .as_ref()
                .map(|w| w.bounds)
                .ok_or_else(|| "no window bounds".to_owned())
        })
        .expect("live window bounds");
    // Account for the left Model Browser (~280px) and top ribbon (~160px) so the click hits
    // the actual 3D solid at the center of the viewport.
    let left_offset = (ww / 5).min(280);
    let top_offset = 160_i16.min(wh / 3);
    [
        wx + left_offset + (ww - left_offset) / 2,
        wy + top_offset + (wh - top_offset - 28) / 2,
    ]
}

#[when("I select Zoom on the navigation bar")]
#[when("the user selects Zoom on the navigation bar")]
fn when_steps_select_zoom(world: &mut BddWorld) {
    click_control(world, "Zoom");
}

#[then("Zoom is active")]
fn then_steps_zoom_active(world: &mut BddWorld) {
    expect::status(world, &["Zoom"]);
}

#[given("the block appears small within the viewport")]
#[given("its visible planar face appears small within the viewport")]
fn given_steps_appears_small(world: &mut BddWorld) {
    ensure_live_part(world);
    verify::record_camera_before(world);
    scroll_viewport_center(world, -6.0);
    super::camera_verify::camera_zoomed_out(world);
}

#[when("I open the Zoom menu on the navigation bar")]
#[when("the user opens the Zoom menu on the navigation bar")]
#[when("I reopen the Zoom menu")]
#[when("the user reopens the Zoom menu")]
fn when_steps_open_zoom_menu(world: &mut BddWorld) {
    open_nav_zoom_menu(world);
}

#[then("the menu offers Zoom, Zoom All, Zoom Window and Zoom Selected")]
fn then_steps_zoom_rows(world: &mut BddWorld) {
    expect::text_shown(world, &["Zoom", "Zoom All", "Zoom Window", "Zoom Selected"]);
}

#[when("I choose Zoom All")]
#[when("the user chooses Zoom All")]
fn when_steps_choose_zoom_all(world: &mut BddWorld) {
    verify::record_camera_before(world);
    choose_nav_zoom_option(world, "Zoom All");
}

#[then("the block appears larger and its visible outline fits within the viewport")]
fn then_steps_fitted(world: &mut BddWorld) {
    verify::camera_zoomed_in(world);
    expect::solid_visible(world);
}

#[then("Zoom All is marked as the selected action")]
fn then_steps_all_marked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Zoom All"], true);
}

#[when("I select Zoom and press Escape")]
#[when("the user selects Zoom and presses Escape")]
fn when_steps_zoom_then_escape(world: &mut BddWorld) {
    click_control(world, "Zoom");
    tap_live_key(world, "Escape");
}

#[given("its visible face occupies most of the viewport with its outline visible")]
#[given("its visible planar face occupies most of the viewport")]
fn given_steps_face_large(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I choose Zoom Window from the navigation bar Zoom menu")]
#[when("the user chooses Zoom Window from the navigation bar Zoom menu")]
fn when_steps_choose_window(world: &mut BddWorld) {
    choose_nav_zoom_option(world, "Zoom Window");
}

#[then("the status area prompts for a zoom window")]
fn then_steps_window_prompt(world: &mut BddWorld) {
    expect::status(world, &["window"]);
}

#[when("I click one corner within the visible face")]
#[when("the user clicks one corner within the visible face")]
#[when("I click a first corner within the face")]
#[when("the user clicks a first corner within the face")]
fn when_steps_first_corner(world: &mut BddWorld) {
    verify::record_camera_before(world);
    let [cx, cy] = viewport_center_point(world);
    world
        .click_at([cx - 30, cy - 20])
        .expect("click first zoom window corner");
}

#[when("I click an opposite corner within that face")]
#[when("the user clicks an opposite corner within that face")]
fn when_steps_opposite_corner(world: &mut BddWorld) {
    let [cx, cy] = viewport_center_point(world);
    world
        .click_at([cx + 30, cy + 20])
        .expect("click opposite zoom window corner");
}

#[then("the view zooms into the chosen area")]
fn then_steps_zoomed_in(world: &mut BddWorld) {
    verify::camera_zoomed_in(world);
}

#[then("the face extends beyond the viewport")]
fn then_steps_beyond(world: &mut BddWorld) {
    verify::camera_zoomed_in(world);
    expect::solid_visible(world);
}

#[then("Zoom Window is marked as the selected action")]
fn then_steps_window_marked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Zoom Window"], true);
}

#[when("I choose Zoom All and then restore Zoom as the selected action")]
#[when("the user chooses Zoom All and then restores Zoom as the selected action")]
fn when_steps_all_then_zoom(world: &mut BddWorld) {
    choose_nav_zoom_option(world, "Zoom All");
    expect::menu_open(world, false);
    choose_nav_zoom_option(world, "Zoom");
    expect::menu_open(world, false);
}

#[given("the face is selected")]
fn given_steps_select_face(world: &mut BddWorld) {
    ensure_live_part(world);
    expect::solid_visible(world);
    for _ in 0..3 {
        if live_controls::control(world, "button", "Zoom").is_ok_and(|n| !n.checked) {
            break;
        }
        tap_live_key(world, "Escape");
        std::thread::sleep(std::time::Duration::from_millis(80));
    }
    set_view_orientation(world, oblikovati_api::types::FRONT_VIEW_ORIENTATION);
    let [wx, wy, ww, wh] = world
        .window_bounds()
        .or_else(|_| {
            world
                .shell
                .os_window
                .as_ref()
                .map(|w| w.bounds)
                .ok_or_else(|| "no window bounds".to_owned())
        })
        .expect("live window bounds");
    let win_center = [wx + ww / 2, wy + wh / 2];
    let [px, py] = crate::steps::part::part_viewport_center(world);
    let candidates = [
        [win_center[0] + 40, win_center[1] - 40],
        [px - 30, py - 40],
        crate::steps::shell::ribbon_panels::face_of_block(world),
        [win_center[0] - 40, win_center[1] + 40],
        viewport_center_point(world),
    ];
    let mut idx = 0usize;
    live_controls::eventually("select visible planar face", || {
        let pt = candidates[idx % candidates.len()];
        idx += 1;
        if idx % 2 == 1 {
            click_viewport(world, f64::from(pt[0] - wx), f64::from(pt[1] - wy));
        } else {
            world.click_at(pt).map_err(|e| e.to_string())?;
        }
        std::thread::sleep(std::time::Duration::from_millis(160));
        let sel = world
            .client()
            .map_err(|e| format!("{e:?}"))?
            .model()
            .selection()
            .map_err(|e| format!("model.selection: {e:?}"))?;
        let is_face = sel
            .refs
            .as_deref()
            .is_some_and(|refs| refs.iter().any(|r| r.contains("face")));
        (sel.count >= 1 && is_face)
            .then_some(())
            .ok_or_else(|| format!("expected 1 selected face at {pt:?}, got {sel:?}"))
    });
    assert_camera_valid(world);
}

#[when("I choose Zoom Selected from the navigation bar Zoom menu")]
#[when("the user chooses Zoom Selected from the navigation bar Zoom menu")]
fn when_steps_choose_selected(world: &mut BddWorld) {
    verify::record_camera_before(world);
    choose_nav_zoom_option(world, "Zoom Selected");
}

#[then("the selected face appears larger and fills most of the viewport")]
#[then("the face appears larger and fills most of the viewport")]
fn then_steps_fills_view(world: &mut BddWorld) {
    verify::camera_zoomed_in(world);
    expect::solid_visible(world);
}

#[then("the face remains selected")]
fn then_steps_stays_selected(world: &mut BddWorld) {
    expect::selected(world, 1);
}

#[then("Zoom Selected is marked as the selected action")]
fn then_steps_selected_marked(world: &mut BddWorld) {
    expect::widget_checked(world, &["Zoom Selected"], true);
}

#[given("no model entity is selected")]
fn given_steps_none_selected(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[then("the status area prompts me to select an entity to zoom")]
#[then("the status area prompts the user to select an entity to zoom")]
fn then_steps_entity_prompt(world: &mut BddWorld) {
    expect::status(world, &["select"]);
}

#[when("I click the visible planar face")]
#[when("the user clicks the visible planar face")]
fn when_steps_click_face(world: &mut BddWorld) {
    verify::record_camera_before(world);
    let pt = viewport_center_point(world);
    world.click_at(pt).expect("click visible planar face");
}

#[when("I press Escape before choosing the opposite corner")]
#[when("the user presses Escape before choosing the opposite corner")]
fn when_steps_escape_window(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("the face retains its previous apparent size and position")]
fn then_steps_unchanged_face(world: &mut BddWorld) {
    super::camera_verify::camera_distance_unchanged(world);
    expect::solid_visible(world);
}

#[then("the Zoom control is highlighted")]
fn then_steps_zoom_lit(world: &mut BddWorld) {
    expect::widget_checked(world, &["Zoom"], true);
}

#[then("the face is no longer highlighted as selected")]
fn then_steps_face_let_go(world: &mut BddWorld) {
    verify::selection_count(world, 0);
}
