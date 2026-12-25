// SPDX-License-Identifier: GPL-2.0-only
//! Where an extrusion starts, where each of its sides ends, and the tapers of its two sides
//! (#4424, #4425).

use super::extrude_ops::{
    DIRECTION, FIRST, TAPER, TITLE, accept, body_ends_at, ends_at, frustum_cm3, keep_preview,
    newest_feature, one_solid, open_rectangle, open_with_sketch, preview_changed, reopen,
};
use crate::{
    steps::{
        expect,
        part::{
            panel,
            patterns_work_group::ops::{PlanarFace, planar_faces},
            preview_view,
            shared::open_part_fixture,
            solid_pick,
        },
        shell::workspace_viewport_group::common::set_view_orientation,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::types::BOTTOM_VIEW_ORIENTATION;

const START: &str = "Start Plane";
const END: &str = "End Face";
/// The rectangle of the profile fixture (cm).
const PROFILE_CM: [f64; 2] = [1.2, 0.5];

#[given("a fresh copy of `fixtures/cad/extrusion/profile-from-plane-3mm.opd` is open")]
fn given_open_part(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/extrusion/profile-from-plane-3mm.opd");
}

#[given(
    "the user makes Sketch1 and Work Plane1 visible and selects the sketch's rectangular profile"
)]
fn given_start_from_rectangle(world: &mut BddWorld) {
    expect::browser_rows(world, &["Sketch1", "Work Plane1"], true);
    open_with_sketch(world, "Sketch1");
}

#[given("Work Plane1 is parallel to and 3 mm from the sketch plane in the default direction")]
fn given_offset_plane_is_visible(world: &mut BddWorld) {
    // The heights of the accepted solid prove the distance of the plane in the last steps.
    expect::browser_rows(world, &["Work Plane1"], true);
}

#[when("the user selects that work plane as From and specifies a distance of 8 mm")]
fn when_start_at_plane(world: &mut BddWorld) {
    panel::choose(world, "From", "Reference");
    panel::pick_row(world, START, "Work Plane1");
    panel::field_holds(world, START, "1/1");
    panel::enter(world, "Distance", "8 mm");
}

#[then("a valid extrusion starts at the work plane")]
fn then_starts_at_plane(world: &mut BddWorld) {
    preview_view::shown_on_a_side(world);
    accept(world, FIRST);
    ends_at(world, 0.3, 1.1);
}

#[then("the other cap is 8 mm farther in the default direction")]
fn then_ends_at_distance(world: &mut BddWorld) {
    ends_at(world, 0.3, 1.1);
    one_solid(world, frustum_cm3(sides_of_profile(world), 0.8, 0.0));
}

/// The two sides (cm) of the rectangular prism that is the first body.
fn sides_of_profile(world: &BddWorld) -> [f64; 2] {
    let faces = planar_faces(world, 0);
    [0, 1].map(|axis| {
        let places = faces.iter().filter(|face| face.normal[axis].abs() > 0.5);
        let places = places.map(|face| face.offset * face.normal[axis]);
        let (low, high) = places.fold((f64::MAX, f64::MIN), |(low, high), place| {
            (low.min(place), high.max(place))
        });
        high - low
    })
}

#[given(
    "a writable copy of `fixtures/cad/extrusion/midplane-circle-between-faces-candidate.opd` is open"
)]
fn given_open_midplane_part(world: &mut BddWorld) {
    let part = "fixtures/cad/extrusion/midplane-circle-between-faces-candidate.opd";
    open_part_fixture(world, part);
}

#[given("a fresh copy of `fixtures/cad/extrusion/reference-target-candidate.opd` is open")]
fn given_open_reference_target(world: &mut BddWorld) {
    let part = "fixtures/cad/extrusion/reference-target-candidate.opd";
    open_part_fixture(world, part);
}

#[given("the user makes Sketch2 visible and starts Extrude with its circle selected")]
fn given_start_from_circle(world: &mut BddWorld) {
    expect::browser_rows(world, &["Sketch2"], true);
    open_with_sketch(world, "Sketch2");
}

/// The lowest and the highest planar face of the first body.
fn level_faces(world: &BddWorld) -> [PlanarFace; 2] {
    let height = |face: &PlanarFace| face.offset * face.normal[2];
    let faces = planar_faces(world, 0).into_iter();
    let mut level: Vec<_> = faces.filter(|face| face.normal[2].abs() > 0.5).collect();
    level.sort_by(|a, b| height(a).total_cmp(&height(b)));
    let high = level.pop().expect("a high planar face");
    [level.swap_remove(0), high]
}

#[given("the profile plane lies between the block's top and bottom planar faces")]
fn given_profile_on_midplane(world: &mut BddWorld) {
    ends_at(world, 0.0, 2.0);
}

#[given("the projected profile lies inside both face boundaries")]
fn given_projection_inside_faces(world: &mut BddWorld) {
    // The circle has a radius of 3 mm around (-20 mm, -12.5 mm).
    let [x, y] = sides_of_profile(world);
    assert!(
        x > 0.6 && y > 0.6,
        "block: expected larger than the circle, got {x} x {y} cm"
    );
}

#[when("the user selects the first face as From and the second as To")]
fn when_supply_faces(world: &mut BddWorld) {
    let [low, high] = level_faces(world);
    panel::press(world, "New Solid", "radio button");
    panel::choose(world, "From", "Reference");
    panel::choose(world, "Extent", "To Face");
    pick_face(world, START, &low);
    pick_face(world, END, &high);
}

fn pick_face(world: &mut BddWorld, field: &str, face: &PlanarFace) {
    panel::press(world, field, "button");
    solid_pick::click_face(world, 0, &face.key);
    panel::field_holds(world, field, "1/1");
}

#[then("the extrusion preview starts on the first face and terminates on the second")]
fn then_spans_the_two_caps(world: &mut BddWorld) {
    // Only a body has exact heights: the new cylinder is the second body.
    panel::accept(world, TITLE);
    expect::solid_count(world, 2);
    body_ends_at(world, 1, 0.0, 2.0);
}

#[then("neither cap lies on the original sketch plane")]
fn then_independent_of_sketch_plane(world: &mut BddWorld) {
    let faces = planar_faces(world, 1);
    let on_sketch = faces
        .iter()
        .any(|face| face.matches([0.0, 0.0, 1.0], 1.0, 1.0e-6)); // tol:metric
    assert!(
        !on_sketch,
        "caps: expected none at the sketch, got {faces:?}"
    );
}

#[given("the user makes the relevant work plane or work point visible when it is the reference")]
fn given_reference_is_visible(world: &mut BddWorld) {
    expect::browser_rows(world, &["XY Plane", "Work Point1"], true);
}

#[given(
    regex = r"^an eligible (.+) is available 12 mm from the source plane in the default direction$"
)]
fn given_eligible_reference(world: &mut BddWorld, _reference: String) {
    ends_at(world, 0.0, 2.0);
}

#[when(regex = r"^the user switches Distance A to To and selects that (.+)$")]
fn when_end_at_reference(world: &mut BddWorld, reference: String) {
    panel::choose(world, "Extent", "To Face");
    match reference.as_str() {
        "XY origin work plane" => panel::pick_row(world, END, "XY Plane"),
        "Work Point1" => panel::pick_row(world, END, "Work Point1"),
        "lower vertex of the block" => pick_lower_vertex(world),
        _ => {
            let [low, _] = level_faces(world);
            pick_face(world, END, &low);
        }
    }
    panel::field_holds(world, END, "1/1");
}

/// Click a corner of the bottom of the block, seen from below.
fn pick_lower_vertex(world: &mut BddWorld) {
    let faces = planar_faces(world, 0);
    // This corner is near the middle of the view; the others can be at its border.
    let further: [fn(f64, f64) -> f64; 2] = [f64::min, f64::max];
    let corner = [0, 1].map(|axis| {
        let places = faces.iter().filter(|face| face.normal[axis].abs() > 0.5);
        let places = places.map(|face| face.offset * face.normal[axis]);
        places.reduce(further[axis]).expect("a side of the block")
    });
    panel::press(world, END, "button");
    set_view_orientation(world, BOTTOM_VIEW_ORIENTATION);
    solid_pick::click_space(world, [corner[0], corner[1], 0.0]);
}

#[then(
    regex = r"^the preview ends at the (selected face|selected plane|parallel plane through the selected point|parallel plane through the selected vertex)$"
)]
fn then_ends_at_reference(world: &mut BddWorld, _place: String) {
    // Only a body has exact heights: accept the preview, and open the same definition again.
    panel::accept(world, TITLE);
    let feature = newest_feature(world);
    panel::healthy(world, &feature);
    ends_at(world, -1.2, 2.0);
    reopen(world, &feature);
    panel::field_holds(world, END, "1/1");
}

#[given(
    "a fresh copy of `fixtures/cad/revolve/revolve-profile.opd` is open with its closed rectangle selected"
)]
fn given_closed_rectangle(world: &mut BddWorld) {
    open_rectangle(world);
}

#[given(
    "a copy of `fixtures/cad/extrusion/extrusion-rect-8mm.opd` is open with Edit Feature active and Asymmetric direction selected"
)]
fn given_asymmetric_edit(world: &mut BddWorld) {
    open_part_fixture(world, "fixtures/cad/extrusion/extrusion-rect-8mm.opd");
    reopen(world, FIRST);
    panel::choose(world, DIRECTION, "Asymmetric");
}

#[when("the user chooses Asymmetric with Distance A 8 mm and Distance B 4 mm")]
fn when_asymmetric_distances(world: &mut BddWorld) {
    panel::choose(world, DIRECTION, "Asymmetric");
    given_two_distances(world);
}

#[given("Distance A is 8 mm and Distance B is 4 mm")]
fn given_two_distances(world: &mut BddWorld) {
    panel::enter(world, "Distance", "8 mm");
    panel::enter(world, "Distance B", "4 mm");
}

#[given("the user sets Taper A to 5 degrees and Taper B to -3 degrees")]
#[when("the user sets Taper A to 5 degrees and Taper B to -3 degrees")]
fn set_two_tapers(world: &mut BddWorld) {
    keep_preview(world);
    panel::enter(world, TAPER, "5 deg");
    panel::enter(world, "Taper B", "-3 deg");
}

#[then("the preview shows different tapers on the two sides")]
fn then_preview_has_two_tapers(world: &mut BddWorld) {
    preview_changed(world);
}

#[when("the user accepts and reopens the resulting extrusion")]
fn when_accept_and_reopen(world: &mut BddWorld) {
    accept(world, FIRST);
    // Each side leans from the sketch plane with its own angle.
    let first = frustum_cm3(PROFILE_CM, 0.8, 5.0);
    one_solid(world, first + frustum_cm3(PROFILE_CM, 0.4, -3.0));
    reopen(world, FIRST);
}

#[then("both distances and their respective taper values are restored")]
fn then_four_values_restored(world: &mut BddWorld) {
    let values = [
        ("Distance", "8 mm"),
        ("Distance B", "4 mm"),
        (TAPER, "5 deg"),
        ("Taper B", "-3 deg"),
    ];
    for (field, value) in values {
        panel::field_holds(world, field, value);
    }
}

#[when("Distance B is changed to 6 mm")]
fn when_change_second_distance(world: &mut BddWorld) {
    panel::enter(world, "Distance B", "6 mm");
}

#[when("the flip control beside Distance B is clicked")]
fn when_swap_sides(world: &mut BddWorld) {
    panel::press(world, "Swap Sides", "button");
}

#[then("Distance A displays 6 mm and Distance B displays 8 mm")]
fn then_distances_are_swapped(world: &mut BddWorld) {
    panel::field_holds(world, "Distance", "6 mm");
    panel::field_holds(world, "Distance B", "8 mm");
}

#[then("Taper A displays -3 degrees and Taper B displays 5 degrees")]
fn then_tapers_are_swapped(world: &mut BddWorld) {
    panel::field_holds(world, TAPER, "-3 deg");
    panel::field_holds(world, "Taper B", "5 deg");
}
