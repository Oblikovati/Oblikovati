// SPDX-License-Identifier: GPL-2.0-only
//! Steps of the Construction Plane Editor. A curve that the user types shows which plane is active
//! (#4405).

use crate::{
    steps::{
        advanced_surfacing::{
            audit::saved_planes::create_named_plane,
            nav_pick::construct::height_of_new_curve,
            shared::{click_ui_widget, ensure_part_doc, send_key},
            tool_windows::open_tool,
        },
        expect,
        shell::live_controls::{click, control, eventually},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const EDITOR: &str = "Construction Plane Editor";
const PLANES: [(&str, f64); 2] = [("FirstPlane", 1.0), ("SecondPlane", 2.0)];
const XY_PLANE: &str = "XY Plane";

/// Open the editor, and select the row `name` of its list.
///
/// # Example
/// `open_row(world, "seat datum");`
pub(crate) fn open_row(world: &mut BddWorld, name: &str) {
    open_tool(world, EDITOR);
    click(world, "radio button", name);
}

/// The list of the open editor has the row `name`.
///
/// # Example
/// `assert_listed(world, "seat datum");`
pub(crate) fn assert_listed(world: &BddWorld, name: &str) {
    eventually("the row of the plane", || {
        control(world, "radio button", name)
    });
}

#[given("two construction planes")]
fn given_two_planes(world: &mut BddWorld) {
    for (name, height) in PLANES {
        create_named_plane(world, name, height);
    }
}

#[when("I activate the second plane in the editor")]
fn when_activate_second_plane(world: &mut BddWorld) {
    open_row(world, PLANES[1].0);
    click_ui_widget(world, "Activate");
}

/// A curve at the height 0 of the active plane is at the height of this plane in the document.
#[then("it becomes the active modeling plane")]
fn then_second_plane_is_active(world: &mut BddWorld) {
    let (name, height) = PLANES[1];
    expect::text_shown(world, &[&format!("Active: {name}")]);
    click_ui_widget(world, "OK");
    let drawn = height_of_new_curve(world);
    assert!(
        (drawn - height).abs() < 1e-6, // tol:display
        "a curve in the plane {name:?}: expected the height {height} cm, got {drawn} cm"
    );
}

/// The Delete key on the row of the Model Browser, and the button of the editor.
#[when("I try to delete the default XY plane")]
fn when_try_delete_default_plane(world: &mut BddWorld) {
    ensure_part_doc(world);
    click(world, "tree item", XY_PLANE);
    send_key(world, "Delete");
    expect::status(world, &["protected"]);
    open_row(world, XY_PLANE);
    click_ui_widget(world, "Delete");
}

#[then("it is not deleted and a message explains default planes are protected")]
fn then_default_plane_stays(world: &mut BddWorld) {
    expect::text_shown(world, &["The default planes are protected"]);
    assert_listed(world, XY_PLANE);
    let client = world.client().expect("wire client");
    let planes = client.work_planes().list().expect("workPlanes.list").planes;
    let mut planes = planes.iter().flatten();
    assert!(
        planes.any(|plane| plane.is_origin && plane.name == XY_PLANE),
        "expected {XY_PLANE:?} in the list of planes"
    );
}
