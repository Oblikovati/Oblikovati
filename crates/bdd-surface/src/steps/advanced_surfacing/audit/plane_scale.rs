// SPDX-License-Identifier: GPL-2.0-only
//! A scale along the axes of the active construction plane, which the saved document keeps (#4405).

use super::{super::edit_panel, saved_planes::create_plane};
use crate::{
    steps::{
        advanced_surfacing::{
            geometry_probe::{Point3, SAME_POINT_CM, distance, edge_poles},
            nav_pick::construct::activate_newest_plane,
            shared::{click_ui_widget, list_model_features, start_named_tool, submit_line},
            tool_picks::{keep_features, made},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then};

/// Turn of the plane about the Z axis of the part: no axis of the plane is an axis of the part.
const TURN_DEG: f64 = 40.0;
/// The CVs of the curve in cm, in the axes of the plane.
const DRAWN: [[f64; 2]; 4] = [[0.0, 0.0], [1.0, 2.0], [3.0, 1.0], [4.0, 3.0]];
const SCALE: [f64; 3] = [2.0, 1.0, 1.0];
const PLANE: &str = "turned datum";

/// A place in the part for coordinates in the plane.
fn in_part([x, y]: [f64; 2]) -> Point3 {
    let (sin, cos) = TURN_DEG.to_radians().sin_cos();
    [x * cos - y * sin, x * sin + y * cos, 0.0]
}

#[given(
    "a curve created in an active construction plane and scaled by 2 along the X axis of that plane"
)]
fn given_curve_scaled_in_plane(world: &mut BddWorld) {
    let (sin, cos) = TURN_DEG.to_radians().sin_cos();
    create_plane(world, [0.0; 3], [[cos, sin, 0.0], [-sin, cos, 0.0]], true);
    super::saved_planes::name_new_plane(world, PLANE);
    activate_newest_plane(world);
    keep_features(world);
    let places = DRAWN.map(|[x, y]| format!("{},{},0", x * 10.0, y * 10.0));
    submit_line(world, &format!("CVCURVE {}", places.join(" ")));
    click_ui_widget(world, "OK");
    let curve = made(world);
    click_ui_widget(world, &curve);
    start_named_tool(world, "Non-p Scale");
    let [x, y, z] = SCALE;
    submit_line(world, &format!("{x} {y} {z}"));
}

#[then("the curve reports the scale 2 1 1 along the axes of the construction plane")]
fn then_scale_is_along_plane(world: &mut BddWorld) {
    let features = list_model_features(world);
    let scaled = features.last().expect("the scaled curve").name.clone();
    edit_panel::open(world, &scaled);
    for (field, factor) in ["Scale X", "Scale Y", "Scale Z"].into_iter().zip(SCALE) {
        assert_eq!(expect::number_in_field(world, field), factor, "{field}");
    }
    expect::text_shown(world, &[PLANE]);
    edit_panel::close_with(world, "Cancel");
    let expected = DRAWN.map(|[x, y]| in_part([x * SCALE[0], y * SCALE[1]]));
    for (found, expected) in edge_poles(world, &scaled, 0).into_iter().zip(expected) {
        assert!(
            distance(found, expected) <= SAME_POINT_CM,
            "expected the CV {expected:?} cm, got {found:?} cm"
        );
    }
}
