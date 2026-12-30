// SPDX-License-Identifier: GPL-2.0-only
//! Tube flange, tubular offset, and panel gap along a curve on a panel. The application has none of
//! the three commands (#4304, review of #4453).

use crate::{
    steps::{
        advanced_surfacing::{
            audit::{
                collections::add_flat_patch,
                notes::{recall, remember},
            },
            edit_panel::set_open_choice,
            geometry_probe::{Point3, face_key, feature_id},
            joints::assert_tangent_to_others,
            shared::{add_named_feature, click_ui_widget, create_cv_curve},
            surfaces_ext::faces::{assert_on_model, edges_of, face_count},
            tool_picks::{accept, assert_value_refused, begin, edge_near, made, pick_edge_near},
            tool_windows::fill_field,
            visible_region::assert_drawn_at,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use serde_json::json;

const TUBE_FLANGE: &str = "Tube Flange";
const TUBULAR_OFFSET: &str = "Tubular Offset";
const PANEL_GAP: &str = "Panel Gap";
const PANEL: &str = "TubePanel1";
const CURVES: &str = "Curves";
/// The curve on the panel goes along X at this Y in cm. The panel has its edges at 0 and 10 cm.
const CURVE_Y: f64 = 8.0;
/// A place on the split curve of the fixture, at u = 0.8 and v = 0.5.
const FIXTURE_CURVE: Point3 = [7.8, 5.0, 1.0];

/// A flat panel in the XY plane with a curve on it, near its side at y = 10 cm.
fn add_panel_with_curve(world: &mut BddWorld) {
    add_flat_patch(world, PANEL, [0.0, 10.0], [0.0, 10.0]);
    let above = [0.0, 3.0, 7.0, 10.0].map(|x| [x, CURVE_Y, 2.0]);
    create_cv_curve(world, "SourceCurve", &above);
    let args = json!({
        "curve": { "featureId": feature_id(world, "SourceCurve") },
        "operation": "project",
        "surface": face_key(world, PANEL)
    });
    add_named_feature(world, "editCurve", args, "PanelCurve");
}

fn preview_on_curve(world: &mut BddWorld, tool: &str) {
    add_panel_with_curve(world);
    begin(world, tool);
    pick_edge_near(world, CURVES, [5.0, CURVE_Y, 0.0]);
}

#[given("a disposable curved panel with a curve-on-surface near its boundary is open")]
fn given_curved_panel_boundary_cos(world: &mut BddWorld) {
    add_panel_with_curve(world);
}

#[when("I create a tube flange on the curve with radius 2 mm and a flange 8 mm long")]
fn when_create_tube_flange_r2_l8(world: &mut BddWorld) {
    begin(world, TUBE_FLANGE);
    pick_edge_near(world, CURVES, [5.0, CURVE_Y, 0.0]);
    fill_field(world, "Radius", "2 mm");
    expect::widget_checked(world, &["Create Flange"], true);
    fill_field(world, "Length", "8 mm");
    accept(world);
}

/// The tube starts on the curve and is tangent to the panel, and the flange is tangent to it.
#[then(
    "a rolled tube starts exactly on the contact curve and a flange continues from its free edge"
)]
fn then_tube_and_flange_built(world: &mut BddWorld) {
    let flange = made(world);
    assert_eq!(face_count(world, &flange), 2, "one tube and one flange");
    assert_starts_on_curve(world, &flange);
    assert_tangent_to_others(world, &flange, 1);
}

fn assert_starts_on_curve(world: &BddWorld, name: &str) {
    let on_curve = |at: &Point3| (at[1] - CURVE_Y).abs() < 1e-3 && at[2].abs() < 1e-3;
    let edges = edges_of(world, name);
    let starts = edges.iter().any(|edge| edge.iter().all(on_curve));
    assert!(
        starts,
        "{name:?}: expected an edge on the curve, got {edges:?}"
    );
}

#[given("a tube flange preview")]
fn given_tube_flange_preview(world: &mut BddWorld) {
    preview_on_curve(world, TUBE_FLANGE);
}

#[when("I turn Create Flange off")]
fn when_turn_create_flange_off(world: &mut BddWorld) {
    click_ui_widget(world, "Create Flange");
    expect::widget_checked(world, &["Create Flange"], false);
    accept(world);
}

#[then("only the tube surface is built")]
fn then_only_tube_built(world: &mut BddWorld) {
    let tube = made(world);
    assert_eq!(face_count(world, &tube), 1, "surfaces of {tube:?}");
    assert_starts_on_curve(world, &tube);
}

#[given("Tubular Offset is active with Surface None and Radius 1.5 mm with trimming")]
fn given_tubular_offset_active(world: &mut BddWorld) {
    begin(world, TUBULAR_OFFSET);
    set_open_choice(world, "Surface", "None");
    fill_field(world, "Radius", "1.5 mm");
    set_open_choice(world, "Trim Type", "Automatic");
}

/// The step belongs to a tubular offset and to a panel gap. The two tools have the same selection.
#[when("I select the split curve-on-surface")]
fn when_select_split_cos(world: &mut BddWorld) {
    let curve = edge_near(world, FIXTURE_CURVE)[4];
    remember(world, "split-place", &curve);
    pick_edge_near(world, CURVES, FIXTURE_CURVE);
    accept(world);
}

/// At the split curve, the panel starts again 1.5 mm to each side along X.
#[then("the panel is trimmed leaving a 3 mm gap centred on the curve")]
fn then_panel_has_gap(world: &mut BddWorld) {
    assert_gap(world, 0.15);
}

/// The place on the curve is not drawn to `half` cm on each side, and the panel is drawn beside it.
fn assert_gap(world: &BddWorld, half: f64) {
    let at = recall(world, "split-place");
    let beside = |step: f64| [at[0] + step, at[1]];
    let inside = [beside(-half * 0.9), beside(0.0), beside(half * 0.9)];
    let outside = [beside(-half * 1.2), beside(half * 1.2)];
    assert_drawn_at(world, &made(world), &outside, &inside);
}

#[given("a tubular offset preview with Surface Groove")]
fn given_tubular_groove_preview(world: &mut BddWorld) {
    preview_on_curve(world, TUBULAR_OFFSET);
    set_open_choice(world, "Surface", "Groove");
}

#[given("a tubular offset along a curve on a surface")]
fn given_tubular_offset_on_curve(world: &mut BddWorld) {
    preview_on_curve(world, TUBULAR_OFFSET);
    fill_field(world, "Radius", "1.5 mm");
}

#[when("I enable Flip")]
fn when_enable_flip_tubular(world: &mut BddWorld) {
    click_ui_widget(world, "Flip");
    expect::widget_checked(world, &["Flip"], true);
    accept(world);
}

/// A groove is below the panel, thus the bead is above it.
#[then("the half-tube is built on the opposite side, forming a raised bead")]
fn then_bead_is_raised(world: &mut BddWorld) {
    let heights: Vec<f64> = edges_of(world, &made(world))
        .concat()
        .iter()
        .map(|p| p[2])
        .collect();
    let is_raised = heights.iter().all(|z| *z > -1e-3) && heights.iter().any(|z| *z > 0.01);
    assert!(is_raised, "expected a tube above z = 0, got {heights:?}");
}

#[when("I set Normal Offset to 5 mm")]
fn when_set_tubular_normal_offset(world: &mut BddWorld) {
    fill_field(world, "Normal Offset", "5 mm");
    accept(world);
}

/// The top and the bottom of the tube are one radius from its centre.
#[then("the tube centre lies 5 mm along the surface normal from the curve")]
fn then_tube_centre_is_offset(world: &mut BddWorld) {
    let [centre, radius] = [0.5, 0.15];
    assert_on_model(
        world,
        &[
            [5.0, CURVE_Y, centre + radius],
            [5.0, CURVE_Y, centre - radius],
        ],
    );
}

#[given("Panel Gap is active with Gap Position Centre line and Gap distance 4 mm")]
fn given_panel_gap_active(world: &mut BddWorld) {
    begin(world, PANEL_GAP);
    set_open_choice(world, "Gap Position", "Centre line");
    fill_field(world, "Gap distance", "4 mm");
}

#[given("a panel gap preview")]
fn given_panel_gap_preview(world: &mut BddWorld) {
    preview_on_curve(world, PANEL_GAP);
}

#[given("a panel gap preview with both flanges enabled")]
fn given_panel_gap_with_flanges(world: &mut BddWorld) {
    preview_on_curve(world, PANEL_GAP);
    expect::widget_checked(world, &["Primary Flange", "Secondary Flange"], true);
}

#[then("rolled edges are built on both sides with a 4 mm minimum gap centred on the curve")]
fn then_rolled_edges_4mm_gap(world: &mut BddWorld) {
    assert_gap(world, 0.2);
    assert_tangent_to_others(world, &made(world), 2);
}

#[when("I enable Closeout Flanges")]
fn when_enable_closeout_flanges(world: &mut BddWorld) {
    click_ui_widget(world, "Closeout Flanges");
    expect::widget_checked(world, &["Closeout Flanges"], true);
    accept(world);
}

/// Two rolled edges and two flanges have one more surface, below the curve and across the gap.
#[then("a ruled surface joins the bottom edges of the two flanges")]
fn then_closeout_joins_flanges(world: &mut BddWorld) {
    let gap = made(world);
    assert_eq!(face_count(world, &gap), 5, "surfaces of {gap:?}");
    let low = edges_of(world, &gap)
        .concat()
        .iter()
        .map(|p| p[2])
        .fold(f64::MAX, f64::min);
    assert_on_model(world, &[[5.0, CURVE_Y, low]]);
    assert!(low < 0.0, "expected flanges below the panel, got {low} cm");
}

#[when(regex = r"^I enter a section Radius of ([0-9.]+) mm$")]
fn when_enter_section_radius(world: &mut BddWorld, radius: String) {
    fill_field(world, "Radius", &format!("{radius} mm"));
}

#[then("the value is refused because the range is 0.1 to 100 mm")]
fn then_section_radius_refused(world: &mut BddWorld) {
    assert_value_refused(world, &["0.1", "100"]);
}
