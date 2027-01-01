// SPDX-License-Identifier: GPL-2.0-only
//! Steps of the Cross Section Editor. The user fills its window, and the steps read the lines that
//! the view draws (#4405).

use crate::{
    steps::{
        advanced_surfacing::{
            audit::{
                collections::add_flat_patch,
                drawn_panels::{look_down_at, pixel_of},
                saved_planes::create_plane,
            },
            domain_checks::save_close_and_reopen_active_part,
            edit_panel::show_field,
            geometry_probe::{Point3, distance, edge_samples, nearest_on_surface},
            nav_pick::view_pick::pick_place_with,
            section_lines::{assert_lines, has_line},
            shared::{
                add_named_feature, click_ui_widget, ensure_part_doc, list_model_features,
                submit_line,
            },
            surfaces_ext::faces::add_box,
            tool_picks::begin,
            tool_windows::{fill_field, open_tool, set_checked},
            transform::known_patch::{cvs, flat_patch, on_surface},
        },
        expect,
        shell::live_controls::click,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{Point, Vector},
    wire::SetCameraArgs,
};
use serde_json::json;

const EDITOR: &str = "Cross Section Editor";
const BODY: &str = "CrossSectionBody";
/// The size in cm of the shaded body. Its lowest corner is at the origin.
const SIZE: Point3 = [20.0, 20.0, 2.0];
/// The panel from -8 to 8 cm in X and Y that most groups cut.
const HALF_CM: f64 = 8.0;
/// Half of the length in cm of the panel that is longer than the typed range.
const LONG_CM: f64 = 60.0;
/// The ends in cm of the typed range: 500 mm.
const RANGE_CM: f64 = 50.0;
/// A row that no Y section goes through.
const ROW_CM: f64 = 0.5;
const PLANE_COUNT: usize = 10;
/// Largest distance in cm between a section and its curve: 0.01 mm.
const TOLERANCE_CM: f64 = 1e-3; // tol:approx
const PROMOTED_STEP_CM: f64 = 2.0;

/// Fill a field of the open window. The window is longer than the screen.
fn fill(world: &mut BddWorld, field: &str, value: &str) {
    show_field(world, field);
    fill_field(world, field, value);
}

fn check(world: &mut BddWorld, field: &str, is_on: bool) {
    show_field(world, field);
    set_checked(world, field, is_on);
}

/// Apply shows the sections, and OK closes the window, which covers a part of the view.
fn apply_and_close(world: &mut BddWorld) {
    click_ui_widget(world, "Apply");
    click_ui_widget(world, "OK");
    expect::dialog_open(world, false);
}

fn add_panel(world: &mut BddWorld) {
    let side = [-HALF_CM, HALF_CM];
    add_flat_patch(world, BODY, side, side);
}

/// Each multiple of `step` between the sides of the panel.
fn multiples(step: f64) -> Vec<f64> {
    let last = (HALF_CM / step).ceil() as i32 - 1;
    (-last..=last)
        .map(|index| f64::from(index) * step)
        .collect()
}

fn assert_row(world: &mut BddWorld, y: f64, places: &[f64]) {
    let ends = [-1.0, 1.0].map(|side| [side * (HALF_CM + 0.5), y, 0.0]);
    let places: Vec<Point3> = places.iter().map(|x| [*x, y, 0.0]).collect();
    assert_lines(world, ends, &places);
}

fn assert_column(world: &mut BddWorld, x: f64, places: &[f64]) {
    let ends = [-1.0, 1.0].map(|side| [x, side * (HALF_CM + 0.5), 0.0]);
    let places: Vec<Point3> = places.iter().map(|y| [x, *y, 0.0]).collect();
    assert_lines(world, ends, &places);
}

/// A new window shows bodies with shading.
#[given("a shaded body")]
fn given_shaded_body(world: &mut BddWorld) {
    add_box(world, BODY, [[0.0; 3], SIZE]);
}

#[when("I create cross sections every 50 mm along X")]
fn when_create_sections_along_x(world: &mut BddWorld) {
    open_tool(world, EDITOR);
    check(world, "X Sections", true);
    fill(world, "X Step", "50 mm");
    click_ui_widget(world, "OK");
}

/// A section goes around the body, thus the camera also sees its line on the lower side.
#[then("section lines are drawn on the body")]
fn then_section_lines_drawn(world: &mut BddWorld) {
    let y = SIZE[1] / 2.0;
    look_down_at(world, [SIZE[0] / 2.0, y, SIZE[2]]);
    let heights = [0.0, SIZE[2]];
    let places = [5.0, 10.0, 15.0].map(|x| heights.map(|z| [x, y, z]));
    let ends = [[-1.0, y, SIZE[2]], [SIZE[0] + 1.0, y, SIZE[2]]];
    assert_lines(world, ends, &places.concat());
}

#[given("visual cross sections exist on a surface")]
fn given_visual_sections(world: &mut BddWorld) {
    add_panel(world);
    open_tool(world, EDITOR);
    fill(world, "X Step", "20 mm");
    click_ui_widget(world, "OK");
    look_down_at(world, [0.0; 3]);
    assert_row(world, ROW_CM, &multiples(PROMOTED_STEP_CM));
}

#[when("I promote them")]
fn when_promote(world: &mut BddWorld) {
    open_tool(world, EDITOR);
    show_field(world, "Promote");
    click_ui_widget(world, "Promote");
    expect::status(world, &["Promote: 7 curves"]);
}

/// Each curve is at the place of one section, on the surface, and has its full length.
#[then("one NURBS curve per section is created within tolerance")]
fn then_one_curve_per_section(world: &mut BddWorld) {
    let features = list_model_features(world).into_iter();
    let curves: Vec<_> = features.filter(|it| it.name != BODY).collect();
    let mut places = Vec::new();
    for curve in curves {
        let points = edge_samples(world, &curve.name, 0, 9);
        let (gap, _) = nearest_on_surface(world, BODY, &points);
        assert!(
            gap <= TOLERANCE_CM,
            "{:?} is {gap} cm from the surface",
            curve.name
        );
        let x = points[0][0];
        let is_flat = points.iter().all(|at| (at[0] - x).abs() <= TOLERANCE_CM);
        let length = distance(points[0], points[8]);
        let is_full = (length - 2.0 * HALF_CM).abs() <= TOLERANCE_CM;
        assert!(
            is_flat && is_full,
            "{:?}: expected a section, got {points:?}",
            curve.name
        );
        places.push(x);
    }
    places.sort_by(f64::total_cmp);
    let wanted = multiples(PROMOTED_STEP_CM);
    let is_near = |(a, b): (&f64, &f64)| (a - b).abs() <= TOLERANCE_CM;
    let is_same = places.len() == wanted.len() && places.iter().zip(&wanted).all(is_near);
    assert!(is_same, "expected curves at {wanted:?}, got {places:?}");
}

#[given(
    "a cross-section group with X sections every 10 mm, Y sections every 20 mm and Z sections disabled"
)]
fn given_group_with_x_and_y(world: &mut BddWorld) {
    ensure_part_doc(world);
    open_tool(world, EDITOR);
    for (axis, step) in [("X", "10 mm"), ("Y", "20 mm"), ("Z", "3 mm")] {
        check(world, &format!("{axis} Sections"), axis != "Z");
        fill(world, &format!("{axis} Step"), step);
    }
}

#[when("I apply the group to a surface")]
fn when_apply_group(world: &mut BddWorld) {
    add_panel(world);
    apply_and_close(world);
    look_down_at(world, [0.0; 3]);
}

#[then("X sections are drawn every 10 mm and Y sections every 20 mm")]
fn then_x_and_y_have_own_spacing(world: &mut BddWorld) {
    assert_row(world, ROW_CM, &multiples(1.0));
    assert_column(world, ROW_CM, &multiples(2.0));
}

/// A Z section is level, thus only a surface with a slope shows it as a line. The other sections of
/// this surface stay in the list of expected lines.
#[then("no Z sections are drawn")]
fn then_no_z_sections(world: &mut BddWorld) {
    let slope = 0.25;
    let corner = |x: f64, y: f64| [x, y + 30.0, slope * x + 0.1];
    let side = [-4.2, 0.0, 4.2];
    let rows = side.map(|y| side.map(|x| corner(x, y)));
    add_named_feature(
        world,
        "networkSurface",
        json!({ "uCurves": rows }),
        "SlopedPanel",
    );
    look_down_at(world, [0.0, 30.0, 0.0]);
    let y = 30.0 + ROW_CM;
    let ends = [-4.6, 4.6].map(|x| [x, y, slope * x + 0.1]);
    let places: Vec<Point3> = (-4..=4)
        .map(f64::from)
        .map(|x| [x, y, slope * x + 0.1])
        .collect();
    assert_lines(world, ends, &places);
}

#[given("a cross-section group with X sections every 10 mm and automatic range on")]
fn given_group_with_automatic_range(world: &mut BddWorld) {
    add_flat_patch(world, BODY, [-LONG_CM, LONG_CM], [-5.0, 5.0]);
    open_tool(world, EDITOR);
    check(world, "X Sections", true);
    fill(world, "X Step", "10 mm");
    check(world, "X Automatic Range", true);
    click_ui_widget(world, "Apply");
}

#[when("I turn automatic range off and set start -500 mm and end 500 mm")]
fn when_type_range(world: &mut BddWorld) {
    check(world, "X Automatic Range", false);
    fill(world, "X Start", "-500 mm");
    fill(world, "X End", "500 mm");
    apply_and_close(world);
}

/// The view at each end of the range shows the last lines and the surface beside them.
#[then("X sections are drawn only between -500 mm and 500 mm")]
fn then_sections_are_in_range(world: &mut BddWorld) {
    for side in [-1.0, 1.0] {
        let end = side * RANGE_CM;
        look_down_at(world, [end, 0.0, 0.0]);
        let places: Vec<Point3> = (0..=6)
            .map(|index| [end - side * f64::from(index), ROW_CM, 0.0])
            .collect();
        let ends = [end - side * 6.5, end + side * 6.5].map(|x| [x, ROW_CM, 0.0]);
        assert_lines(world, ends, &places);
    }
}

/// The place in cm and the turn about Z in radians of each picked plane.
fn picked_planes() -> Vec<[f64; 2]> {
    let planes = (0..PLANE_COUNT).map(|index| index as f64);
    planes
        .map(|index| [1.4 * index - 6.3, (4.0 * index - 18.0).to_radians()])
        .collect()
}

#[given("a cross-section group built from 10 picked planes")]
fn given_group_of_picked_planes(world: &mut BddWorld) {
    for [x, turn] in picked_planes() {
        let (sine, cosine) = turn.sin_cos();
        let axes = [[-sine, cosine, 0.0], [0.0, 0.0, 1.0]];
        create_plane(world, [x, 0.0, 0.0], axes, true);
    }
    let features = list_model_features(world).into_iter();
    let names: Vec<String> = features.map(|it| it.name).collect();
    open_tool(world, EDITOR);
    check(world, "X Sections", false);
    for name in names {
        click(world, "tree item", &name);
    }
    expect::status(world, &["Planes: 10"]);
}

/// The lines of two rows give the place and the direction of each plane.
#[then("one section is drawn for each of the 10 planes at its own point and normal")]
fn then_each_picked_plane_has_a_section(world: &mut BddWorld) {
    for y in [-ROW_CM, 3.0] {
        let places = picked_planes().into_iter();
        let places: Vec<f64> = places.map(|[x, turn]| x - y * turn.tan()).collect();
        assert_row(world, y, &places);
    }
}

#[given("a cross-section group with radial planes enabled and the axis-aligned sections disabled")]
fn given_radial_group(world: &mut BddWorld) {
    ensure_part_doc(world);
    open_tool(world, EDITOR);
    for axis in ["X", "Y", "Z"] {
        check(world, &format!("{axis} Sections"), false);
    }
    check(world, "Radial Planes", true);
    fill(world, "Radial Step", "30 deg");
}

/// Each line goes through the origin, where the axis is: the rows at both sides of it show this.
#[then("the sections lie on planes that share one axis")]
fn then_sections_share_an_axis(world: &mut BddWorld) {
    for y in [-3.0, 2.0] {
        let turns = [30.0_f64, 60.0, 90.0, 120.0, 150.0];
        let places = turns.map(|turn| y * turn.to_radians().cos() / turn.to_radians().sin());
        assert_row(world, y, &places);
    }
    assert_column(
        world,
        3.0,
        &[-3.0_f64, -1.0, 0.0, 1.0, 3.0].map(|part| match part.abs() {
            3.0 => part.signum() * 3.0 * 3.0_f64.sqrt(),
            1.0 => part * 3.0_f64.sqrt(),
            _ => 0.0,
        }),
    );
}

const SAVED: [(&str, &str); 6] = [
    ("Name", "Body X"),
    ("X Step", "10 mm"),
    ("X Start", "-500 mm"),
    ("X End", "500 mm"),
    ("Curvature Scale", "2"),
    ("Curvature Samples", "20"),
];
const SWITCHES: [(&str, bool); 7] = [
    ("X Sections", true),
    ("X Automatic Range", false),
    ("Y Sections", false),
    ("Z Sections", false),
    ("Picked Planes", false),
    ("Radial Planes", false),
    ("Show Curvature", true),
];

#[given(
    "a cross-section group named \"Body X\" with X sections every 10 mm from -500 mm to 500 mm, curvature scale 2 and 20 curvature samples"
)]
fn given_group_body_x(world: &mut BddWorld) {
    add_panel(world);
    open_tool(world, EDITOR);
    for (field, is_on) in SWITCHES {
        check(world, field, is_on);
    }
    for (field, value) in SAVED {
        fill(world, field, value);
    }
    apply_and_close(world);
}

#[then(
    "the group \"Body X\" is listed with the same enabled axes, step, range, curvature scale and curvature samples"
)]
fn then_group_is_the_same(world: &mut BddWorld) {
    open_tool(world, EDITOR);
    expect::field_value(world, "Group", "Body X");
    for (field, value) in SAVED {
        show_field(world, field);
        expect::field_value(world, field, value);
    }
    for (field, is_on) in SWITCHES {
        show_field(world, field);
        expect::widget_checked(world, &[field], is_on);
    }
}

/// The place in cm above which the CV goes up, and how far the surface goes up there. The patch has
/// one span of degree 3, and each of the two weights of the CV is 4/9.
const LIFTED: [f64; 2] = [2.0, 2.0];
const LIFT_MM: f64 = 30.0;

fn lifted_place() -> Point3 {
    [LIFTED[0], LIFTED[1], LIFT_MM / 10.0 * 16.0 / 81.0]
}

/// The camera looks from the side, and a section goes through `at` when `is_drawn`.
fn assert_section_through(world: &mut BddWorld, at: Point3, is_drawn: bool) {
    look_from_side(world);
    let [x, y] = pixel_of(world, at);
    let found = has_line(world, [x - 2, y - 2, 5, 5]);
    assert_eq!(found, is_drawn, "section line at {at:?} cm");
}

/// Look along X, thus a section that is square to X shows its height.
fn look_from_side(world: &mut BddWorld) {
    let camera = SetCameraArgs {
        eye: Point {
            x: -26.0,
            y: 2.0,
            z: 4.0,
        },
        target: Point {
            x: 2.0,
            y: 2.0,
            z: 0.0,
        },
        up: Vector {
            x: 0.0,
            y: 0.0,
            z: 1.0,
        },
        fov: std::f64::consts::FRAC_PI_4,
        ..Default::default()
    };
    let client = world.client().expect("wire client");
    let set = client.view().set_camera(&camera);
    set.unwrap_or_else(|e| panic!("view.setCamera({camera:?}): {e}"));
    world.settle_input();
}

#[given("a cross-section group is applied to a surface and the document was saved and reopened")]
fn given_applied_group_reopened(world: &mut BddWorld) {
    flat_patch(world, 4, 2.0, [0.0; 3]);
    open_tool(world, EDITOR);
    fill(world, "X Step", "20 mm");
    apply_and_close(world);
    save_close_and_reopen_active_part(world);
    assert_section_through(world, [LIFTED[0], LIFTED[1], 0.0], true);
}

#[when("I move a control vertex of the surface")]
fn when_lift_control_vertex(world: &mut BddWorld) {
    let (places, width) = cvs(world);
    pick_place_with(world, "Pick CV", places[width + 1]);
    begin(world, "Surface.MoveCvNormal");
    submit_line(world, &LIFT_MM.to_string());
    expect::status(world, &["Move CV Normal: 1 moved"]);
    click_ui_widget(world, "OK");
}

#[then("the section lines on that surface are recomputed")]
fn then_sections_follow_surface(world: &mut BddWorld) {
    let lifted = lifted_place();
    let surface = on_surface(world, &[lifted])[0];
    assert!(
        distance(surface, lifted) < TOLERANCE_CM,
        "the surface is at {surface:?}"
    );
    assert_section_through(world, lifted, true);
    assert_section_through(world, [LIFTED[0], LIFTED[1], 0.0], false);
}
