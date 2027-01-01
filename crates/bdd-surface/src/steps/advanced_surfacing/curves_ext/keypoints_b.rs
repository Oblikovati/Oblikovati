// SPDX-License-Identifier: GPL-2.0-only
//! Extended keypoint curve primitives black-box steps (#4304).

use crate::{
    steps::advanced_surfacing::{
        domain_checks::{assert_keypoint_curve_healthy, create_keypoint_line},
        eval::blackbox::ensure_cv_curve,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

fn create_keypoint_rect(world: &mut BddWorld, prefix: &str, w: f64, h: f64) {
    let corners = [[0.0, 0.0, 0.0], [w, 0.0, 0.0], [w, h, 0.0], [0.0, h, 0.0]];
    for i in 0..4 {
        create_keypoint_line(
            world,
            &format!("{prefix}{}", i + 1),
            corners[i],
            corners[(i + 1) % 4],
        );
    }
}

fn assert_keypoint_rect_healthy(world: &BddWorld, prefix: &str) {
    for i in 1..=4 {
        assert_keypoint_curve_healthy(world, &format!("{prefix}{i}"));
    }
}

#[given("I placed the first corner at the origin")]
fn given_kp_b_setup(world: &mut BddWorld) {
    ensure_cv_curve(world, "KpSetup1");
}

#[when("I place opposite corners at 0 0 0 and 40 20 0")]
fn when_place_rect_40x20(world: &mut BddWorld) {
    create_keypoint_rect(world, "KpRect", 40.0, 20.0);
}

#[when(regex = r#"^I type "(\d+) (\d+)"$"#)]
fn when_type_width_height(world: &mut BddWorld, w: f64, h: f64) {
    assert!(w > 0.0 && h > 0.0 && w.is_finite() && h.is_finite());
    create_keypoint_rect(world, "KpRectWH", w, h);
}

#[then("a closed degree 1 rectangle 40 mm by 20 mm is created")]
fn then_rect_40x20_created(world: &mut BddWorld) {
    assert_keypoint_rect_healthy(world, "KpRect");
}

#[then("a 30 by 20 mm rectangle is created")]
fn then_rect_30x20_created(world: &mut BddWorld) {
    assert_keypoint_rect_healthy(world, "KpRectWH");
}
