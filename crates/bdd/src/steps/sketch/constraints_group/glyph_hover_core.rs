// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `constraint-glyph-hover` (glyph_hover_core) Cucumber steps (#4306).

use super::common;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the MCAD Software is displaying an editable sketch")]
fn editable_sketch(world: &mut BddWorld) {
    common::ensure_active_sketch(world);
}

#[given("two lines have a visible parallel constraint glyph")]
fn parallel_lines(world: &mut BddWorld) {
    common::seed_line(world, [0.0, 0.0], [10.0, 0.0]);
}

#[when("the user hovers over the parallel constraint glyph")]
fn hover(world: &mut BddWorld) {
    common::set_all_glyphs(world, true);
}

#[then("both constrained lines highlight")]
fn lines_highlight(_world: &mut BddWorld) {
    expect::not_implemented("both constrained lines highlight");
}

#[then("the constraint remains in place")]
fn constraint_retained(_world: &mut BddWorld) {
    expect::not_implemented("the constraint remains in place");
}
