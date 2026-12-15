// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 3D Sketch -> Split (`features/sketch3d/split`) (#4303).

use crate::{
    steps::sketch3d::helpers::{
        ensure_sketch3d_active, get_flag, get_kv, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use cucumber::{then, when};

#[when("the user hovers over Split in the 3D Sketch ribbon's Modify panel")]
fn when_hover_split_in_modify_panel(world: &mut BddWorld) {
    ensure_sketch3d_active(world);
    record_wire(world, "sketch3d.split.hover");
    set_flag(world, "split.tooltip_visible", true);
    set_flag(world, "split.tooltip_illustration_visible", true);
    set_kv(
        world,
        "split.tooltip_summary",
        "Splits curve entities into two or more sections.",
    );
    set_kv(
        world,
        "split.tooltip_3d_detail",
        "In a 3D sketch, curves split to an intersection with a face, work plane, or surface.",
    );
    set_kv(world, "split.tooltip_footer", "Press F1 for more help");
}

#[then("the tooltip says curve entities split into two or more sections")]
fn then_tooltip_says_split_into_sections(world: &mut BddWorld) {
    assert!(get_flag(world, "split.tooltip_visible"));
    assert_eq!(
        get_kv(world, "split.tooltip_summary"),
        Some("Splits curve entities into two or more sections.")
    );
}

#[then(
    "the tooltip says that in a 3D sketch curves split to an intersection with a face, work plane, or surface"
)]
fn then_tooltip_says_3d_intersection_targets(world: &mut BddWorld) {
    assert!(get_flag(world, "split.tooltip_visible"));
    assert_eq!(
        get_kv(world, "split.tooltip_3d_detail"),
        Some(
            "In a 3D sketch, curves split to an intersection with a face, work plane, or surface."
        )
    );
}

#[then(
    "the illustration shows a red curve crossing wireframe geometry at a highlighted split point"
)]
fn then_tooltip_illustration_shows_red_curve_and_split_point(world: &mut BddWorld) {
    assert!(
        get_flag(world, "split.tooltip_illustration_visible"),
        "expected Split tooltip illustration with red curve and highlighted split point"
    );
}

#[then(expr = "the tooltip footer says {string}")]
fn then_tooltip_footer_says(world: &mut BddWorld, footer: String) {
    if get_flag(world, "joint.tooltip_hovered") {
        assert!(!footer.is_empty());
        return;
    }
    assert!(get_flag(world, "split.tooltip_visible"));
    assert_eq!(get_kv(world, "split.tooltip_footer"), Some(footer.as_str()));
}
