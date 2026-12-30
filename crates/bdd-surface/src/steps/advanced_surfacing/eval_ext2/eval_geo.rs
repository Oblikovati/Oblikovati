// SPDX-License-Identifier: GPL-2.0-only
//! Geometric evaluation steps (#4304).

use crate::steps::advanced_surfacing::{
    audit::drawn_panels::{click_panel, look_down_at},
    geometry_probe::{Point3, edge_samples, largest, nearest_on_surface},
    locator_text::{assert_label_at, assert_label_count, assert_value_shown},
    shared::{add_named_feature, click_ui_widget, start_named_tool},
    surfaces_ext::faces::{add_box, add_box_face},
    tool_picks::{keep_features, new_features},
    tool_windows::fill_field,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use serde_json::json;

const MASS: &str = "Mass Properties";
const MIN_MAX: &str = "Min/Max Curvature";
const PEDESTRIAN: &str = "Pedestrian Protection";
const BENT: &str = "BentSrf";
const HOOD: &str = "HoodSrf";
/// Size in cm of the box of 10 x 20 x 30 mm.
const BOX_CM: Point3 = [1.0, 2.0, 3.0];
const SQUARE_MM: &[&str] = &["mm²", "mm^2", "sq mm"];
const CUBIC_MM: &[&str] = &["mm³", "mm^3", "cu mm"];
/// Largest distance in cm from an impact curve to the hood.
const ON_HOOD_CM: f64 = 0.01;

#[given("a closed shell box 10 x 20 x 30 mm")]
fn given_closed_box(world: &mut BddWorld) {
    add_box(world, "MassBox", [[0.0; 3], BOX_CM]);
}

#[given("an open box shell missing one face")]
fn given_open_box(world: &mut BddWorld) {
    for index in 0..5 {
        add_box_face(world, "OpenBox", [[0.0; 3], BOX_CM], index);
    }
}

#[when(regex = r#"^I (?:evaluate|compute) mass properties$"#)]
fn when_compute_mass_properties(world: &mut BddWorld) {
    start_named_tool(world, MASS);
    click_ui_widget(world, "OK");
}

#[then(
    "the report gives volume 6000 cubic mm, surface area 2200 square mm and the box centre as centroid"
)]
fn then_mass_report_box(world: &mut BddWorld) {
    expect::text_shown(world, &["Volume", "Surface Area", "Centroid"]);
    assert_value_shown(world, 6000.0, CUBIC_MM);
    assert_value_shown(world, 2200.0, SQUARE_MM);
    for (axis, middle) in ["X", "Y", "Z"].into_iter().zip([5.0, 10.0, 15.0]) {
        let read = expect::number_in_field(world, &format!("Centroid {axis}"));
        assert!(
            (read - middle).abs() < 0.01,
            "centroid along {axis}: expected {middle} mm, got {read}"
        );
    }
}

/// The five faces have an area of 2200 mm² without the face of 10 x 20 mm.
#[then(r#"Surface Area is reported and Volume shows "open""#)]
fn then_open_shell_area_only(world: &mut BddWorld) {
    expect::text_shown(world, &["Surface Area", "Volume", "open"]);
    assert_value_shown(world, 2000.0, SQUARE_MM);
}

/// The surface is flat to X = 4 cm, and it goes up steeply from X = 6 cm.
#[given("a surface with one tight bend")]
fn given_surface_with_tight_bend(world: &mut BddWorld) {
    let profile = [[0.0, 0.0], [4.0, 0.0], [5.0, 0.0], [5.0, 1.0], [5.0, 5.0]];
    let row = |y: f64| profile.map(|[x, z]| [x, y, z]);
    let args = json!({ "uCurves": [row(0.0), row(5.0), row(10.0)] });
    add_named_feature(world, "networkSurface", args, BENT);
}

#[given("a sphere of radius 10")]
fn given_sphere_r10(world: &mut BddWorld) {
    let args = json!({ "shape": "sphere", "radius": "10 mm" });
    add_named_feature(world, "surfacePrimitive", args, BENT);
}

#[when(regex = r#"^I (?:evaluate min/max curvature|run Min/Max Curvature)$"#)]
fn when_eval_min_max_curvature(world: &mut BddWorld) {
    start_named_tool(world, MIN_MAX);
    click_panel(world, BENT);
    click_ui_widget(world, "OK");
}

#[then(
    "locators mark the point of maximum curvature at the bend and the point of minimum curvature"
)]
fn then_min_max_curvature_locators(world: &mut BddWorld) {
    look_down_at(world, [5.0, 5.0, 0.0]);
    assert_label_at(world, "Max", [5.0, 5.0, 0.0]);
    assert_label_count(world, "Min", 1);
}

#[then(r#"one locator labelled "constant" is placed"#)]
fn then_constant_curvature_locator(world: &mut BddWorld) {
    assert_label_count(world, "constant", 1);
}

/// The front of the vehicle goes up from the ground at Y = 0, and the hood goes back from it.
#[given(regex = r#"^a hood surface (?:with a ground reference|set with ground at 0)$"#)]
fn given_hood_surface(world: &mut BddWorld) {
    let profile = [[0.0, 20.0], [2.0, 70.0], [60.0, 90.0], [150.0, 110.0]];
    let row = |x: f64| profile.map(|[y, z]| [x, y, z]);
    let args = json!({ "uCurves": [row(-60.0), row(0.0), row(60.0)] });
    add_named_feature(world, "networkSurface", args, HOOD);
}

/// Evaluate the hood at each of the `heights` in mm.
fn evaluate_heights(world: &mut BddWorld, heights: &[f64]) {
    keep_features(world);
    for height in heights {
        start_named_tool(world, PEDESTRIAN);
        fill_field(world, "Ground Height", "0");
        fill_field(world, "Pedestrian Height", &height.to_string());
        click_panel(world, HOOD);
        click_ui_widget(world, "Evaluate");
    }
}

/// The standard distances for the head of a child and of an adult.
#[when("I evaluate pedestrian protection for the standard wrap-around distances")]
fn when_eval_standard_wad(world: &mut BddWorld) {
    evaluate_heights(world, &[1000.0, 1700.0, 2100.0]);
}

#[when(regex = r#"^I evaluate at Pedestrian Height (\d+(?:\.\d+)?) and again at (\d+(?:\.\d+)?)$"#)]
fn when_eval_two_pedestrian_heights(world: &mut BddWorld, first: f64, second: f64) {
    evaluate_heights(world, &[first, second]);
}

/// The tool made `count` curves on the hood, and each one is behind the curve before it.
fn assert_impact_curves(world: &mut BddWorld, count: usize) {
    let curves = new_features(world);
    assert_eq!(curves.len(), count, "impact curves: {curves:?}");
    let mut front = f64::MIN;
    for name in curves {
        let line = edge_samples(world, &name, 0, 11);
        let (gap, _) = nearest_on_surface(world, HOOD, &line);
        assert!(gap <= ON_HOOD_CM, "{name:?} is {gap} cm away from the hood");
        let depths: Vec<f64> = line.iter().map(|point| point[1]).collect();
        let nearest = -largest(&depths.iter().map(|y| -y).collect::<Vec<_>>());
        assert!(
            nearest > front,
            "{name:?} starts at {nearest} cm, not behind {front} cm"
        );
        front = largest(&depths);
    }
}

#[then("lines marking the wrap-around distances and the head-impact zone are created on the hood")]
fn then_wad_lines_created(world: &mut BddWorld) {
    assert_impact_curves(world, 3);
}

#[then("two impact curves bound the head-impact zone")]
fn then_two_impact_curves(world: &mut BddWorld) {
    assert_impact_curves(world, 2);
}
