// SPDX-License-Identifier: GPL-2.0-only
//! The panel of Auto Dimension in the live window (#4430). Each step uses the ribbon, the mouse, and
//! the keys, and then reads the panel, the view, and the solver.

use super::{annotation, ops};
use crate::{
    steps::{
        expect,
        sketch::{
            assertions,
            pick::{self, Target},
            primitives_group::rect_tool,
        },
    },
    wait::wait_for,
    world::BddWorld,
};
use std::time::Duration;

const BUTTON: &str = "Auto Dimension";
/// The text after the number that the panel shows.
const REQUIRED: &str = "Dimensions Required";
/// The scenario state has the solver count and the relation count before the first Apply.
const START: &str = "auto_dimension_start";
/// A size in the document has this difference from its text at most, in centimeters.
const SHOWN_CM: f64 = 5.0e-5; // tol:test
const SETTLE_TIME: Duration = Duration::from_secs(3);

/// Open the panel with the small button beside Dimension.
///
/// # Example
/// `auto_dim_tool::open(world)`
pub(super) fn open(world: &mut BddWorld) {
    ops::open_ribbon_tool(world, "Constrain", BUTTON);
    expect::text_shown(world, &["Curves", REQUIRED]);
}

/// Open the panel, and click Apply with both switches on.
///
/// # Example
/// `auto_dim_tool::open_and_apply(world)`
pub(super) fn open_and_apply(world: &mut BddWorld) {
    open(world);
    both_on(world);
    ops::click_ui(world, "Apply");
}

pub(super) fn both_on(world: &BddWorld) {
    expect::widget_checked(world, &["Dimensions", "Constraints"], true);
}

/// Clear a switch that is on.
///
/// # Example
/// `auto_dim_tool::clear(world, "Constraints")`
pub(super) fn clear(world: &mut BddWorld, switch: &str) {
    expect::widget_checked(world, &[switch], true);
    ops::click_ui(world, switch);
    expect::widget_checked(world, &[switch], false);
}

/// Close the panel with Done.
///
/// # Example
/// `auto_dim_tool::done(world)`
pub(super) fn done(world: &mut BddWorld) {
    ops::click_ui(world, "Done");
    is_closed(world);
}

pub(super) fn is_closed(world: &BddWorld) {
    expect::text_absent(world, &[REQUIRED, "Curves"]);
}

/// The open panel shows `count`, or the status bar after Done, and the solver has the same number.
///
/// # Example
/// `auto_dim_tool::requires(world, 3)`
pub(super) fn requires(world: &BddWorld, count: i64) {
    let nodes = world.query_widgets().expect("query widgets");
    let is_open = nodes.iter().any(|node| node.name.contains(REQUIRED));
    let unit = if is_open {
        REQUIRED
    } else {
        "dimensions needed"
    };
    expect::text_shown(world, &[&format!("{count} {unit}")]);
    expect::dimensions_needed(world, count);
}

/// The document has one driving dimension `kind` of this size in millimeters, and the view shows
/// its text in the usual color of a dimension.
///
/// # Example
/// `auto_dim_tool::has_size(world, "diameter", "1.809")`
pub(super) fn has_size(world: &mut BddWorld, kind: &str, text: &str) {
    let wanted: f64 = text.parse::<f64>().expect("a size in millimeters") * 0.1;
    let found = wait_for(SETTLE_TIME, || {
        let sizes = ops::fetch_active_dimensions(world);
        let [only] = sizes.as_slice() else {
            return None;
        };
        let is_it = only.kind == kind && !only.driven && (only.value - wanted).abs() < SHOWN_CM;
        is_it.then_some(())
    });
    let sizes = ops::fetch_active_dimensions(world);
    assert!(
        found.is_some(),
        "expected one driving {kind} of {text} mm, got {sizes:?}"
    );
    annotation::note_text(world, text);
    // The color scheme gives a dimension its color; the scenario has the green of another scheme.
    annotation::has_selection_color(world, text, false);
}

/// The document has no dimension, and the view does not show the text of one.
///
/// # Example
/// `auto_dim_tool::has_no_size(world)`
pub(super) fn has_no_size(world: &BddWorld) {
    let gone = wait_for(SETTLE_TIME, || {
        ops::fetch_active_dimensions(world).is_empty().then_some(())
    });
    let sizes = ops::fetch_active_dimensions(world);
    assert!(gone.is_some(), "expected no dimension, got {sizes:?}");
    for text in ["1.809", "3.559", "206.514"] {
        annotation::absent(world, text);
    }
}

/// Draw a rectangle with its first corner on the origin, thus only its two sizes are free.
///
/// # Example
/// `auto_dim_tool::draw_anchored_rectangle(world)`
pub(super) fn draw_anchored_rectangle(world: &mut BddWorld) {
    ops::ensure_active_sketch(world);
    rect_tool::start(world, rect_tool::TWO_POINT);
    for corner in [[0.0, 0.0], [0.9, 0.5]] {
        pick::click(world, Target::At(corner));
    }
    rect_tool::leave(world);
    expect::sketch_has(world, "line", 4);
    expect::dimensions_needed(world, 2);
    let start = state(world);
    world.sketch.kv.insert(START.into(), start);
}

/// The solver count, the relations, and the dimensions of the sketch as one text.
fn state(world: &BddWorld) -> String {
    let sketch = ops::active_sketch_index(world);
    let relations = assertions::sketch_constraints(world, sketch).len();
    let sizes = ops::fetch_active_dimensions(world).len();
    format!("{relations} relations, {sizes} dimensions")
}

/// The sketch has the relations and the dimensions from before Apply, and its freedom is back.
///
/// # Example
/// `auto_dim_tool::is_at_start(world)`
pub(super) fn is_at_start(world: &BddWorld) {
    let start = world.sketch.kv.get(START).cloned();
    let start = start.expect("the sketch before Auto Dimension");
    let back = wait_for(SETTLE_TIME, || (state(world) == start).then_some(()));
    assert!(back.is_some(), "expected {start}, got {}", state(world));
    requires(world, 2);
}
