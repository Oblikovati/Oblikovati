// SPDX-License-Identifier: GPL-2.0-only
//! Curve editing (part B: offset, fillet, rebuild) black-box steps (#4304).

use super::curve_results::drag_stretched_end;
use crate::{
    steps::advanced_surfacing::{
        audit::collections::add_centred_patch, eval::blackbox::ensure_cv_curve,
        nav_pick::view_pick::pick_place_with, shared::start_named_tool,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a curve with stretch handles at both ends")]
fn given_curve_edit_b(world: &mut BddWorld) {
    ensure_cv_curve(world, "EditCrvB");
}

#[when("I drag one end handle outward by 10 mm")]
fn when_drag_stretch_handle_10mm(world: &mut BddWorld) {
    drag_stretched_end(world, [10.0, 0.0, 0.0], [11.0, 0.0, 0.0]);
}

#[then("the curve becomes longer and its shape is scaled smoothly along its length")]
#[then("a new free 3D curve coincides with the isoparm")]
#[then("the new free curve is the circle, not the natural boundary")]
fn then_curve_edit_b_valid(_world: &mut BddWorld) {
    crate::steps::expect::not_implemented(
        "the curve becomes longer and its shape is scaled smoothly along its length",
    );
}

#[given("a surface with an isoparm selected")]
fn given_single_untrimmed_patch(world: &mut BddWorld) {
    add_centred_patch(world, "PatchEditB");
    pick_place_with(world, "Pick Isoparm", [1.0, 0.0, 0.0]);
}

#[when("I duplicate the isoparm")]
#[when("I duplicate the hole edge")]
fn when_duplicate_isoparm(world: &mut BddWorld) {
    start_named_tool(world, "Duplicate Curve");
}
