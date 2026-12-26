// SPDX-License-Identifier: GPL-2.0-only
//! The panel of a rectangular or a circular pattern, used with the mouse and the keyboard, and the
//! raised discs that the pattern makes (#4432).

use super::ops::{PlanarFace, body_volume_cm3, planar_faces};
use crate::{
    A11yNode,
    steps::{
        expect,
        part::{panel, preview_view, shared::execute_part_command, solid_pick},
    },
    world::BddWorld,
};

pub(super) const SOURCES: &str = "Features / Solid";
const MEMBERS: &str = "Select Members";
pub(super) const METHOD: &str = "Creation Method";
pub(super) const OCCURRENCE_BASE: &str = "Occurrence Base";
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
        // The click that gives the keyboard to a new window can select a feature before this.
        panel::make_empty(world, SOURCES);
        panel::pick_row(world, SOURCES, source);
        one_source(world);
    }

    /// Open the panel without a selection.
    pub(super) fn open_empty(&self, world: &mut BddWorld) {
        execute_part_command(world, self.command);
        expect::widget_enabled(world, &["OK"], false);
    }

    /// OK keeps the panel open, and the panel tells that the edit of this pattern failed.
    pub(super) fn edit_failed(&self, world: &mut BddWorld) {
        panel::refused(world, self.title);
        let report = format!("Edit {} failed", self.title.to_lowercase());
        expect::text_shown(world, &[&report]);
    }

    /// Click OK and open the panel of the new or changed pattern again.
    pub(super) fn accept_and_reopen(&self, world: &mut BddWorld, feature: &str) {
        panel::accept(world, self.title);
        panel::healthy(world, feature);
        panel::reopen(world, feature, self.title);
    }
}

/// Open a closed section of the panel, and wait until it shows one of its fields.
pub(super) fn expand(world: &mut BddWorld, section: &str, field: &str) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    // A second click would close a section that is open already.
    if !nodes.iter().any(|node| node.name == field) {
        panel::press(world, section, "button");
    }
    panel::reveal(world, field);
    expect::label_shown(world, field);
}

/// The Extents section with the fields that it has without a boundary and with one.
pub(super) fn extents_shown(world: &mut BddWorld) {
    for field in ["Boundary", "Offset", "Inclusion"] {
        panel::reveal(world, field);
        expect::label_shown(world, field);
    }
}

/// Click the top face of the body as the boundary.
pub(super) fn select_boundary(world: &mut BddWorld) {
    let top = panel::top_face(world);
    pick_boundary(world, top);
}

/// Click the face with the raised discs as the boundary.
pub(super) fn select_boundary_with_discs(world: &mut BddWorld) {
    let faces = planar_faces(world, 0).into_iter();
    let face = faces.max_by_key(|face| face.loop_edges.len());
    pick_boundary(world, face.expect("a planar face with discs").key);
}

fn pick_boundary(world: &mut BddWorld, face: String) {
    expand(world, "Extents", "Boundary");
    panel::pick_faces(world, "Boundary", &[face]);
}

/// The third inclusion needs a point of the user, thus OK waits for it.
pub(super) fn by_occurrence_base(world: &mut BddWorld) {
    panel::choose(world, "Inclusion", OCCURRENCE_BASE);
}

pub(super) fn needs_occurrence_base(world: &mut BddWorld) {
    panel::field_holds(world, OCCURRENCE_BASE, "0/1");
    expect::widget_enabled(world, &["OK"], false);
}

/// Add a row for irregular members. The row has no member yet.
pub(super) fn add_irregular(world: &mut BddWorld, button: &str, size: &str) {
    panel::press(world, button, "button");
    panel::reveal(world, size);
    expect::label_shown(world, size);
    panel::field_holds(world, MEMBERS, "0 (min 1)");
}

/// Right-click a row of the irregular members, and choose Remove in its menu.
pub(super) fn remove_row(world: &mut BddWorld, row: &str) {
    panel::reveal(world, row);
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let place = nodes.iter().find(|node| node.name == row);
    let place = place.and_then(A11yNode::center);
    let place = place.unwrap_or_else(|| panic!("row {row:?}: expected on the screen, found none"));
    world.right_click_at(place).expect("right-click the row");
    panel::press(world, "Remove", "list item");
}

/// Click the disc of one occurrence as the only member of the open row.
pub(super) fn select_member(world: &mut BddWorld, disc: &PlanarFace) {
    panel::press(world, MEMBERS, "button");
    solid_pick::click_face(world, 0, &disc.key);
    panel::field_holds(world, MEMBERS, ONE_ITEM);
}

/// The list has one row with one member, and the field of the row shows its size.
pub(super) fn one_member(world: &mut BddWorld, field: &str, size: &str) {
    panel::field_holds(world, MEMBERS, ONE_ITEM);
    expect::text_shown(world, &["1 Member"]);
    panel::field_holds(world, field, size);
}

/// Open the list of the creation methods; the user reads its rows before a choice.
pub(super) fn open_creation_methods(world: &mut BddWorld) {
    expand(world, "Advanced Properties", METHOD);
    panel::press(world, METHOD, "list item");
}

pub(super) fn choose_creation_method(world: &mut BddWorld, method: &str) {
    expand(world, "Advanced Properties", METHOD);
    panel::choose(world, METHOD, method);
}

/// Close an open list with a click on the title of the panel.
pub(super) fn close_list(world: &mut BddWorld) {
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let panel = nodes.iter().find(|node| node.role == "dialog");
    let bounds = panel.and_then(|panel| panel.bounds);
    let [left, top, ..] = bounds.expect("an open panel");
    world
        .click_at([left + 80, top + 11])
        .expect("click the title");
}

pub(super) fn creation_methods_shown(world: &BddWorld) {
    expect::text_shown(world, &["Optimized", "Identical", "Adjust"]);
}

/// Remember what the view shows, to compare it after the next change.
pub(super) fn remember_preview(world: &mut BddWorld) {
    world.part.last_preview = Some(preview_view::now(world).numbers());
}

pub(super) fn one_source(world: &mut BddWorld) {
    panel::field_holds(world, SOURCES, ONE_ITEM);
}

/// The view shows the occurrences that OK would make.
pub(super) fn previewed(world: &mut BddWorld) {
    preview_view::shown_on_a_side(world);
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

pub(super) fn disc_middle(world: &BddWorld, disc: &PlanarFace) -> [f64; 3] {
    solid_pick::face_middle(world, 0, &disc.key)
}

/// The two raised discs are this distance apart along the Y axis, on the same plane.
pub(super) fn discs_apart_along_y(world: &BddWorld, distance_cm: f64) {
    let discs = raised_discs(world);
    let [first, second] = discs.as_slice() else {
        panic!("raised discs {discs:?}: expected two");
    };
    let (a, b) = (disc_middle(world, first), disc_middle(world, second));
    let apart: [f64; 3] = std::array::from_fn(|i| (a[i] - b[i]).abs());
    let is_right = |(now, wanted): (f64, f64)| (now - wanted).abs() < PLACE_CM;
    let wanted = [0.0, distance_cm, 0.0];
    assert!(
        apart.into_iter().zip(wanted).all(is_right),
        "discs {apart:?} cm apart: expected {wanted:?}"
    );
}
