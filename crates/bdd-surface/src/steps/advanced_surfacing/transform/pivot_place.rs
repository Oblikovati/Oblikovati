// SPDX-License-Identifier: GPL-2.0-only
//! Pivot placement and snapping steps (#4304).

use crate::{
    steps::{
        advanced_surfacing::{
            assertions::live_bodies,
            audit::{
                collections::body_box,
                notes::{recall, remember},
            },
            edit_panel::{set_open_choice, show_field},
            eval_ext2::locators::{add_points, measure},
            geometry_probe::{Point3, distance, edge_poles, minus, nearest_on_edge},
            label_drag::{assert_label_dragged, drag_label},
            locator_text::{MM, assert_value_shown, shown_with_unit},
            shared::{
                assert_live_ui_text, click_ui_widget, create_cv_curve, exec_cmd, start_named_tool,
            },
            tool_picks::{accept, begin, pick_at},
            tool_windows::{fill_field, fill_tool, open_tool},
            transform::known_patch::{assert_each_cv, cvs, patch_around, turned},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const MM_IN_CM: f64 = 10.0;
/// Largest distance in mm between a shown place and the correct one.
const SAME_PLACE_MM: f64 = 1e-3; // tol:display
/// The same distance in cm, for places of the model.
const SAME_PLACE_CM: f64 = SAME_PLACE_MM / MM_IN_CM; // tol:display
/// Targets in cm of three corners of the surface: the surface goes 8 cm along Y.
const TARGETS: [Point3; 3] = [[1.0, 5.0, 0.0], [7.0, 5.0, 0.0], [1.0, 11.0, 0.0]];
const PROFILE: &str = "ProfPlace";
const RAILS: [&str; 2] = ["RailStart", "RailEnd"];
const TRANSFORM_CURVE: &str = "Transform Curve";
const CHORD: &str = "profile-chord";
const LOCATOR: &str = "locator-value";
/// The measured places in cm on the surface.
const LOCATOR_ENDS: [Point3; 2] = [[2.0, 0.0, 0.0], [6.0, 0.0, 0.0]];
/// The notes with the ends and with the middle in cm of the measured line.
const LOCATOR_AT: &str = "locator-ends";
const LABEL_AT: &str = "locator-middle";

#[given("a surface with its pivot far from it")]
#[given("a surface with its pivot at the origin")]
#[given("a surface with local axes aligned to world")]
fn given_pivot_surface(world: &mut BddWorld) {
    patch_around(world, [4.0, 0.0, 0.0]);
}

/// Two scenarios have no step that makes the object, thus their first action does it.
fn ensure_pivot_surface(world: &mut BddWorld) {
    if live_bodies(world).is_empty() {
        given_pivot_surface(world);
    }
}

/// The three source points are corners of the surface, and the targets are `TARGETS`.
#[given("a part with three source points and three target points")]
fn given_source_and_target_points(world: &mut BddWorld) {
    given_pivot_surface(world);
    add_points(world, &TARGETS);
}

/// Three corners of the surface, in the sequence of `TARGETS`.
const SOURCES: [Point3; 3] = [[1.0, -3.0, 0.0], [7.0, -3.0, 0.0], [1.0, 3.0, 0.0]];
const ON_SURFACE: Point3 = [4.3, 0.4, 0.0];

#[given("three collinear target points")]
fn given_collinear_target_points(world: &mut BddWorld) {
    given_pivot_surface(world);
    let targets = [[0.0, 8.0, 0.0], [3.0, 8.0, 0.0], [6.0, 8.0, 0.0]];
    add_points(world, &targets);
    place_part(world, &targets);
}

#[given("a distance locator whose label overlaps the model")]
fn given_locator_label_on_model(world: &mut BddWorld) {
    given_pivot_surface(world);
    measure_ends(world, LOCATOR_ENDS);
    keep_locator_value(world);
}

fn measure_ends(world: &mut BddWorld, ends: [Point3; 2]) {
    measure(world, "Measure Distance", &ends);
    click_ui_widget(world, "OK");
    remember(world, LOCATOR_AT, &ends.concat());
}

fn keep_locator_value(world: &mut BddWorld) {
    let shown = shown_with_unit(world, MM);
    assert!(!shown.is_empty(), "expected a length in the label");
    remember(world, LOCATOR, &shown);
}

#[when("I centre its pivot")]
#[when("I centre the pivot with CV Bounding Box")]
#[given("I have centred the pivot with CV Bounding Box")]
fn when_center_pivot(world: &mut BddWorld) {
    exec_cmd(world, "Surface.CenterPivot");
}

/// The place in mm of the pivot of the selected object, from the fields that show it.
fn shown_pivot(world: &BddWorld) -> [f64; 3] {
    ["Pivot X", "Pivot Y", "Pivot Z"].map(|field| expect::number_in_field(world, field))
}

#[then("the pivot lies at the centre of the surface's bounding box")]
fn then_pivot_at_box_centre(world: &mut BddWorld) {
    let [low, high] = body_box(world, "KnownPatch1");
    let centre = [0, 1, 2].map(|axis| (low[axis] + high[axis]) * 0.5 * MM_IN_CM);
    let pivot = shown_pivot(world);
    assert!(
        distance(pivot, centre) <= SAME_PLACE_MM,
        "expected the pivot at {centre:?} mm, got {pivot:?} mm"
    );
}

#[then("the object's geometry has not moved")]
#[then("the geometry has not moved in world space")]
fn then_geometry_has_not_moved(world: &mut BddWorld) {
    assert_each_cv(world, |start| start);
}

#[then("the local axes display rotated and the geometry is unchanged")]
fn then_local_axes_rotated(world: &mut BddWorld) {
    let shown = expect::number_in_field(world, "Local Axis Z");
    assert_eq!(shown, 45.0, "angle of the local axes about Z in degrees");
    assert_each_cv(world, |start| start);
}

#[then("the source points coincide with the target points")]
fn then_sources_on_targets(world: &mut BddWorld) {
    let corners = cvs(world).0;
    for target in TARGETS {
        let gap = corners.iter().map(|corner| distance(*corner, target));
        let gap = gap.fold(f64::INFINITY, f64::min);
        assert!(gap < SAME_PLACE_CM, "{gap} cm from a corner to {target:?}");
    }
}

/// Each end of the profile is on the rail of its side, and the ends keep their sides.
#[then("the profile's end points lie on the two rails")]
fn then_profile_ends_on_rails(world: &mut BddWorld) {
    let poles = edge_poles(world, PROFILE, 0);
    let ends = [poles[0], poles[poles.len() - 1]];
    for (rail, end) in RAILS.into_iter().zip(ends) {
        let gap = nearest_on_edge(world, rail, 0, &[end]).distances[0];
        assert!(gap < SAME_PLACE_CM, "{gap} cm from {end:?} to {rail:?}");
    }
}

#[then("both profile ends lie on the rails and the profile is twice as large")]
fn then_profile_on_rails_and_doubled(world: &mut BddWorld) {
    then_profile_ends_on_rails(world);
    let before = recall(world, CHORD)[0];
    let after = chord(world);
    assert!(
        (after - 2.0 * before).abs() < SAME_PLACE_CM,
        "chord of the profile: {before} cm before, {after} cm after"
    );
}

/// Distance in cm between the two ends of the profile.
fn chord(world: &BddWorld) -> f64 {
    let poles = edge_poles(world, PROFILE, 0);
    distance(poles[0], poles[poles.len() - 1])
}

#[then("the label moves and the measured value is unchanged")]
fn then_label_moved_value_same(world: &mut BddWorld) {
    let place = recall(world, LABEL_AT);
    assert_label_dragged(world, " mm", [place[0], place[1], place[2]]);
    // The status bar has the value also, until the next tool starts.
    let kept = recall(world, LOCATOR)[0];
    let shown = shown_with_unit(world, MM);
    assert!(
        !shown.is_empty() && shown.iter().all(|value| *value == kept),
        "expected {kept} mm, got {shown:?}"
    );
}

/// The numbers of the scenario are in the unit of the document, mm; the CVs are in cm.
#[given(regex = r#"^a curve whose CVs span (\d+(?:\.\d+)?) to (\d+(?:\.\d+)?) in X$"#)]
fn given_curve_cvs_span_x(world: &mut BddWorld, from_mm: f64, to_mm: f64) {
    let (x0, x1) = (from_mm / MM_IN_CM, to_mm / MM_IN_CM);
    let mid1 = x0 + (x1 - x0) / 3.0;
    let mid2 = x0 + 2.0 * (x1 - x0) / 3.0;
    create_cv_curve(
        world,
        "SpanCrvX",
        &[
            [x0, 0.0, 0.0],
            [mid1, 0.0, 0.0],
            [mid2, 0.0, 0.0],
            [x1, 0.0, 0.0],
        ],
    );
}

/// A "50" at another place of the window is not the pivot, thus only its field is read (#4405).
#[then(regex = r#"^the pivot X is (\d+(?:\.\d+)?)$"#)]
fn then_pivot_x(world: &mut BddWorld, expected: f64) {
    let [x, ..] = shown_pivot(world);
    assert!(
        (x - expected).abs() <= SAME_PLACE_MM,
        "expected the pivot X {expected} mm, got {x} mm"
    );
}

#[then(regex = r#"^it still shows (\d+(?:\.\d+)?)$"#)]
fn then_locator_still_shows(world: &mut BddWorld, expected: f64) {
    assert_value_shown(world, expected, MM);
}

#[when(
    regex = r#"^I set (?:the|a) pivot to "?(-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)"?$"#
)]
fn when_set_pivot_to(world: &mut BddWorld, x: f64, y: f64, z: f64) {
    ensure_pivot_surface(world);
    let values = [x, y, z].map(|value| format!("{value} mm"));
    let fields = ["Pivot X", "Pivot Y", "Pivot Z"];
    let entries: Vec<_> = fields
        .into_iter()
        .zip(values.iter().map(String::as_str))
        .collect();
    begin(world, "Surface.SetPivot");
    for (field, value) in entries {
        fill_field(world, field, value);
    }
    accept(world);
}

#[then(
    regex = r#"^subsequent rotations turn about (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?) (-?\d+(?:\.\d+)?)$"#
)]
fn then_rotations_turn_about(world: &mut BddWorld, x: f64, y: f64, z: f64) {
    let pivot = [x, y, z].map(|value| value / MM_IN_CM);
    fill_tool(world, "Rotate Transform", &[("Z Angle", "90 deg")]);
    assert_each_cv(world, |start| {
        let arm = turned(minus(start, pivot), 90.0);
        std::array::from_fn(|axis| pivot[axis] + arm[axis])
    });
}

#[when(regex = r#"^I rotate (?:its|the) local axes (?:by )?(\d+(?:\.\d+)?) degrees about Z$"#)]
fn when_rotate_local_axes_z(world: &mut BddWorld, deg: f64) {
    ensure_pivot_surface(world);
    begin(world, "Surface.LocalAxes");
    fill_field(world, "Local Axis Z", &format!("{deg} deg"));
    accept(world);
}

#[when("I place the part from the source points to the target points")]
fn when_place_part_source_to_target(world: &mut BddWorld) {
    place_part(world, &TARGETS);
}

/// The last target ends the tool, thus there is no OK.
fn place_part(world: &mut BddWorld, targets: &[Point3]) {
    start_named_tool(world, "Place Tool");
    pick_at(world, "Object", ON_SURFACE);
    for corner in SOURCES {
        pick_at(world, "From Points", corner);
    }
    click_ui_widget(world, "Next");
    for target in targets {
        show_field(world, "To Points");
        pick_at(world, "To Points", *target);
    }
}

#[then("placement is refused")]
fn then_placement_refused(world: &mut BddWorld) {
    assert_live_ui_text(world, "collinear");
    assert_each_cv(world, |start| start);
}

#[given("a profile curve and two rail curves it does not touch")]
fn given_profile_and_two_rails(world: &mut BddWorld) {
    add_profile_and_rails(world, 10.0, 12.0);
}

/// Add a profile along X with the chord `chord_cm`, and two rails along Y that are `gap_cm` apart
/// and that the profile does not touch.
fn add_profile_and_rails(world: &mut BddWorld, chord_cm: f64, gap_cm: f64) {
    let part = |t: f64| t * chord_cm;
    let profile = [
        [0.0, 0.0, 2.0],
        [part(0.3), 1.0, 2.0],
        [part(0.7), 1.0, 2.0],
        [chord_cm, 0.0, 2.0],
    ];
    create_cv_curve(world, PROFILE, &profile);
    for (rail, x) in RAILS.into_iter().zip([-1.0, gap_cm - 1.0]) {
        let line = [-3.0, -1.0, 1.0, 3.0].map(|y| [x, y, 0.0]);
        create_cv_curve(world, rail, &line);
    }
    remember(world, CHORD, &[chord_cm]);
}

#[given(
    regex = r#"^a profile whose end-chord is (\d+(?:\.\d+)?) mm and rails (\d+(?:\.\d+)?) mm apart$"#
)]
fn given_profile_chord_and_rails_apart(world: &mut BddWorld, chord_mm: f64, rail_mm: f64) {
    assert!(
        chord_mm > 0.0 && rail_mm > 0.0,
        "expected positive chord/rail, got ({chord_mm}, {rail_mm})"
    );
    add_profile_and_rails(world, chord_mm / MM_IN_CM, rail_mm / MM_IN_CM);
}

#[when("I transform the profile onto the rails")]
fn when_transform_profile_onto_rails(world: &mut BddWorld) {
    open_tool(world, TRANSFORM_CURVE);
    pick_profile_and_rails(world);
}

fn pick_profile_and_rails(world: &mut BddWorld) {
    for curve in [PROFILE, RAILS[0], RAILS[1]] {
        click_ui_widget(world, curve);
    }
    click_ui_widget(world, "OK");
}

#[when("I transform it with Rotate_Scale")]
fn when_transform_with_rotate_scale(world: &mut BddWorld) {
    open_tool(world, TRANSFORM_CURVE);
    set_open_choice(world, "Transform type", "Rotate_Scale");
    pick_profile_and_rails(world);
}

#[given(regex = r#"^a distance locator showing (\d+(?:\.\d+)?)$"#)]
fn given_distance_locator_showing(world: &mut BddWorld, val_mm: f64) {
    given_pivot_surface(world);
    let [start, _] = LOCATOR_ENDS;
    let end = [start[0] + val_mm / MM_IN_CM, start[1], start[2]];
    // The pointer stops at a full pixel, and only a point gives the exact distance.
    add_points(world, &[start, end]);
    measure_ends(world, [start, end]);
    assert_value_shown(world, val_mm, MM);
}

#[when(regex = r#"^I drag its label(?: aside)?$"#)]
fn when_drag_locator_label(world: &mut BddWorld) {
    let ends = recall(world, LOCATOR_AT);
    let place = [0, 1, 2].map(|axis| (ends[axis] + ends[axis + 3]) / 2.0);
    drag_label(world, " mm", place);
    remember(world, LABEL_AT, &place);
}
