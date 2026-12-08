// SPDX-License-Identifier: GPL-2.0-only
use super::geom::build_bent_solid;
use crate::feature::bend_part::{BendDirection, BendSide, ResolvedBendPart};
use martensite_tkprim::brep_prim_api::BRepPrimAPIMakeBox;
use std::f64::consts::FRAC_PI_2;

fn block_40x30x20_cm() -> martensite_tkbrep::topods::Shape {
    BRepPrimAPIMakeBox::from_sizes(4.0, 3.0, 2.0)
        .unwrap()
        .solid()
        .unwrap()
        .into()
}

fn base_bend(side: BendSide, direction: BendDirection) -> ResolvedBendPart {
    ResolvedBendPart {
        line_start: [2.0, -0.5, 2.0],
        line_end: [2.0, 3.5, 2.0],
        plane_normal: [0.0, 0.0, 1.0],
        radius_cm: 1.0,
        angle_rad: FRAC_PI_2,
        side,
        direction,
        bend_minimum: true,
    }
}

#[test]
fn bend_part_builds_distinct_certified_solids_for_side_and_direction() {
    let block = block_40x30x20_cm();
    let before = crate::kernel::checked_shape::analytic_properties(&block, "block").unwrap();
    let mut centroids = Vec::new();
    for (side, direction) in [
        (BendSide::First, BendDirection::Up),
        (BendSide::Second, BendDirection::Up),
        (BendSide::Second, BendDirection::Down),
        (BendSide::Both, BendDirection::Up),
    ] {
        let bent = build_bent_solid(&block, &base_bend(side, direction)).unwrap();
        let props = crate::kernel::checked_shape::analytic_properties(&bent, "bent").unwrap();
        assert!(props.volume > before.volume, "elbow adds positive volume");
        assert!(
            (props.centroid[0] - before.centroid[0]).abs() > 1e-2
                || (props.centroid[2] - before.centroid[2]).abs() > 1e-2,
            "bend must change geometry for ({side:?}, {direction:?})"
        );
        centroids.push(props.centroid);
    }
    // Verify Side 1 Up, Side 2 Up, and Side 2 Down all yield distinct centroids.
    for i in 0..centroids.len() {
        for j in (i + 1)..centroids.len() {
            let d2 = (0..3)
                .map(|k| (centroids[i][k] - centroids[j][k]).powi(2))
                .sum::<f64>();
            assert!(
                d2 > 1e-2,
                "distinct bend options must produce distinct geometry: {:?} vs {:?}",
                centroids[i],
                centroids[j]
            );
        }
    }
}
