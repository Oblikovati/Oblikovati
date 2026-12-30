// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `point` (point_a) Cucumber steps (#4306).

use crate::steps::sketch::pick;
use crate::steps::sketch::pick::Target;
use crate::steps::sketch::primitives_group::common;
use crate::world::BddWorld;
use cucumber::when;
use oblikovati_api::wire::SelectArgs;

/// Clear any active 2D sketch tool and selection without touching 3D sketches.
pub fn point_2d_clear_selection(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
    common::tap_key_step(world, "Escape");
    world
        .client()
        .expect("wire client")
        .model()
        .select(&SelectArgs {
            refs: Some(Vec::new()),
            mode: "replace".into(),
        })
        .expect("model.select clear");
}

/// Select the standalone 2D sketch point and open its context/marking menu.
pub fn point_2d_right_click_center_point(world: &mut BddWorld) {
    right_click_regular_point_marker(world);
}

/// Ensure Ready mode and select the standalone 2D sketch point.
pub fn point_2d_select_center_point(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
    common::tap_key_step(world, "Escape");
    let point = common::active_sketch_entities(world)
        .into_iter()
        .find(|e| e.kind == "point" && !e.reference)
        .expect("standalone 2D sketch point");
    world
        .client()
        .expect("wire client")
        .model()
        .select(&SelectArgs {
            refs: Some(vec![point.reference_key]),
            mode: "replace".into(),
        })
        .expect("model.select");
}

#[when("the user right-clicks the regular point marker")]
pub fn right_click_regular_point_marker(world: &mut BddWorld) {
    if let Some(point) = common::active_sketch_entities(world)
        .into_iter()
        .find(|e| e.kind == "point" && !e.reference)
    {
        let _ = world.client().expect("wire client").model().select(
            &oblikovati_api::wire::SelectArgs {
                refs: Some(vec![point.reference_key]),
                mode: "replace".into(),
            },
        );
    }
    pick::right_click(world, Target::Empty);
}
