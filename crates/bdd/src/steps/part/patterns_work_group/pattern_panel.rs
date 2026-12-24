// SPDX-License-Identifier: GPL-2.0-only
//! The panel of a rectangular or a circular pattern, used with the mouse and the keyboard, and the
//! raised discs that the pattern makes (#4432).

use super::ops::{PlanarFace, body_volume_cm3, planar_faces};
use crate::{
    steps::{
        expect,
        part::{panel, preview_view, shared::execute_part_command, solid_pick},
    },
    world::BddWorld,
};

pub(super) const SOURCES: &str = "Features / Solid";
/// The number of selected items that a field with one or more items shows.
const ONE_ITEM: &str = "1 (min 1)";
/// A place in a mesh is not more exact than its chords.
const PLACE_CM: f64 = 0.01; // tol:pick

/// One kind of pattern: its command, and the title of its panel.
pub(super) struct PatternPanel {
    pub(super) command: &'static str,
    pub(super) title: &'static str,
}

impl PatternPanel {
    /// Open the panel and click the source feature in the browser.
    pub(super) fn open_on(&self, world: &mut BddWorld, source: &str) {
        world.part.last_volume_cm3 = Some(body_volume_cm3(world, 0));
        panel::open(world, self.command, self.title);
        panel::pick_row(world, SOURCES, source);
        one_source(world);
    }

    /// Open the panel without a selection.
    pub(super) fn open_empty(&self, world: &mut BddWorld) {
        execute_part_command(world, self.command);
        expect::widget_enabled(world, &["OK"], false);
    }

    /// Click OK and open the panel of the new or changed pattern again.
    pub(super) fn accept_and_reopen(&self, world: &mut BddWorld, feature: &str) {
        panel::accept(world, self.title);
        panel::healthy(world, feature);
        panel::reopen(world, feature, self.title);
    }
}

pub(super) fn one_source(world: &mut BddWorld) {
    expect::field_value(world, SOURCES, ONE_ITEM);
}

/// The view shows the occurrences that OK would make.
pub(super) fn previewed(world: &mut BddWorld) {
    preview_view::shown(world);
    expect::widget_enabled(world, &["OK"], true);
}

/// The flat ends of the raised cylinders on the first body.
pub(super) fn raised_discs(world: &BddWorld) -> Vec<PlanarFace> {
    let mut faces = planar_faces(world, 0);
    faces.retain(|face| face.loop_edges == [1]);
    faces
}

/// The pattern is in the browser without a fault, and the body has this number of raised discs.
pub(super) fn made_discs(world: &BddWorld, feature: &str, count: usize) {
    panel::healthy(world, feature);
    let discs = raised_discs(world);
    assert_eq!(discs.len(), count, "raised discs {discs:?}");
    let before = world.part.last_volume_cm3.expect("the volume before");
    let after = body_volume_cm3(world, 0);
    assert!(
        after > before,
        "volume {after} cm³: expected more than {before}"
    );
}

/// The two raised discs are this distance apart along the Y axis, on the same plane.
pub(super) fn discs_apart_along_y(world: &BddWorld, distance_cm: f64) {
    let discs = raised_discs(world);
    let [first, second] = discs.as_slice() else {
        panic!("raised discs {discs:?}: expected two");
    };
    let place = |disc: &PlanarFace| solid_pick::face_middle(world, 0, &disc.key);
    let (a, b) = (place(first), place(second));
    let apart: [f64; 3] = std::array::from_fn(|i| (a[i] - b[i]).abs());
    let is_right = |(now, wanted): (f64, f64)| (now - wanted).abs() < PLACE_CM;
    let wanted = [0.0, distance_cm, 0.0];
    assert!(
        apart.into_iter().zip(wanted).all(is_right),
        "discs {apart:?} cm apart: expected {wanted:?}"
    );
}
