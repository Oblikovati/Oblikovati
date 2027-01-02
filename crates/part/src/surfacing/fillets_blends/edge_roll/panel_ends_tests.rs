// SPDX-License-Identifier: GPL-2.0-only
//! A rolled edge on a panel whose sides are not at a right angle to the edge (#4405).
use super::{
    super::{
        RollPiece, build_rolled_edge,
        tests::{assert_at, line, patch, plate, plate_area, walled},
    },
    *,
};
use crate::surfacing::fillets_blends::surface_fillet::FilletTrimType;

/// The plate with the corners (0, 0), (10, 2), (10, 12) and (0, 10): its edge x = 10 is not at a
/// right angle to its two other sides.
fn oblique_plate() -> NurbsSurfacePatch {
    let cvs = vec![
        vec![[0.0; 3], [0.0, 10.0, 0.0]],
        vec![[10.0, 2.0, 0.0], [10.0, 12.0, 0.0]],
    ];
    let knots = vec![0.0, 0.0, 1.0, 1.0];
    NurbsSurfacePatch::new(1, 1, knots.clone(), knots, cvs, None).unwrap()
}

/// The ball of the last section touches the plane at (9.8, 12), and the plate ends at y = 11.96.
#[test]
fn the_last_section_can_touch_past_the_side() {
    let mut spec = walled(0.0);
    spec.sides[0].panel = oblique_plate();
    spec.sides[0].curves = vec![line([10.0, 2.0, 0.0], [10.0, 12.0, 0.0])];
    let roll = patch(&spec, RollPiece::FirstRoll);
    for part in [0.0, 0.5, 1.0] {
        let y = 2.0 + 10.0 * part;
        assert_at(roll.eval(part, 0.0), [9.8, y, 0.0]);
        assert_at(roll.eval(part, 1.0), [10.0, y, 0.2]);
        let tangent = vec3::normalize(roll.dv(part, 0.0), 1e-12).unwrap();
        assert!(vec3::dist(tangent, [1.0, 0.0, 0.0]) < 1e-6, "{tangent:?}");
    }
    spec.trim = FilletTrimType::Automatic;
    let trimmed = build_rolled_edge(&spec.with_piece(RollPiece::FirstPanel)).unwrap();
    // The strip has the width 0.2 cm and the height 10 cm.
    let area = plate_area(&trimmed);
    assert!((area - 98.0).abs() < 1e-4, "{area}");
}

/// The panel goes on only past the two ends of the edge, and keeps its shape.
#[test]
fn only_the_sides_at_the_ends_go_on() {
    let spec = walled(0.0);
    let rail = RollRail::new(&spec.sides[0], false).unwrap();
    let longer = panel_past_ends(&rail, 0.5).unwrap();
    let place = vec3::dist(longer.eval(0.3, 0.7), plate().eval(0.3, 0.7));
    assert!(place < 1e-9, "{place}");
    let corners = [longer.u_domain(), longer.v_domain()].map(|(low, high)| [low, high]);
    let [us, vs] = corners;
    assert_at(longer.eval(us[0], vs[0]), [0.0, -0.5, 0.0]);
    assert_at(longer.eval(us[1], vs[1]), [10.0, 10.5, 0.0]);
}

#[test]
fn a_line_ends_on_the_side() {
    let plate = plate();
    let along = [0.0, 1.0, 0.0];
    let short = end_on_side(&plate, vec![[0.5, 0.2], [0.5, 0.9]], along);
    assert_eq!(short, [[0.5, 0.2], [0.5, 0.9], [0.5, 1.0]]);
    let long = end_on_side(&plate, vec![[0.5, 0.8], [0.6, 1.2], [0.7, 1.3]], along);
    assert_eq!(long.len(), 2);
    assert!(
        (long[1][0] - 0.55).abs() < 1e-12 && long[1][1] == 1.0,
        "{long:?}"
    );
    let exact = end_on_side(&plate, vec![[0.5, 0.2], [0.5, 1.0]], along);
    assert_eq!(exact.len(), 2);
}
