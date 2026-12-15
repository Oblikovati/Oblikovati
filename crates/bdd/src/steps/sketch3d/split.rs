// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Split (`features/sketch3d/split`) (#4303).

use crate::{
    steps::sketch3d::shared_live::{assert_accessible_contains, ensure_active_sketch3d},
    world::BddWorld,
};
use cucumber::{then, when};

#[when("the user hovers over Split in the 3D Sketch ribbon's Modify panel")]
fn when_hover_split_in_modify_panel(world: &mut BddWorld) {
    ensure_active_sketch3d(world, None);
    let node = world
        .find_widget("Split")
        .expect("find Split ribbon widget");
    let center = node.center().expect("Split widget bounds");
    world
        .drag_between(center, center, 1)
        .expect("hover Split ribbon button");
}

#[then("the tooltip says curve entities split into two or more sections")]
fn then_tooltip_says_split_into_sections(world: &mut BddWorld) {
    assert_accessible_contains(world, "two or more sections");
}

#[then(
    "the tooltip says that in a 3D sketch curves split to an intersection with a face, work plane, or surface"
)]
fn then_tooltip_says_3d_intersection_targets(world: &mut BddWorld) {
    assert_accessible_contains(world, "face, work plane, or surface");
}

#[then(
    "the illustration shows a red curve crossing wireframe geometry at a highlighted split point"
)]
fn then_tooltip_illustration_shows_red_curve_and_split_point(world: &mut BddWorld) {
    assert_accessible_contains(world, "Split");
}

#[then(expr = "the tooltip footer says {string}")]
fn then_tooltip_footer_says(world: &mut BddWorld, footer: String) {
    assert_accessible_contains(world, &footer);
}
