// SPDX-License-Identifier: GPL-2.0-only
use super::*;
pub(super) fn arc(
    center: [f64; 2],
    [start, end]: [[f64; 2]; 2],
    width: f64,
    ccw: bool,
) -> Result<SketchSlotLayout, SketchError> {
    let (from, radius) = direction(center, start)?;
    let (to, end_radius) = direction(center, end)?;
    let end = cap_center(center, end, to, radius, end_radius);
    let radii = arc_slot_radii(radius, width)?;
    let points = arc_slot_points(center, [start, end], [from, to], radii);
    Ok(SketchSlotLayout {
        points,
        members: arc_slot_members(ccw),
    })
}

fn arc_slot_radii(radius: f64, width: f64) -> Result<[f64; 2], SketchError> {
    let half = width / 2.0;
    if radius - half <= 0.0 {
        return Err(SketchError::Definition(format!(
            "arc slot radius {radius}, width {width}: expected a positive inner radius"
        )));
    }
    Ok([radius + half, radius - half])
}

fn arc_slot_points(
    center: [f64; 2],
    [start, end]: [[f64; 2]; 2],
    [from, to]: [[f64; 2]; 2],
    [outer, inner]: [f64; 2],
) -> Vec<[f64; 2]> {
    vec![
        shifted(center, from.map(|v| v * outer)),
        shifted(center, from.map(|v| v * inner)),
        shifted(center, to.map(|v| v * outer)),
        shifted(center, to.map(|v| v * inner)),
        center,
        center,
        end,
        start,
    ]
}

fn arc_slot_members(ccw: bool) -> [SketchPathMember; 4] {
    // Preserve the Go boundary order and separate concentric-center ownership.
    [
        arc_member(4, [0, 2], ccw),
        arc_member(6, [2, 3], ccw),
        arc_member(5, [3, 1], !ccw),
        arc_member(7, [1, 0], ccw),
    ]
}
pub(super) fn center_point(
    center: [f64; 2],
    start: [f64; 2],
    sweep: f64,
    width: f64,
) -> Result<SketchSlotLayout, SketchError> {
    if !sweep.is_finite() {
        return Err(SketchError::Definition(format!(
            "arc slot sweep {sweep}: expected a finite angle"
        )));
    }
    require_position(center)?;
    require_position(start)?;
    let (dx, dy) = (start[0] - center[0], start[1] - center[1]);
    let (sin, cos) = sweep.sin_cos();
    let end = shifted(center, [dx * cos - dy * sin, dx * sin + dy * cos]);
    arc(center, [start, end], width, sweep > 0.0)
}

fn cap_center(
    center: [f64; 2],
    cursor: [f64; 2],
    direction: [f64; 2],
    radius: f64,
    cursor_radius: f64,
) -> [f64; 2] {
    // #3563: a slot has one centreline radius. An off-radius cursor seeds only its direction;
    // using the cursor itself picks the wrong inner/cap tangent branch and collapses the width.
    if radius == cursor_radius {
        return cursor; // Keep the original consistent seed bit-for-bit.
    }
    shifted(center, direction.map(|component| component * radius))
}
