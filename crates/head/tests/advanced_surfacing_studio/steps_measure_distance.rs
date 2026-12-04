// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step definitions for `measure-distance/measure-distance.feature` (#4256, #4261).

use super::{ActiveStudioWindow, SurfacingStudioWorld};
use cucumber::{given, then, when};
use oblikovati_gui::DistanceOptionsWindow;
use oblikovati_model::surfacing::curves::NurbsCurve3D;
use oblikovati_model::surfacing::locators::{
    LocatorDefinition, LocatorGeometryContext, LocatorValue, measure_point_to_point,
};

#[given("two construction points 50 mm apart")]
fn given_two_construction_points_50_mm_apart(world: &mut SurfacingStudioWorld) {
    // Database length unit is cm: 50 mm = 5.0 cm.
    world.measure_pt_a = [0.0, 0.0, 0.0];
    world.measure_pt_b = [5.0, 0.0, 0.0];
}

#[when("I measure the distance between them")]
fn when_measure_distance_between_them(world: &mut SurfacingStudioWorld) {
    let direct = measure_point_to_point(world.measure_pt_a, world.measure_pt_b)
        .expect("measure_point_to_point");
    let id = world.locators.add(
        "Distance-1",
        LocatorDefinition::Distance {
            point_a: world.measure_pt_a,
            point_b: world.measure_pt_b,
        },
    );
    let ctx = LocatorGeometryContext::new();
    let evaluated = world.locators.reevaluate_all(&ctx);
    assert_eq!(evaluated, 1);
    let entry = world.locators.get(&id).expect("distance locator entry");
    assert_eq!(entry.last_value, Some(LocatorValue::Distance(direct)));
    world.distance_locator_id = Some(id);
}

#[then("a locator displays 50 mm")]
fn then_locator_displays_50_mm(world: &mut SurfacingStudioWorld) {
    let id = world
        .distance_locator_id
        .as_deref()
        .expect("distance locator id");
    let entry = world.locators.get(id).expect("locator entry");
    assert!(entry.visible, "locator must be visible");
    let Some(LocatorValue::Distance(dist_cm)) = entry.last_value else {
        panic!(
            "expected Distance locator value, got {:?}",
            entry.last_value
        );
    };
    let dist_mm = dist_cm * 10.0;
    assert!(
        (dist_mm - 50.0).abs() < 1e-9,
        "expected 50.0 mm, got {dist_mm} mm"
    );
}

#[then("moving one point updates the displayed value")]
fn then_moving_one_point_updates_value(world: &mut SurfacingStudioWorld) {
    let id = world
        .distance_locator_id
        .clone()
        .expect("distance locator id");
    // Move second point from 50 mm to 75 mm (7.5 cm).
    world.measure_pt_b = [7.5, 0.0, 0.0];
    let entry = world.locators.get_mut(&id).expect("mutable locator entry");
    entry.definition = LocatorDefinition::Distance {
        point_a: world.measure_pt_a,
        point_b: world.measure_pt_b,
    };
    let ctx = LocatorGeometryContext::new();
    assert_eq!(world.locators.reevaluate_all(&ctx), 1);
    let Some(LocatorValue::Distance(updated_cm)) =
        world.locators.get(&id).and_then(|e| e.last_value.as_ref())
    else {
        panic!("expected updated Distance locator value");
    };
    let updated_mm = updated_cm * 10.0;
    assert!(
        (updated_mm - 75.0).abs() < 1e-9,
        "expected updated distance 75.0 mm, got {updated_mm} mm"
    );
}

#[when("I open the Measure Distance option window")]
fn when_open_measure_distance_option_window(world: &mut SurfacingStudioWorld) {
    world.active_window = Some(ActiveStudioWindow::DistanceOptions(
        DistanceOptionsWindow::open_default(),
    ));
}

#[given("a distance locator between two CVs")]
fn given_distance_locator_between_two_cvs(world: &mut SurfacingStudioWorld) {
    let curve = NurbsCurve3D::from_cvs(
        3,
        vec![
            [0.0, 0.0, 0.0],
            [1.5, 1.0, 0.0],
            [3.5, 1.0, 0.0],
            [5.0, 0.0, 0.0],
        ],
        None,
    )
    .expect("cubic NURBS curve");
    let cv0 = curve.control_points[0];
    let cv3 = curve.control_points[3];
    let id = world.locators.add(
        "CV-Distance",
        LocatorDefinition::Distance {
            point_a: cv0,
            point_b: cv3,
        },
    );
    let ctx = LocatorGeometryContext::new();
    assert_eq!(world.locators.reevaluate_all(&ctx), 1);
    let Some(LocatorValue::Distance(d0)) =
        world.locators.get(&id).and_then(|e| e.last_value.as_ref())
    else {
        panic!("expected Distance locator value");
    };
    world.cv_distance_before_cm = *d0;
    world.cv_curve = Some(curve);
    world.distance_locator_id = Some(id);
}

#[when("I move one CV 5 mm away")]
fn when_move_one_cv_5_mm_away(world: &mut SurfacingStudioWorld) {
    let curve = world.cv_curve.as_mut().expect("cv curve");
    // Move CV 3 by +0.5 cm (+5 mm) along +X, directly away from CV 0 at the origin.
    curve.control_points[3][0] += 0.5;
    let cv0 = curve.control_points[0];
    let cv3 = curve.control_points[3];
    let id = world
        .distance_locator_id
        .clone()
        .expect("distance locator id");
    let entry = world.locators.get_mut(&id).expect("mutable locator entry");
    entry.definition = LocatorDefinition::Distance {
        point_a: cv0,
        point_b: cv3,
    };
    let ctx = LocatorGeometryContext::new();
    assert_eq!(world.locators.reevaluate_all(&ctx), 1);
}

#[then("the displayed distance increases by 5 mm")]
fn then_displayed_distance_increases_by_5_mm(world: &mut SurfacingStudioWorld) {
    let id = world
        .distance_locator_id
        .as_deref()
        .expect("distance locator id");
    let Some(LocatorValue::Distance(d1)) =
        world.locators.get(id).and_then(|e| e.last_value.as_ref())
    else {
        panic!("expected Distance locator value");
    };
    let delta_mm = (*d1 - world.cv_distance_before_cm) * 10.0;
    assert!(
        (delta_mm - 5.0).abs() < 1e-9,
        "expected distance increase of 5.0 mm, got {delta_mm} mm"
    );
}
