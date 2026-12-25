// SPDX-License-Identifier: GPL-2.0-only
use super::*;

fn length(kind: DrawingDimensionKind) -> DrawingDimensionDefinition {
    DrawingDimensionDefinition::new("D1", "V", kind, [0.0; 2], [40.0, 0.0], [20.0, 9.0], 40.0)
}

#[test]
fn a_leader_holds_the_line_until_it_is_off() {
    let mut dimension = length(DrawingDimensionKind::LinearHorizontal);
    dimension.set_leader(true);
    dimension.text_position_mm = [70.0, 30.0];
    dimension.set_leader(true);
    assert_eq!(dimension.line_point_mm(), [20.0, 9.0]);
    dimension.set_leader(false);
    assert_eq!(dimension.text_position_mm, [20.0, 9.0]);
    assert!(dimension.line_through_mm.is_none() && !dimension.leader);
}

#[test]
fn a_radius_has_no_line_to_hold() {
    let mut radius = length(DrawingDimensionKind::Radius);
    radius.set_leader(false);
    radius.set_leader(true);
    assert!(radius.leader && radius.line_through_mm.is_none());
}
