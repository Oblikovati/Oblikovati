// SPDX-License-Identifier: GPL-2.0-only
//! The length and the angle of a line in the status line, with the heads-up display off (#4430).

use super::super::{
    dimensions_group::line_tool,
    format_text_group::snap_tool,
    pick,
    primitives_group::{line_arc_history, line_draw},
};
use crate::{a11y::A11yNode, steps::expect, wait::wait_for, world::BddWorld};
use std::time::Duration;

/// The drag of the scenario from the source end, in millimeters and degrees. Its pixels are of a
/// different window, thus the drag here ends at the same place of the sketch.
const DRAGGED: [f64; 2] = [10.271, 229.88];
/// The width of the view, in centimeters: the drag fills most of it.
const VIEW: f64 = 1.5;
/// A drag starts and ends at whole pixels of 0.04 mm in that view, thus its size can be wrong by
/// one diagonal of a pixel.
const PIXEL_MM: f64 = 0.056; // tol:test
/// The same distance across a line of the recorded length.
const PIXEL_DEGREES: f64 = 0.32; // tol:test
const STATUS_TIME: Duration = Duration::from_secs(3);

/// Switch the display off, and start Line at the right end of the first line.
///
/// # Example
/// `line_status::start_without_display(world)`
pub(super) fn start_without_display(world: &mut BddWorld) {
    // The end of the recorded drag is not on the grid.
    snap_tool::turn(world, false);
    line_arc_history::set_hud(world, false);
    world.shell.isolated_profile = true;
    let [source, end] = drag_places(world);
    let middle = [0, 1].map(|axis| (source[axis] + end[axis]) / 2.0);
    pick::look_at_area(world, middle, VIEW);
    line_draw::start_at_line(world, 0);
}

/// The right end of the first line, and the place where the drag ends.
fn drag_places(world: &BddWorld) -> [[f64; 2]; 2] {
    let ends = line_tool::ends(world, 0);
    let source = ends
        .into_iter()
        .max_by_key(|end| pick::pixel_at(world, *end)[0]);
    let source = source.expect("two ends of the line");
    let [length, angle] = [DRAGGED[0] / 10.0, DRAGGED[1].to_radians()];
    let end = [
        source[0] + length * angle.cos(),
        source[1] + length * angle.sin(),
    ];
    [source, end]
}

/// Drag from the source end to the recorded place.
///
/// # Example
/// `line_status::drag(world)`
pub(super) fn drag(world: &mut BddWorld) {
    let [source, end] = drag_places(world).map(|place| pick::pixel_at(world, place));
    line_draw::drag(world, [0, 0], [end[0] - source[0], end[1] - source[1]]);
}

/// The line has no end yet, and only the status line has its sizes.
///
/// # Example
/// `line_status::is_pending(world)`
pub(super) fn is_pending(world: &BddWorld) {
    expect::text_shown(world, &[line_draw::ASKS_END]);
    expect::text_absent(world, &["Radius"]);
    expect::field_value(world, "Length", "");
    let shown = wait_for(STATUS_TIME, || sizes(world));
    let [length, _] = shown.expect("status line: expected the length and the angle");
    assert!(
        length > 0.0,
        "length: expected more than zero, got {length} mm"
    );
}

/// The status line has the length and the angle of the recorded drag.
///
/// # Example
/// `line_status::has_recorded_sizes(world)`
pub(super) fn has_recorded_sizes(world: &BddWorld) {
    let mut found = None;
    let settled = wait_for(STATUS_TIME, || {
        found = sizes(world);
        let [length, angle] = found?;
        let is_near =
            (length - DRAGGED[0]).abs() < PIXEL_MM && (angle - DRAGGED[1]).abs() < PIXEL_DEGREES;
        is_near.then_some(())
    });
    assert!(
        settled.is_some(),
        "status line: expected {DRAGGED:?} (mm, degrees), got {found:?}"
    );
}

fn sizes(world: &BddWorld) -> Option<[f64; 2]> {
    let nodes: Vec<A11yNode> = world.query_widgets().ok()?;
    nodes.iter().find_map(|node| sizes_in(&node.name))
}

/// `Length 10.271 mm  Angle 229.88 deg` in millimeters and degrees.
fn sizes_in(text: &str) -> Option<[f64; 2]> {
    let (length, angle) = text.strip_prefix("Length ")?.split_once(" Angle ")?;
    let number = |part: &str| part.split_whitespace().next()?.parse().ok();
    Some([number(length)?, number(angle)?])
}

#[cfg(test)]
mod tests {
    use super::sizes_in;

    #[test]
    fn the_sizes_come_from_the_text_of_the_status_line() {
        let text = "Length 10.271 mm  Angle 229.88 deg";
        assert_eq!(sizes_in(text), Some([10.271, 229.88]));
        assert_eq!(sizes_in("Length"), None);
        assert_eq!(sizes_in("Radius 3.000 mm"), None);
    }
}
