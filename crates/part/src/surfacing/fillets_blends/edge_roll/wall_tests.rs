// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::surfacing::fillets_blends::edge_roll::RollLaw;

fn place() -> RailPlace {
    RailPlace {
        position: 0.5,
        uv: [1.0, 0.5],
        point: [10.0, 5.0, 0.0],
        along: [0.0, 1.0, 0.0],
        normal: [0.0, 0.0, 1.0],
        outward: [1.0, 0.0, 0.0],
    }
}

fn wall(direction: WallDirection, angle: f64, flip: bool) -> RollWall {
    RollWall {
        direction,
        angle: RollLaw::constant(angle),
        flip,
    }
}

#[test]
fn a_positive_angle_leans_out_on_the_two_sides_of_the_panel() {
    for (flip, up) in [(false, 1.0), (true, -1.0)] {
        let made = WallPlace::new(&wall(WallDirection::Normal, 30.0, flip), &place(), 0.5).unwrap();
        let wanted = [0.5, 0.0, up * 0.75_f64.sqrt()];
        assert!(vec3::dist(made.direction, wanted) < 1e-12, "{made:?}");
        assert_eq!((made.start, made.side), ([9.5, 5.0, 0.0], up));
        let turn = made.turn([-1.0, 0.0, 0.0]).to_degrees();
        assert!((turn - 60.0).abs() < 1e-9, "{turn}");
    }
}

#[test]
fn a_wall_in_the_panel_is_refused() {
    let flat = wall(WallDirection::Draft([1.0, 0.0, 0.0]), 0.0, false);
    let text = WallPlace::new(&flat, &place(), 0.0).unwrap_err();
    assert!(text.starts_with("at 50 % of the curve"), "{text}");
    let none = wall(WallDirection::Draft([0.0; 3]), 0.0, false);
    assert!(WallPlace::new(&none, &place(), 0.0).is_err());
}
