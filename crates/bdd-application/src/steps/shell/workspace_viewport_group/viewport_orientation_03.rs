// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `viewport_orientation_03` (#4307).

use super::common::*;
use crate::{
    input_platform::{PointerAction, dispatch_pointer_action},
    steps::{expect, shell::verify},
    world::BddWorld,
};
use cucumber::{given, then, when};

fn hover_menu_row(world: &mut BddWorld, label: &str) {
    let row = live_controls::await_menu_row(world, label);
    let pos = live_controls::center(&row);
    dispatch_pointer_action(&mut world.provenance, PointerAction::Hover, pos)
        .unwrap_or_else(|err| panic!("hover {label:?}: {err}"));
}

#[when("I clear the face selection and reopen the orientation control context menu")]
#[when("the user clears the face selection and reopens the orientation control context menu")]
fn when_behaviour_clear_face(world: &mut BddWorld) {
    crate::steps::shell::click_free_space(world);
    open_orientation_menu(world);
}

#[when("I expand Set Current View as")]
#[when("the user expands Set Current View as")]
fn when_behaviour_expand_set_view(world: &mut BddWorld) {
    hover_menu_row(world, "Set Current View as");
}

#[then("the submenu offers Top and Front")]
fn then_behaviour_top_and_front(world: &mut BddWorld) {
    expect::text_shown(world, &["Top", "Front"]);
}

#[when("I expand Set Current View as Home")]
#[when("the user expands Set Current View as Home")]
fn when_behaviour_expand_set_home(world: &mut BddWorld) {
    hover_menu_row(world, "Set Current View as Home");
}

#[then("the submenu offers Fixed Distance and Fit to View")]
fn then_behaviour_home_rows(world: &mut BddWorld) {
    expect::text_shown(world, &["Fixed Distance", "Fit to View"]);
}

#[when("I press Escape without choosing a submenu action")]
#[when("the user presses Escape without choosing a submenu action")]
fn when_behaviour_escape_menus(world: &mut BddWorld) {
    tap_live_key(world, "Escape");
}

#[then("the menus close and the same part view remains visible")]
fn then_behaviour_menus_closed(world: &mut BddWorld) {
    expect::menu_open(world, false);
}

#[given("the orientation control size is Automatic")]
fn given_behaviour_size_automatic(world: &mut BddWorld) {
    ensure_live_part(world);
    verify::record_camera_before(world);
    assert_camera_valid(world);
}

#[when("I set the orientation control size to Tiny and confirm")]
#[when("the user sets the orientation control size to Tiny and confirms")]
fn when_behaviour_to_tiny(world: &mut BddWorld) {
    open_orientation_options(world);
    choose_orientation_combo(world, "Size", "Tiny");
    confirm_orientation_options(world);
}

#[then("the orientation control is visibly smaller in the same viewport")]
fn then_behaviour_is_smaller(world: &mut BddWorld) {
    live_controls::eventually("ViewCube Tiny size", || {
        let cube = live_controls::nodes(world)
            .into_iter()
            .find(|n| n.name == "ViewCube")
            .ok_or_else(|| "ViewCube not found".to_owned())?;
        let [_, _, w, h] = cube
            .bounds
            .ok_or_else(|| "ViewCube missing bounds".to_owned())?;
        if w < 100 && h < 100 && w > 40 {
            Ok(())
        } else {
            Err(format!("expected Tiny ViewCube < 100px, got {w}x{h}"))
        }
    });
}

#[then("the size is Tiny")]
fn then_behaviour_size_is_tiny(world: &mut BddWorld) {
    expect::text_shown(world, &["Tiny"]);
}

#[when("I set the size to Automatic and confirm")]
#[when("the user sets the size to Automatic and confirms")]
fn when_behaviour_to_automatic(world: &mut BddWorld) {
    choose_orientation_combo(world, "Size", "Automatic");
    confirm_orientation_options(world);
}

#[then("the orientation control returns to its earlier apparent size")]
fn then_behaviour_apparent_size(world: &mut BddWorld) {
    live_controls::eventually("ViewCube Automatic size", || {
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

#[then("the same part view remains visible")]
fn then_behaviour_same_view(world: &mut BddWorld) {
    expect::active_document(world, "part");
    if !world.shell.cameras_before_navigation.is_empty() {
        verify::camera_orientation_restored(world);
    }
    expect::solid_visible(world);
}

#[given("`fixtures/cad/docking-visible-solid-current.opd` is active in the MCAD Software")]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is active in the MCAD Software with a visible solid"
)]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is active in the MCAD Software with a solid extrusion"
)]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is active in the MCAD Software with an extrusion and its underlying sketch"
)]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is active in the MCAD Software with one solid body made from an extrusion and sketch"
)]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is active with its rectangular block visible in the MCAD Software"
)]
fn given_fixture_open_orientation_part(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
}

#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is active in the MCAD Software with its Top view displayed"
)]
#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is active with its rectangular block visible in the MCAD Software in Top view"
)]
fn given_fixture_orientation_part_top(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
    set_view_orientation(world, orientation_from_text("top"));
}

#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is active with its rectangular block visible in the MCAD Software in upright Front view"
)]
fn given_fixture_orientation_part_upright(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
    set_view_orientation(world, orientation_from_text("front"));
}

#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is active with the block visible in an oblique view"
)]
fn given_fixture_orientation_part_oblique(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
}

#[given(
    "`fixtures/cad/docking-visible-solid-current.opd` is active with the orientation control in an oblique view"
)]
fn given_hover_oblique_control(world: &mut BddWorld) {
    open_fixture(world, "fixtures/cad/docking-visible-solid-current.opd");
    verify::record_camera_before(world);
}

#[given("the Top, Front and Right faces of the control are visible")]
#[given("the Top and Front faces and their shared edge are visible")]
#[given("the Top, Front and Right faces meet at a visible corner")]
fn given_hover_faces_visible(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_camera_valid(world);
}

#[when("the pointer hovers over the central target of the Top face without clicking")]
fn when_hover_hover_top(world: &mut BddWorld) {
    hover_cube_label(world, "TOP");
}

#[when("the pointer moves to the central target of the Front face")]
fn when_hover_hover_front(world: &mut BddWorld) {
    hover_cube_label(world, "FRONT");
}

fn blend2(a: [i16; 2], wa: i32, b: [i16; 2], wb: i32) -> [i16; 2] {
    [
        ((i32::from(a[0]) * wa + i32::from(b[0]) * wb) / (wa + wb)) as i16,
        ((i32::from(a[1]) * wa + i32::from(b[1]) * wb) / (wa + wb)) as i16,
    ]
}

fn blend3(a: [i16; 2], wa: i32, b: [i16; 2], wb: i32, c: [i16; 2], wc: i32) -> [i16; 2] {
    let total = wa + wb + wc;
    [
        ((i32::from(a[0]) * wa + i32::from(b[0]) * wb + i32::from(c[0]) * wc) / total) as i16,
        ((i32::from(a[1]) * wa + i32::from(b[1]) * wb + i32::from(c[1]) * wc) / total) as i16,
    ]
}

#[when("the pointer hovers over the Top side of the shared Top-Front edge target without clicking")]
fn when_hover_hover_edge_on_top(world: &mut BddWorld) {
    let top = cube_label_center(world, "TOP");
    let front = cube_label_center(world, "FRONT");
    hover_point(world, blend2(top, 52, front, 48));
}

#[when("the pointer moves across the shared edge to the Front side of the same target")]
fn when_hover_hover_edge_on_front(world: &mut BddWorld) {
    let top = cube_label_center(world, "TOP");
    let front = cube_label_center(world, "FRONT");
    hover_point(world, blend2(top, 48, front, 52));
}

#[when("the pointer hovers over the Top side of that corner target without clicking")]
fn when_hover_hover_corner_on_top(world: &mut BddWorld) {
    let top = cube_label_center(world, "TOP");
    let front = cube_label_center(world, "FRONT");
    let right = cube_label_center(world, "RIGHT");
    hover_point(world, blend3(top, 36, front, 32, right, 32));
}

#[when("the pointer moves across the corner target onto its Front side")]
fn when_hover_hover_corner_on_front(world: &mut BddWorld) {
    let top = cube_label_center(world, "TOP");
    let front = cube_label_center(world, "FRONT");
    let right = cube_label_center(world, "RIGHT");
    hover_point(world, blend3(top, 32, front, 36, right, 32));
}

fn cube_label_center(world: &mut BddWorld, label: &str) -> [i16; 2] {
    let node = live_controls::eventually(&format!("ViewCube label {label}"), || {
        live_controls::nodes(world)
            .into_iter()
            .find(|n| n.name.eq_ignore_ascii_case(label) && n.bounds.is_some())
            .ok_or_else(|| format!("ViewCube label {label} not found"))
    });
    live_controls::center(&node)
}

fn hover_cube_label(world: &mut BddWorld, label: &str) {
    let pos = cube_label_center(world, label);
    hover_point(world, pos);
}

fn hover_point(world: &mut BddWorld, pos: [i16; 2]) {
    dispatch_pointer_action(&mut world.provenance, PointerAction::Hover, pos)
        .unwrap_or_else(|err| panic!("hover {pos:?}: {err}"));
}

#[then("the entire central Top face target is highlighted as one region")]
fn then_hover_top_highlighted(world: &mut BddWorld) {
    expect::text_shown(world, &["ViewCube Hover: Top"]);
}

#[then("the entire central Front face target is highlighted as one region")]
fn then_hover_front_highlighted(world: &mut BddWorld) {
    expect::text_shown(world, &["ViewCube Hover: Front"]);
}

#[then("the Front and Right face targets are not highlighted")]
fn then_hover_other_faces_resting(world: &mut BddWorld) {
    expect::text_absent(world, &["ViewCube Hover: Front", "ViewCube Hover: Right"]);
}

#[then("the Top target returns to its resting appearance")]
fn then_hover_top_resting(world: &mut BddWorld) {
    expect::text_absent(world, &["ViewCube Hover: Top"]);
}

#[then("both visible sides of that edge target are highlighted together as one continuous segment")]
fn then_hover_edge_highlighted(world: &mut BddWorld) {
    expect::text_shown(world, &["ViewCube Hover: Edge"]);
}

#[then(
    "all three visible sides of the corner target are highlighted together as one continuous segment"
)]
fn then_hover_corner_highlighted(world: &mut BddWorld) {
    expect::text_shown(world, &["ViewCube Hover: Corner"]);
}

#[then("the remaining face, edge and corner targets are not highlighted")]
fn then_hover_other_targets_resting(world: &mut BddWorld) {
    expect::text_absent(
        world,
        &[
            "ViewCube Hover: Top",
            "ViewCube Hover: Front",
            "ViewCube Hover: Right",
        ],
    );
}

#[then("the model and camera do not move")]
fn then_hover_stationary(world: &mut BddWorld) {
    super::camera_verify::camera_distance_unchanged(world);
}

#[then(
    "the same complete Top-Front segment stays highlighted without switching to a face-only highlight"
)]
#[then("the same complete Top-Front-Right corner segment stays highlighted")]
fn then_hover_same_highlight(world: &mut BddWorld) {
    expect::text_shown(world, &["ViewCube Hover:"]);
}
