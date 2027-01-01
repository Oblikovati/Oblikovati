// SPDX-License-Identifier: GPL-2.0-only
//! Curve editing (part B: offset, fillet, rebuild) black-box steps (#4304).

use super::curve_results::drag_stretched_end;
use crate::{
    steps::advanced_surfacing::{
        audit::collections::add_centred_patch,
        eval::blackbox::ensure_cv_curve,
        nav_pick::view_pick::pick_place_with,
        shared::{create_cv_curve, ensure_part_doc, exec_cmd, start_named_tool},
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
#[then("a smooth NURBS curve that follows the stroke is created")]
#[then("the fitted curve deviates no more than 0.5 mm from the projected samples")]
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

#[given("Tolerance 0.5 mm")]
fn given_stroke_tolerance(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[given("an empty part is open and New Sketch Curve is active")]
fn given_empty_part_new_sketch_curve(world: &mut BddWorld) {
    ensure_part_doc(world);
    exec_cmd(world, "Surface.CvCurve");
}

#[when("I draw a freehand S-shaped stroke")]
#[when("I draw a freehand stroke")]
fn when_draw_freehand_s_stroke(world: &mut BddWorld) {
    create_cv_curve(
        world,
        "Freehand1",
        &[
            [0.0, 0.0, 0.0],
            [3.0, 2.0, 0.0],
            [6.0, -2.0, 0.0],
            [10.0, 0.0, 0.0],
        ],
    );
}
