// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for 2D Sketch scale (helpers) (#4306).

use super::ops;
use crate::world::BddWorld;
use cucumber::given;

#[given(
    regex = r"^a writable copy of `(fixtures/cad/(?:scale|dimension-expression)/[^`]+\.opd)` is open with (Sketch1|its sketch) being edited( in RIGHT view)?$"
)]
fn open_scale_fixture_step(world: &mut BddWorld, relative: String, sketch: String, view: String) {
    if sketch == "its sketch" {
        open_only_sketch(world, &relative);
    } else {
        ops::open_fixture_on_sketch(world, &relative, &sketch);
    }
    ops::apply_view_capture(world, &view);
}

#[given(
    regex = r#"^the native part "(fixtures/cad/scale/[^"]+\.opd)" is open with its sketch being edited$"#
)]
fn open_native_scale_part_step(world: &mut BddWorld, relative: String) {
    open_only_sketch(world, &relative);
}

/// "its sketch" names the part's single sketch, so a fixture with several sketches is refused.
fn open_only_sketch(world: &mut BddWorld, relative: &str) {
    ops::open_fixture(world, relative);
    let count = world
        .client()
        .expect("wire client")
        .sketch()
        .list()
        .expect("sketch.list")
        .sketches
        .map_or(0, |s| s.len());
    assert_eq!(
        count, 1,
        "fixture {relative:?}: expected exactly one sketch, found {count}"
    );
}
