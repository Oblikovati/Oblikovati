// SPDX-License-Identifier: GPL-2.0-only
//! The Extrude panel, used with the mouse and the keyboard (#4424).

use crate::{
    steps::{
        expect,
        part::{
            panel,
            patterns_work_group::ops::{PlanarFace, model_tree, planar_faces},
            preview_view,
            shared::open_part_fixture,
        },
    },
    world::BddWorld,
};
use std::f64::consts::PI;

pub(super) const COMMAND: &str = "Create.Extrude";
pub(super) const TITLE: &str = "Extrude";
pub(super) const FIRST: &str = "Extrusion1";
pub(super) const SECOND: &str = "Extrusion2";
pub(super) const DIRECTION: &str = "Direction";
pub(super) const TAPER: &str = "Taper A";
/// The rectangle of 40 x 30 mm, 8 mm deep (cm³).
pub(super) const BLOCK_CM3: f64 = 4.0 * 3.0 * 0.8;
/// The circle with a diameter of 3 mm, 8 mm deep (cm³).
pub(super) const PIN_CM3: f64 = PI * 0.15 * 0.15 * 0.8;
/// A height (cm) that differs by less than this value is the same height.
const HEIGHT_CM: f64 = 1.0e-6; // tol:metric

/// Open Extrude and click the row of the profile sketch in the browser.
pub(super) fn open_with_profile(world: &mut BddWorld) {
    open_with_sketch(world, "Sketch1");
}

/// Open Extrude with the only profile of the sketch that has this name.
pub(super) fn open_with_sketch(world: &mut BddWorld, sketch: &str) {
    panel::open(world, COMMAND, TITLE);
    panel::make_empty(world, "Profiles");
    panel::pick_row(world, "Profiles", sketch);
    expect::field_value(world, "Profiles", "1");
}

/// The name of the last feature of the part.
pub(super) fn newest_feature(world: &BddWorld) -> String {
    let features = model_tree(world).features.unwrap_or_default();
    features.last().expect("a feature in the part").name.clone()
}

/// The volume (cm³) over a rectangle when each side leans out by `degrees` over the depth.
pub(super) fn frustum_cm3([a, b]: [f64; 2], depth: f64, degrees: f64) -> f64 {
    let lean = degrees.to_radians().tan();
    let sides = lean * (a + b) * depth.powi(2);
    a * b * depth + sides + 4.0 / 3.0 * lean.powi(2) * depth.powi(3)
}

/// Open the part with a rectangle of 12 x 5 mm, and select this profile.
pub(super) fn open_rectangle(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/revolve/revolve-profile.opd");
    open_with_profile(world);
}

/// Open the block with a circle on its top face, and select this profile.
pub(super) fn open_circle_on_block(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/extrusion/extrusion-base-circle.opd");
    expect::solid_count(world, 1);
    open_with_profile(world);
}

pub(super) fn accept(world: &mut BddWorld, feature: &str) {
    panel::accept(world, TITLE);
    panel::healthy(world, feature);
}

pub(super) fn reopen(world: &mut BddWorld, feature: &str) {
    panel::reopen(world, feature, TITLE);
}

/// Open the feature with the context menu of its browser row.
pub(super) fn edit_from_menu(world: &mut BddWorld, feature: &str) {
    let row = panel::feature_row(world, feature);
    world.right_click_at(row).expect("right-click the row");
    panel::press(world, "Edit Feature", "list item");
}

pub(super) fn change_boolean(world: &mut BddWorld, operation: &str) {
    panel::press(world, operation, "radio button");
    expect::radio_chosen(world, operation);
}

/// Keep the preview that the view shows now, to compare it in a later step.
pub(super) fn keep_preview(world: &mut BddWorld) {
    world.part.last_preview = Some(preview_view::shown(world).numbers());
}

/// The view shows a preview that is not the kept one.
pub(super) fn preview_changed(world: &mut BddWorld) {
    let before = world.part.last_preview.expect("the preview before");
    preview_view::wait_until(world, "a preview at another place", |now| {
        now.pixels >= preview_view::FACE_PIXELS && now.numbers() != before
    });
}

/// One solid body with this volume.
pub(super) fn one_solid(world: &BddWorld, volume_cm3: f64) {
    expect::solid_count(world, 1);
    panel::volume_near(world, volume_cm3);
}

/// The first body has two faces that are normal to Z at these heights (cm).
pub(super) fn ends_at(world: &BddWorld, low: f64, high: f64) {
    body_ends_at(world, 0, low, high);
}

/// The body has two faces that are normal to Z at these heights (cm).
pub(super) fn body_ends_at(world: &BddWorld, body: usize, low: f64, high: f64) {
    let height = |face: &PlanarFace| face.offset * face.normal[2];
    let faces = planar_faces(world, body);
    let level = faces.iter().filter(|face| face.normal[2].abs() > 0.5);
    let heights: Vec<f64> = level.map(height).collect();
    let has = |wanted: f64| heights.iter().any(|h| (h - wanted).abs() < HEIGHT_CM);
    assert!(
        has(low) && has(high),
        "ends: expected {low} cm and {high} cm, got {heights:?}"
    );
}

/// Undo and redo the last transaction; `check` looks at the part after the undo.
pub(super) fn undo_and_redo(world: &BddWorld, check: impl Fn(&BddWorld)) {
    let client = world.client().expect("wire client");
    client.transactions().undo().expect("transactions.undo");
    check(world);
    client.transactions().redo().expect("transactions.redo");
}
