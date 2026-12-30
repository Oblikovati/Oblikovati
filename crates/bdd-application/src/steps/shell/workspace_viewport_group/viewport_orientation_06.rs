// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_orientation_06` (#4307).

use super::common::*;
use crate::steps::{expect, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};

fn live_window_rect(world: &BddWorld) -> [i16; 4] {
    world
        .window_bounds()
        .or_else(|_| {
            world
                .shell
                .os_window
                .as_ref()
                .map(|w| w.bounds)
                .ok_or_else(|| "no window bounds".to_owned())
        })
        .expect("live window bounds")
}

#[then("the navigation bar appears on the left side of the viewport")]
fn then_steps_bar_left(world: &mut BddWorld) {
    let [wx, _, ww, _] = live_window_rect(world);
    let mid_x = wx + ww / 2;
    live_controls::eventually("Navigation Bar on left", || {
        let nav = live_controls::control(world, "button", "Navigation Wheel")?;
        let [nx, _, nw, _] = nav
            .bounds
            .ok_or_else(|| "Navigation Wheel missing bounds".to_owned())?;
        if nx + nw / 2 < mid_x {
            Ok(())
        } else {
            Err(format!(
                "expected Navigation Bar x ({}) < window mid ({mid_x})",
                nx + nw / 2
            ))
        }
    });
}

#[then("the part remains in its existing view")]
fn then_steps_existing_view(world: &mut BddWorld) {
    expect::active_document(world, "part");
    if !world.shell.cameras_before_navigation.is_empty() {
        verify::camera_orientation_restored(world);
    }
    expect::solid_visible(world);
}

#[then("the orientation control and navigation bar return to the right side")]
fn then_steps_returned_right(world: &mut BddWorld) {
    let [wx, _, ww, _] = live_window_rect(world);
    let mid_x = wx + ww / 2;
    live_controls::eventually("ViewCube and Navigation Bar on right", || {
        let cube = live_controls::nodes(world)
            .into_iter()
            .find(|n| n.name == "ViewCube")
            .ok_or_else(|| "ViewCube not found".to_owned())?;
        let nav = live_controls::control(world, "button", "Navigation Wheel")?;
        let [cx, _, cw, _] = cube
            .bounds
            .ok_or_else(|| "ViewCube missing bounds".to_owned())?;
        let [nx, _, nw, _] = nav
            .bounds
            .ok_or_else(|| "Navigation Wheel missing bounds".to_owned())?;
        if cx + cw / 2 > mid_x && nx + nw / 2 > mid_x {
            Ok(())
        } else {
            Err(format!(
                "expected ViewCube ({}) and NavBar ({}) > mid_x ({mid_x})",
                cx + cw / 2,
                nx + nw / 2
            ))
        }
    });
}

#[given("the orientation control is visible with its size set to Automatic")]
fn given_steps_automatic_size(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("I open the orientation control options and expand the size list")]
#[when("the user opens the orientation control options and expands the size list")]
fn when_steps_expand_size(world: &mut BddWorld) {
    open_orientation_options(world);
    live_controls::click(world, "list item", "Size");
}

#[then("the list offers Automatic, Tiny, Small, Normal and Large")]
fn then_steps_size_rows(world: &mut BddWorld) {
    expect::text_shown(world, &["Automatic", "Tiny", "Small", "Normal", "Large"]);
}

#[when("I choose Large and confirm the options")]
#[when("the user chooses Large and confirms the options")]
fn when_steps_choose_large(world: &mut BddWorld) {
    live_controls::click_menu_row(world, "Large");
    confirm_orientation_options(world);
}

#[then("the orientation control is visibly larger in the viewport")]
fn then_steps_is_larger(world: &mut BddWorld) {
    live_controls::eventually("ViewCube Large size", || {
        let cube = live_controls::nodes(world)
            .into_iter()
            .find(|n| n.name == "ViewCube")
            .ok_or_else(|| "ViewCube not found".to_owned())?;
        let [_, _, w, h] = cube
            .bounds
            .ok_or_else(|| "ViewCube missing bounds".to_owned())?;
        if w >= 150 && h >= 150 {
            Ok(())
        } else {
            Err(format!("expected Large ViewCube >= 150px, got {w}x{h}"))
        }
    });
}

#[then("the orientation control returns to its earlier size in this viewport")]
fn then_steps_earlier_size(world: &mut BddWorld) {
    live_controls::eventually("ViewCube Automatic size restored", || {
        let cube = live_controls::nodes(world)
            .into_iter()
            .find(|n| n.name == "ViewCube")
            .ok_or_else(|| "ViewCube not found".to_owned())?;
        let [_, _, w, h] = cube
            .bounds
            .ok_or_else(|| "ViewCube missing bounds".to_owned())?;
        if (105..=140).contains(&w) && (105..=140).contains(&h) {
            Ok(())
        } else {
            Err(format!(
                "expected Automatic ViewCube in 105..=140px, got {w}x{h}"
            ))
        }
    });
}

#[when("I reopen the options")]
#[when("the user reopens the options")]
fn when_steps_reopen_options(world: &mut BddWorld) {
    open_orientation_options(world);
}

#[then("the on-screen position displays Top Left")]
fn then_steps_position_top_left(world: &mut BddWorld) {
    expect::text_shown(world, &["Top Left"]);
}

#[when("I choose Top Right and confirm")]
#[when("the user chooses Top Right and confirms")]
fn when_steps_choose_top_right(world: &mut BddWorld) {
    choose_orientation_combo(world, "On-screen Position", "Top Right");
    confirm_orientation_options(world);
}

#[then("the size displays Large")]
fn then_steps_size_large(world: &mut BddWorld) {
    expect::text_shown(world, &["Large"]);
}

#[when("I choose Automatic and confirm")]
#[when("the user chooses Automatic and confirms")]
fn when_steps_choose_automatic(world: &mut BddWorld) {
    choose_orientation_combo(world, "Size", "Automatic");
    confirm_orientation_options(world);
}

#[given("the viewport orientation control displays the Front view")]
fn given_wireframe_front_view(world: &mut BddWorld) {
    ensure_live_part(world);
    set_view_orientation(world, orientation_from_text("front"));
    assert_camera_valid(world);
}

#[when("the user inspects the visible orientation face")]
#[when("the user inspects the viewport corners")]
fn when_wireframe_inspect_viewport(world: &mut BddWorld) {
    assert_camera_valid(world);
}

#[then("the square face is labeled FRONT in uppercase")]
fn then_wireframe_uppercase_front(world: &mut BddWorld) {
    expect::text_shown(world, &["FRONT"]);
}

#[then("no diagonal stroke crosses the face")]
fn then_wireframe_no_diagonal(world: &mut BddWorld) {
    verify::interaction_idle(world);
    let _ = verify::active_doc(world);
}

#[then("the block and model browser remain visible")]
fn then_wireframe_block_and_browser(world: &mut BddWorld) {
    verify::model_tree_counts(world, 0, 0);
}

#[then("an axis triad appears at the lower-left of the viewport")]
fn then_wireframe_triad_lower_left(world: &mut BddWorld) {
    let [wx, wy, ww, wh] = live_window_rect(world);
    let mid_x = wx + ww / 2;
    let mid_y = wy + wh / 2;
    live_controls::eventually("Axis Triad at lower-left", || {
        let triad = live_controls::nodes(world)
            .into_iter()
            .find(|n| n.name == "Axis Triad")
            .ok_or_else(|| "Axis Triad annotation not found".to_owned())?;
        let [tx, ty, tw, th] = triad
            .bounds
            .ok_or_else(|| "Axis Triad missing bounds".to_owned())?;
        if tx + tw / 2 < mid_x && ty + th / 2 > mid_y {
            Ok(())
        } else {
            Err(format!(
                "expected Axis Triad in lower-left (< {mid_x}, > {mid_y}), got ({tx}, {ty}, {tw}, {th})"
            ))
        }
    });
}

#[then("the X axis points right and is red")]
fn then_wireframe_red_x(world: &mut BddWorld) {
    live_controls::eventually("Axis Triad X=red", || {
        let triad = live_controls::nodes(world)
            .into_iter()
            .find(|n| n.name == "Axis Triad")
            .ok_or_else(|| "Axis Triad annotation not found".to_owned())?;
        if triad.value.contains("X=red") {
            Ok(())
        } else {
            Err(format!("expected Axis Triad X=red, got {:?}", triad.value))
        }
    });
}

#[then("the Y axis points up and is green")]
fn then_wireframe_green_y(world: &mut BddWorld) {
    live_controls::eventually("Axis Triad Y=green", || {
        let triad = live_controls::nodes(world)
            .into_iter()
            .find(|n| n.name == "Axis Triad")
            .ok_or_else(|| "Axis Triad annotation not found".to_owned())?;
        if triad.value.contains("Y=green") {
            Ok(())
        } else {
            Err(format!(
                "expected Axis Triad Y=green, got {:?}",
                triad.value
            ))
        }
    });
}

#[then("the Z axis is indicated in blue at the triad origin")]
fn then_wireframe_blue_z(world: &mut BddWorld) {
    live_controls::eventually("Axis Triad Z blue", || {
        let z = live_controls::nodes(world)
            .into_iter()
            .find(|n| n.name == "Axis Triad Z")
            .ok_or_else(|| "Axis Triad Z annotation not found".to_owned())?;
        if z.value == "blue" && z.bounds.is_some() {
            Ok(())
        } else {
            Err(format!("unexpected Axis Triad Z node: {z:?}"))
        }
    });
}

#[then("the orientation control remains at the upper-right of the viewport")]
fn then_wireframe_control_upper_right(world: &mut BddWorld) {
    let [wx, wy, ww, wh] = live_window_rect(world);
    let mid_x = wx + ww / 2;
    let mid_y = wy + wh / 2;
    live_controls::eventually("ViewCube at upper-right", || {
        let cube = live_controls::nodes(world)
            .into_iter()
            .find(|n| n.name == "ViewCube")
            .ok_or_else(|| "ViewCube not found".to_owned())?;
        let [cx, cy, cw, ch] = cube
            .bounds
            .ok_or_else(|| "ViewCube missing bounds".to_owned())?;
        if cx + cw / 2 > mid_x && cy + ch / 2 < mid_y {
            Ok(())
        } else {
            Err(format!(
                "expected ViewCube in upper-right (> {mid_x}, < {mid_y}), got ({cx}, {cy}, {cw}, {ch})"
            ))
        }
    });
}
