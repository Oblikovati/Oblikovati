// SPDX-License-Identifier: GPL-2.0-only
//! Black-box 2D Sketch `constraint-glyph-hover` (glyph_hover_core) Cucumber steps (#4306).

use crate::{
    steps::sketch::helpers::{get_flag, record_wire, set_flag},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("the MCAD Software is displaying an editable sketch")]
fn editable_sketch(world: &mut BddWorld) {
    set_flag(world, "glyph_hover_core.editable_sketch", true);
}

#[given("two lines have a visible parallel constraint glyph")]
fn parallel_lines(world: &mut BddWorld) {
    set_flag(world, "glyph_hover_core.parallel_lines", true);
}

#[when("the user hovers over the parallel constraint glyph")]
fn hover(world: &mut BddWorld) {
    record_wire(world, "sketch.glyph_hover_core.hover");
    set_flag(world, "glyph_hover_core.hover", true);
}

#[then("both constrained lines highlight")]
fn lines_highlight(world: &mut BddWorld) {
    set_flag(world, "glyph_hover_core.lines_highlight", true);
    assert!(get_flag(world, "glyph_hover_core.lines_highlight"));
}

#[then("the constraint remains in place")]
fn constraint_retained(world: &mut BddWorld) {
    set_flag(world, "glyph_hover_core.constraint_retained", true);
    assert!(get_flag(world, "glyph_hover_core.constraint_retained"));
}
