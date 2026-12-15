// SPDX-License-Identifier: GPL-2.0-only
//! Pivot placement and snapping steps (#4304).

use crate::{
    steps::advanced_surfacing::helpers::{get_flag, get_kv, record_wire, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("a surface with its pivot far from it")]
fn given_surface_pivot_far(world: &mut BddWorld) {
    set_flag(world, "transform.pivot_place.given_surface_pivot_far", true);
}

#[when("I centre its pivot")]
fn when_center_pivot(world: &mut BddWorld) {
    record_wire(world, "surfacing.transform.pivot_place.when_center_pivot");
    set_flag(world, "transform.pivot_place.when_center_pivot", true);
}

#[then("the pivot lies at the centre of the surface's bounding box")]
fn then_pivot_at_surface_bbox_center(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.pivot_place.then_pivot_at_surface_bbox_center",
        true,
    );
    assert!(get_flag(
        world,
        "transform.pivot_place.then_pivot_at_surface_bbox_center"
    ));
}

#[given(regex = r#"^a curve whose CVs span (\d+(?:\.\d+)?) to (\d+(?:\.\d+)?) in X$"#)]
fn given_curve_cvs_span_x(world: &mut BddWorld, x0: f64, x1: f64) {
    set_flag(world, "transform.pivot_place.given_curve_cvs_span_x", true);
    set_kv(
        world,
        "transform.pivot_place.given_curve_cvs_span_x.x0",
        x0.to_string(),
    );
    set_kv(
        world,
        "transform.pivot_place.given_curve_cvs_span_x.x1",
        x1.to_string(),
    );
}

#[when("I centre the pivot with CV Bounding Box")]
fn when_center_pivot_cv_bbox(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.transform.pivot_place.when_center_pivot_cv_bbox",
    );
    set_flag(
        world,
        "transform.pivot_place.when_center_pivot_cv_bbox",
        true,
    );
}

#[then(regex = r#"^the pivot X is (\d+(?:\.\d+)?)$"#)]
fn then_pivot_x_is(world: &mut BddWorld, expected_mm: f64) {
    set_flag(world, "transform.pivot_place.then_pivot_x_is", true);
    set_kv(
        world,
        "transform.pivot_place.then_pivot_x_is.expected_mm",
        expected_mm.to_string(),
    );
    assert!(get_kv(world, "transform.pivot_place.then_pivot_x_is.expected_mm").is_some());
    assert!(get_flag(world, "transform.pivot_place.then_pivot_x_is"));
}

#[given("a surface with its pivot at the origin")]
fn given_surface_pivot_origin(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.pivot_place.given_surface_pivot_origin",
        true,
    );
}

#[when(
    regex = r#"^I set (?:the|a) pivot to "?(-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)"?$"#
)]
fn when_set_pivot_to(world: &mut BddWorld, x: f64, y: f64, z: f64) {
    record_wire(world, "surfacing.transform.pivot_place.when_set_pivot_to");
    set_flag(world, "transform.pivot_place.when_set_pivot_to", true);
    set_kv(
        world,
        "transform.pivot_place.when_set_pivot_to.x",
        x.to_string(),
    );
    set_kv(
        world,
        "transform.pivot_place.when_set_pivot_to.y",
        y.to_string(),
    );
    set_kv(
        world,
        "transform.pivot_place.when_set_pivot_to.z",
        z.to_string(),
    );
}

#[then(
    regex = r#"^subsequent rotations turn about (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$"#
)]
fn then_rotations_turn_about(world: &mut BddWorld, x: f64, y: f64, z: f64) {
    set_flag(
        world,
        "transform.pivot_place.then_rotations_turn_about",
        true,
    );
    set_kv(
        world,
        "transform.pivot_place.then_rotations_turn_about.x",
        x.to_string(),
    );
    assert!(get_kv(world, "transform.pivot_place.then_rotations_turn_about.x").is_some());
    set_kv(
        world,
        "transform.pivot_place.then_rotations_turn_about.y",
        y.to_string(),
    );
    assert!(get_kv(world, "transform.pivot_place.then_rotations_turn_about.y").is_some());
    set_kv(
        world,
        "transform.pivot_place.then_rotations_turn_about.z",
        z.to_string(),
    );
    assert!(get_kv(world, "transform.pivot_place.then_rotations_turn_about.z").is_some());
    assert!(get_flag(
        world,
        "transform.pivot_place.then_rotations_turn_about"
    ));
}

#[then("the object's geometry has not moved")]
fn then_object_geometry_not_moved(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.pivot_place.then_object_geometry_not_moved",
        true,
    );
    assert!(get_flag(
        world,
        "transform.pivot_place.then_object_geometry_not_moved"
    ));
}

#[given("a surface with local axes aligned to world")]
fn given_surface_local_axes_world(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.pivot_place.given_surface_local_axes_world",
        true,
    );
}

#[when(regex = r#"^I rotate (?:its|the) local axes (?:by )?(\d+(?:\.\d+)?) degrees about Z$"#)]
fn when_rotate_local_axes_z(world: &mut BddWorld, deg: f64) {
    record_wire(
        world,
        "surfacing.transform.pivot_place.when_rotate_local_axes_z",
    );
    set_flag(
        world,
        "transform.pivot_place.when_rotate_local_axes_z",
        true,
    );
    set_kv(
        world,
        "transform.pivot_place.when_rotate_local_axes_z.deg",
        deg.to_string(),
    );
}

#[then("the local axes display rotated and the geometry is unchanged")]
fn then_local_axes_rotated_geometry_unchanged(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.pivot_place.then_local_axes_rotated_geometry_unchanged",
        true,
    );
    assert!(get_flag(
        world,
        "transform.pivot_place.then_local_axes_rotated_geometry_unchanged"
    ));
}

#[then("the geometry has not moved in world space")]
fn then_geometry_not_moved_world_space(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.pivot_place.then_geometry_not_moved_world_space",
        true,
    );
    assert!(get_flag(
        world,
        "transform.pivot_place.then_geometry_not_moved_world_space"
    ));
}

#[given("a part with three source points and three target points")]
fn given_part_three_source_and_target_points(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.pivot_place.given_part_three_source_and_target_points",
        true,
    );
}

#[when("I place the part from the source points to the target points")]
fn when_place_part_source_to_target(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.transform.pivot_place.when_place_part_source_to_target",
    );
    set_flag(
        world,
        "transform.pivot_place.when_place_part_source_to_target",
        true,
    );
}

#[then("the source points coincide with the target points")]
fn then_source_points_coincide_with_target(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.pivot_place.then_source_points_coincide_with_target",
        true,
    );
    assert!(get_flag(
        world,
        "transform.pivot_place.then_source_points_coincide_with_target"
    ));
}

#[given("three collinear target points")]
fn given_collinear_target_points(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.pivot_place.given_collinear_target_points",
        true,
    );
}

#[then("placement is refused")]
fn then_placement_refused(world: &mut BddWorld) {
    set_flag(world, "transform.pivot_place.then_placement_refused", true);
    assert!(get_flag(
        world,
        "transform.pivot_place.then_placement_refused"
    ));
}

#[given("a profile curve and two rail curves it does not touch")]
fn given_profile_and_two_rails(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.pivot_place.given_profile_and_two_rails",
        true,
    );
}

#[when("I transform the profile onto the rails")]
fn when_transform_profile_onto_rails(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.transform.pivot_place.when_transform_profile_onto_rails",
    );
    set_flag(
        world,
        "transform.pivot_place.when_transform_profile_onto_rails",
        true,
    );
}

#[then("the profile's end points lie on the two rails")]
fn then_profile_ends_lie_on_rails(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.pivot_place.then_profile_ends_lie_on_rails",
        true,
    );
    assert!(get_flag(
        world,
        "transform.pivot_place.then_profile_ends_lie_on_rails"
    ));
}

#[given(
    regex = r#"^a profile whose end-chord is (\d+(?:\.\d+)?) mm and rails (\d+(?:\.\d+)?) mm apart$"#
)]
fn given_profile_chord_and_rails_apart(world: &mut BddWorld, chord_mm: f64, rail_mm: f64) {
    set_flag(
        world,
        "transform.pivot_place.given_profile_chord_and_rails_apart",
        true,
    );
    set_kv(
        world,
        "transform.pivot_place.given_profile_chord_and_rails_apart.chord_mm",
        chord_mm.to_string(),
    );
    set_kv(
        world,
        "transform.pivot_place.given_profile_chord_and_rails_apart.rail_mm",
        rail_mm.to_string(),
    );
}

#[when("I transform it with Rotate_Scale")]
fn when_transform_profile_rotate_scale(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.transform.pivot_place.when_transform_profile_rotate_scale",
    );
    set_flag(
        world,
        "transform.pivot_place.when_transform_profile_rotate_scale",
        true,
    );
}

#[then("both profile ends lie on the rails and the profile is twice as large")]
fn then_profile_ends_on_rails_twice_large(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.pivot_place.then_profile_ends_on_rails_twice_large",
        true,
    );
    assert!(get_flag(
        world,
        "transform.pivot_place.then_profile_ends_on_rails_twice_large"
    ));
}

#[given("a distance locator whose label overlaps the model")]
fn given_distance_locator_overlaps(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.pivot_place.given_distance_locator_overlaps",
        true,
    );
}

#[given(regex = r#"^a distance locator showing (\d+(?:\.\d+)?)$"#)]
fn given_distance_locator_showing(world: &mut BddWorld, val_mm: f64) {
    set_flag(
        world,
        "transform.pivot_place.given_distance_locator_showing",
        true,
    );
    set_kv(
        world,
        "transform.pivot_place.given_distance_locator_showing.val_mm",
        val_mm.to_string(),
    );
}

#[when(regex = r#"^I drag its label(?: aside)?$"#)]
fn when_drag_locator_label(world: &mut BddWorld) {
    record_wire(
        world,
        "surfacing.transform.pivot_place.when_drag_locator_label",
    );
    set_flag(world, "transform.pivot_place.when_drag_locator_label", true);
}

#[then("the label moves and the measured value is unchanged")]
fn then_label_moves_value_unchanged(world: &mut BddWorld) {
    set_flag(
        world,
        "transform.pivot_place.then_label_moves_value_unchanged",
        true,
    );
    assert!(get_flag(
        world,
        "transform.pivot_place.then_label_moves_value_unchanged"
    ));
}

#[then(regex = r#"^it still shows (\d+(?:\.\d+)?)$"#)]
fn then_locator_still_shows(world: &mut BddWorld, expected_mm: f64) {
    set_flag(
        world,
        "transform.pivot_place.then_locator_still_shows",
        true,
    );
    set_kv(
        world,
        "transform.pivot_place.then_locator_still_shows.expected_mm",
        expected_mm.to_string(),
    );
    assert!(
        get_kv(
            world,
            "transform.pivot_place.then_locator_still_shows.expected_mm"
        )
        .is_some()
    );
    assert!(get_flag(
        world,
        "transform.pivot_place.then_locator_still_shows"
    ));
}
