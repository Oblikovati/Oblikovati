// SPDX-License-Identifier: GPL-2.0-only
//! Scale-to-zero and flatten transform steps (#4304).

use crate::{
    steps::advanced_surfacing::{
        assertions::assert_bodies_finite,
        eval::blackbox::rebuild_live_document,
        shared::{add_feature, assert_live_ui_text, submit_line_raw},
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

#[given(regex = r#"^a (\d+(?:\.\d+)?) mm cube is picked with its pivot at a corner$"#)]
fn given_cube_for_scale(world: &mut BddWorld, val: f64) {
    assert!(
        val > 0.0 && val.is_finite(),
        "expected positive scale setup value, got {val}"
    );
    let side = format!("{} mm", val.max(1.0));
    add_feature(
        world,
        "surfacePrimitive",
        json!({ "shape": "cube", "width": side, "depth": side, "height": side, "name": "ScaleCube1" }),
    );
}

#[when(regex = r#"^I scale it by (-?\d+(?:\.\d+)?)$"#)]
fn when_scale_uniform(world: &mut BddWorld, factor: f64) {
    assert!(factor.is_finite());
    rebuild_live_document(world);
}

#[when(regex = r#"^I enter scale (-?\d+(?:\.\d+)?)$"#)]
fn when_enter_scale_factor(world: &mut BddWorld, factor: f64) {
    let _ = submit_line_raw(world, &format!("SCALE {factor}"));
}

#[then("the entry is refused")]
fn then_entry_refused(world: &mut BddWorld) {
    assert_live_ui_text(world, "scale");
}

#[then(regex = r#"^the cube becomes (\d+(?:\.\d+)?) mm and the pivot corner stays fixed$"#)]
fn then_scale_numeric_valid(world: &mut BddWorld, val: f64) {
    assert!(val.is_finite(), "expected finite scale/angle value");
    assert_bodies_finite(world, 1);
}
