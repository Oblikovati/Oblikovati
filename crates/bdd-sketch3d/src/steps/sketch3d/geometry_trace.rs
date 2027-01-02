// SPDX-License-Identifier: GPL-2.0-only
//! The geometry of the open 3D sketch before the first click or search of a scenario (#4430).

use super::shared_live::{active_sketch3d_index, list_sketches3d, sketch3d_entities};
use crate::world::BddWorld;

const FIRST_GEOMETRY: &str = "first_3d_geometry";

/// Keep the geometry. A later call changes nothing, and a part without a 3D sketch has none.
///
/// # Example
/// `geometry_trace::note_first(world)`
pub(super) fn note_first(world: &mut BddWorld) {
    if world.sketch.kv.contains_key(FIRST_GEOMETRY) || list_sketches3d(world).is_empty() {
        return;
    }
    let now = geometry(world);
    world.sketch.kv.insert(FIRST_GEOMETRY.into(), now);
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
