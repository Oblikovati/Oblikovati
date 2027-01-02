// SPDX-License-Identifier: GPL-2.0-only
//! The curves, the targets and the vector object of the scenarios of Project (#4405).

use crate::{
    steps::{
        advanced_surfacing::{
            domain_checks::create_keypoint_line,
            geometry_probe::Point3,
            shared::{add_named_feature, create_cv_curve},
            tool_picks::{accept, begin, pick_edge_near},
        },
        expect,
    },
    world::BddWorld,
};
use oblikovati_api::{
    types::{Point, Vector},
    wire::SetCameraArgs,
};
use serde_json::json;

pub(super) const PATCH: &str = "ProjPatch";
pub(super) const SOURCE: &str = "ProjSourceCurve";
/// The line that the vector object follows.
pub(in crate::steps::advanced_surfacing) const GUIDE: &str = "Guide";
/// The Model Browser row of the vector object.
pub(in crate::steps::advanced_surfacing) const AXIS_ROW: &str = "Work Axis1";
/// A direction that is not a principal direction, from the source beside the arch through it.
pub(in crate::steps::advanced_surfacing) const GUIDE_DIRECTION: Point3 = [1.0, 0.1, 0.1];
/// Over the low side of the arch, less than 17.5 mm from it, and not over its middle, because the
/// steps click the arch there.
pub(super) const ABOVE: [Point3; 4] = [
    [1.0, 1.0, 2.5],
    [1.5, 3.0, 2.5],
    [2.0, 6.0, 2.5],
    [1.5, 8.0, 2.5],
];
/// In front of the arch, thus lines along X and along the guide reach it.
const BESIDE: [Point3; 4] = [
    [-3.0, 2.0, 0.5],
    [-3.0, 4.0, 0.8],
    [-3.0, 5.0, 0.5],
    [-3.0, 7.0, 0.6],
];
pub(in crate::steps::advanced_surfacing) const GUIDE_START: Point3 = [-7.0, -3.0, 0.0];
const GUIDE_LENGTH: f64 = 5.0;
/// Distance in cm of the camera from the place that it shows.
const CAMERA_CM: f64 = 40.0;

/// An arch along Y. It starts and ends at Z 0, and it is highest at X 4.5.
pub(super) fn add_arch(world: &mut BddWorld) {
    let row = |y: f64| [[0.0, y, 0.0], [3.0, y, 3.0], [6.0, y, 3.0], [9.0, y, 0.0]];
    let args = json!({ "uCurves": [row(0.0), row(3.0), row(6.0), row(9.0)] });
    add_named_feature(world, "networkSurface", args, PATCH);
}

/// The arch, and a source beside it.
pub(super) fn add_beside(world: &mut BddWorld) {
    add_arch(world);
    create_cv_curve(world, SOURCE, &BESIDE);
}

/// A work axis along a line, made with its panel.
pub(in crate::steps::advanced_surfacing) fn add_vector_object(world: &mut BddWorld) {
    let at = |length: f64| std::array::from_fn(|i| GUIDE_START[i] + length * GUIDE_DIRECTION[i]);
    create_keypoint_line(world, GUIDE, GUIDE_START, at(GUIDE_LENGTH));
    begin(world, "WorkAxis.FromGeometry");
    pick_edge_near(world, "Edge", at(GUIDE_LENGTH / 2.0));
    expect::field_value(world, "Edge", "1/1");
    accept(world);
    expect::browser_rows(world, &[AXIS_ROW], true);
}

/// Make the selection `field` of the open panel active, and click the browser row `row`.
pub(in crate::steps::advanced_surfacing) fn pick_row(world: &mut BddWorld, field: &str, row: &str) {
    for (name, role) in [(field, "button"), (row, "tree item")] {
        let clicked = world.click_widget_with_role(name, role);
        clicked.unwrap_or_else(|e| panic!("click the {role} {name:?}: {e}"));
    }
    expect::field_value(world, field, "1/1");
}

/// Show the place `target` from a camera that looks along `direction`.
pub(super) fn look_along(world: &BddWorld, direction: Point3, target: Point3) {
    let size = direction.map(|part| part * part).iter().sum::<f64>().sqrt();
    let [x, y, z] = std::array::from_fn(|i| target[i] - direction[i] * CAMERA_CM / size);
    let [to_x, to_y, to_z] = target;
    let camera = SetCameraArgs {
        eye: Point { x, y, z },
        target: Point {
            x: to_x,
            y: to_y,
            z: to_z,
        },
        up: Vector {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        fov: std::f64::consts::FRAC_PI_4,
        ..Default::default()
    };
    let set = world
        .client()
        .expect("wire client")
        .view()
        .set_camera(&camera);
    set.unwrap_or_else(|e| panic!("view.setCamera({camera:?}): {e}"));
}
