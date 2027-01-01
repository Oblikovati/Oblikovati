// SPDX-License-Identifier: GPL-2.0-only
//! Steps of the uniform Scale: the factor is typed, and the changed cube is measured (#4405).

use super::object_scale::{MM_IN_CM, SAME_PLACE_CM, add_cube, assert_box, box_before, changed_box};
use crate::{
    steps::{
        advanced_surfacing::{
            audit::collections::body_box,
            geometry_probe::{Point3, distance},
            nav_pick::view_pick::pick_all,
            shared::{start_named_tool, submit_line_raw},
            tool_picks::{assert_nothing_made, keep_features},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const CUBE: &str = super::object_scale::CUBE;
/// An object without another pivot has the origin of the part as its pivot.
const PIVOT: Point3 = [0.0; 3];
const REFUSAL: &str = "expected 1 number that is not 0";

#[given(regex = r#"^a (\d+(?:\.\d+)?) mm cube is picked with its pivot at a corner$"#)]
fn given_cube_with_pivot(world: &mut BddWorld, side_mm: f64) {
    add_cube(world, side_mm, [side_mm / MM_IN_CM / 2.0; 3]);
    let [low, _] = box_before(world);
    let gap = distance(low, PIVOT);
    assert!(
        gap <= SAME_PLACE_CM,
        "expected a corner at the pivot, got {low:?} cm"
    );
    pick_all(world, &[CUBE]);
}

/// Start the tool, and give it `typed`. The reply is the reason of a refusal.
fn scale_by(world: &mut BddWorld, typed: &str) -> String {
    keep_features(world);
    start_named_tool(world, "Scale");
    expect::status(world, &["Scale: Enter SCALE (ABS)"]);
    submit_line_raw(world, typed).error
}

#[when(regex = r#"^I scale it by (-?\d+(?:\.\d+)?)$"#)]
fn when_scale_by(world: &mut BddWorld, factor: String) {
    let refused = scale_by(world, &format!("r {factor}"));
    assert_eq!(refused, "", "the typed scale {factor}");
}

#[then(regex = r#"^the cube becomes (\d+(?:\.\d+)?) mm and the pivot corner stays fixed$"#)]
fn then_cube_has_size(world: &mut BddWorld, side_mm: f64) {
    let far = PIVOT.map(|place| place + side_mm / MM_IN_CM);
    assert_box(changed_box(world), [PIVOT, far], SAME_PLACE_CM);
}

/// The scenario has no step that makes the object, thus this step makes and picks a cube.
#[when(regex = r#"^I enter scale (-?\d+(?:\.\d+)?)$"#)]
fn when_enter_scale(world: &mut BddWorld, factor: String) {
    add_cube(world, MM_IN_CM, [0.0; 3]);
    pick_all(world, &[CUBE]);
    let refused = scale_by(world, &factor);
    assert!(refused.contains(REFUSAL), "the scale {factor}: {refused:?}");
}

#[then("the entry is refused")]
fn then_entry_refused(world: &mut BddWorld) {
    expect::status(world, &[REFUSAL]);
    assert_nothing_made(world);
    assert_box(body_box(world, CUBE), box_before(world), SAME_PLACE_CM);
}
