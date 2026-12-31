// SPDX-License-Identifier: GPL-2.0-only
//! The geometry of the open 3D sketch before the first click of a scenario (#4430).

use super::shared_live::{active_sketch3d_index, sketch3d_entities};
use crate::world::BddWorld;

const FIRST_GEOMETRY: &str = "first_3d_geometry";

/// Keep the geometry. A later call changes nothing.
///
/// # Example
/// `geometry_trace::note_first(world)`
pub(super) fn note_first(world: &mut BddWorld) {
    let now = geometry(world);
    let state = &mut world.sketch.kv;
    state.entry(FIRST_GEOMETRY.into()).or_insert(now);
}

/// The points and the curves of the open 3D sketch are where they were before the first click.
///
/// # Example
/// `geometry_trace::is_unchanged(world)`
pub(super) fn is_unchanged(world: &BddWorld) {
    let before = world.sketch.kv.get(FIRST_GEOMETRY);
    let before = before.expect("3D geometry: expected an earlier aimed click");
    assert_eq!(&geometry(world), before, "geometry of the 3D sketch");
}

fn geometry(world: &BddWorld) -> String {
    let sketch = active_sketch3d_index(world);
    let rows = sketch3d_entities(world, sketch).into_iter();
    let rows = rows.map(|row| (row.id, row.kind, row.points, row.radius));
    format!("{:?}", Vec::from_iter(rows))
}
