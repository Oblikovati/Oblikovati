// SPDX-License-Identifier: GPL-2.0-only
//! What the Loft steps do in the panel and in the view (#4432).
//!
//! The parts of `fixtures/cad/loft` have a circle of 10 mm on the XY plane and a circle of 5 mm on
//! a parallel plane, and some have a line between the two centers.

use crate::{
    steps::{
        expect,
        part::{panel, patterns_work_group::ops::face_keys, preview_view, solid_pick},
    },
    world::BddWorld,
};

pub(super) const TITLE: &str = "Loft";
pub(super) const SOLID: &str = "Loft1";
pub(super) const SURFACE: &str = "LoftSrf1";
pub(super) const SECTIONS: &str = "Sections";
pub(super) const PATH: &str = "Path Mode";
pub(super) const LINE: &str = "Center Line";
pub(super) const WITH_RAILS: &str = "With Rails";
pub(super) const WITH_LINE: &str = "With Center Line";
pub(super) const WITH_PLACED: &str = "With Placed Sections";
/// The fields of a section between the two circles.
pub(super) const PLACED_FIELDS: [&str; 2] = ["Section Position (0 to 1)", "Section Area Factor"];
pub(super) const START: &str = "First Section (Surface)";
pub(super) const ANGLE: &str = "Takeoff Angle";
pub(super) const WEIGHT: &str = "Takeoff Weight";
const BOTH: &str = "2 (min 2)";
/// The radii of the two circles (cm).
const RADII: [f64; 2] = [1.0, 0.5];
/// A click selects a profile inside its edge. This is near the edge at 45 degrees, away from the
/// center point and above the horizontal work plane, which is in front of the lower half.
const PICK_SHARE: f64 = 0.85 * std::f64::consts::FRAC_1_SQRT_2;

/// The names of the sketches in the part, each of which must be visible.
pub(super) fn sketches_visible(world: &BddWorld, names: &[&str]) {
    let client = world.client().expect("wire client");
    let listed = client.sketch().list().expect("sketch.list");
    let sketches = listed.sketches.unwrap_or_default();
    for name in names {
        let found = sketches.iter().find(|sketch| sketch.name == *name);
        let sketch = found.unwrap_or_else(|| panic!("sketch {name:?}: expected in the part"));
        assert!(sketch.visible, "sketch {name:?}: expected in view");
    }
}

/// Click the two circles in the view, the large one first.
pub(super) fn pick_circles(world: &mut BddWorld, distance_cm: f64) {
    panel::press(world, SECTIONS, "button");
    for (count, (radius, height)) in (1..).zip(RADII.into_iter().zip([0.0, distance_cm])) {
        let side = radius * PICK_SHARE;
        solid_pick::click_space(world, [side, side, height]);
        panel::field_holds(world, SECTIONS, &format!("{count} (min 2)"));
    }
}

/// Click the center point of the large circle, then a place on the circle.
pub(super) fn pick_center_and_circle(world: &mut BddWorld) {
    panel::press(world, SECTIONS, "button");
    solid_pick::click_space(world, [0.0; 3]);
    panel::field_holds(world, SECTIONS, "1 (min 2)");
    solid_pick::click_space(world, [RADII[0], 0.0, 0.0]);
}

/// Open the panel and select the two circles.
pub(super) fn open_with_circles(world: &mut BddWorld, distance_cm: f64) {
    panel::open(world, "Create.Loft", TITLE);
    pick_circles(world, distance_cm);
}

pub(super) fn has_both_sections(world: &mut BddWorld) {
    panel::field_holds(world, SECTIONS, BOTH);
}

/// Use the line of Sketch3 as the center line.
pub(super) fn pick_line(world: &mut BddWorld) {
    panel::pick_row(world, LINE, "Sketch3");
    panel::field_holds(world, LINE, "1/1");
}

pub(super) fn create_solid(world: &mut BddWorld) {
    open_with_circles(world, 3.0);
    panel::accept(world, TITLE);
    panel::healthy(world, SOLID);
}

pub(super) fn create_surface(world: &mut BddWorld) {
    open_with_circles(world, 3.0);
    panel::choose(world, "Output", "Surface");
    panel::accept(world, TITLE);
    panel::healthy(world, SURFACE);
}

/// Set the angle condition of the first section, with this weight, and accept the surface.
pub(super) fn set_weight(world: &mut BddWorld, weight: &str) {
    panel::reopen(world, SURFACE, TITLE);
    panel::choose(world, START, "Angle");
    panel::enter(world, WEIGHT, weight);
    accept_surface(world);
}

pub(super) fn accept_surface(world: &mut BddWorld) {
    panel::accept(world, TITLE);
    panel::healthy(world, SURFACE);
}

/// The area of the wall of the surface (cm2): a different takeoff changes it.
pub(super) fn wall_area(world: &BddWorld) -> f64 {
    let keys = face_keys(world, 0);
    let areas = keys.iter().map(|key| solid_pick::face_area(world, 0, key));
    areas.sum()
}

/// The volume of a cone frustum with the radii of the two circles.
pub(super) fn is_frustum(world: &BddWorld, distance_cm: f64) {
    let [large, small] = RADII;
    let sum = large * large + large * small + small * small;
    panel::volume_near(world, std::f64::consts::PI * distance_cm / 3.0 * sum);
}

pub(super) fn ready(world: &mut BddWorld) {
    expect::widget_enabled(world, &["OK"], true);
    preview_view::shown_on_a_side(world);
}
