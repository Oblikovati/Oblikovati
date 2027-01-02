// SPDX-License-Identifier: GPL-2.0-only
//! Tube flange and tubular offset along a curve on a panel. The application has no tubular offset
//! (#4304, review of #4453).

use crate::{
    steps::{
        advanced_surfacing::{
            audit::{
                collections::add_flat_patch,
                notes::{recall, remember},
            },
            edit_panel::{set_open_choice, show_field},
            geometry_probe::{Point3, face_key},
            joints::assert_body_tangent,
            shared::{add_named_feature, click_ui_widget},
            surfaces_ext::{
                faces::{assert_on_model, edges_of},
                panel_gaps::{GAP_CURVES, SPLIT_PLACE},
                panel_settings::{
                    Setting::{On, Size},
                    enter_settings,
                },
                rolled_bodies::{common_edge, edges_of_body, new_surfaces},
            },
            tool_picks::{accept, begin, edge_near, made, pick_edge_near},
            tool_windows::{fill_field, set_checked},
            visible_region::assert_drawn_at,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::wire::BodyInfo;
use serde_json::json;

const TUBE_FLANGE: &str = "Tube Flange";
const TUBULAR_OFFSET: &str = "Tubular Offset";
const PANEL: &str = "TubePanel1";
const CURVES: &str = "Curves";
/// The curve on the panel goes along X at this Y in cm. The panel has its edges at 0 and 10 cm.
pub(super) const CURVE_Y: f64 = 8.0;
/// A place on the split curve of the fixture, at u = 0.8 and v = 0.5.
const FIXTURE_CURVE: Point3 = [7.8, 5.0, 1.0];

/// A flat panel in the XY plane with a curve on it, near its side at y = 10 cm.
fn add_panel_with_curve(world: &mut BddWorld) {
    add_flat_patch(world, PANEL, [0.0, 10.0], [0.0, 10.0]);
    let points = [0.0, 5.0, 10.0].map(|x| [x, CURVE_Y, 0.0]);
    let surface = json!({ "referenceKey": face_key(world, PANEL) });
    let args = json!({ "surface": surface, "points": points });
    add_named_feature(world, "curveOnSurface", args, "PanelCurve");
}

fn preview_on_curve(world: &mut BddWorld, tool: &str) {
    preview_with(world, tool, CURVES);
}

/// Make a panel with a curve, start `tool`, and pick the curve into the selection `field`.
///
/// # Example
/// `preview_with(world, "Tube Flange", "Curves");`
pub(super) fn preview_with(world: &mut BddWorld, tool: &str, field: &str) {
    add_panel_with_curve(world);
    begin(world, tool);
    pick_edge_near(world, field, [5.0, CURVE_Y, 0.0]);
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
    enter_settings(world, &[On("Create Flange"), Size("Length", "8 mm")]);
    accept(world);
}

#[when("I create a tube flange on the curve with Create Flange on")]
fn when_create_tube_with_flange(world: &mut BddWorld) {
    begin(world, TUBE_FLANGE);
    pick_edge_near(world, CURVES, [5.0, CURVE_Y, 0.0]);
    enter_settings(world, &[On("Create Flange")]);
    accept(world);
}

/// The tube starts on the curve and is tangent to the panel, and the flange is tangent to it.
#[then(
    "a rolled tube starts exactly on the contact curve and a flange continues from its free edge"
)]
fn then_tube_and_flange_built(world: &mut BddWorld) {
    let [tube, flange] = new_surfaces(world);
    assert_starts_on_curve(world, &tube);
    assert_body_tangent(world, &tube, 2);
    common_edge(world, &tube, &flange);
    assert_body_tangent(world, &flange, 1);
}

fn assert_starts_on_curve(world: &BddWorld, tube: &BodyInfo) {
    let on_curve = |at: &Point3| (at[1] - CURVE_Y).abs() < 1e-3 && at[2].abs() < 1e-3;
    let edges = edges_of_body(world, tube);
    let starts = edges.iter().any(|edge| edge.iter().all(on_curve));
    assert!(starts, "expected an edge on the curve, got {edges:?}");
}

#[given("a tube flange preview")]
fn given_tube_flange_preview(world: &mut BddWorld) {
    preview_on_curve(world, TUBE_FLANGE);
}

#[when("I turn Create Flange off")]
fn when_turn_create_flange_off(world: &mut BddWorld) {
    show_field(world, "Create Flange");
    set_checked(world, "Create Flange", false);
    accept(world);
}

#[then("only the tube surface is built")]
fn then_only_tube_built(world: &mut BddWorld) {
    let [tube] = new_surfaces(world);
    assert_starts_on_curve(world, &tube);
    assert_body_tangent(world, &tube, 1);
}

#[given("Tubular Offset is active with Surface None and Radius 1.5 mm with trimming")]
fn given_tubular_offset_active(world: &mut BddWorld) {
    begin(world, TUBULAR_OFFSET);
    set_open_choice(world, "Surface", "None");
    fill_field(world, "Radius", "1.5 mm");
    set_open_choice(world, "Trim Type", "Automatic");
}

/// The step belongs to a tubular offset and to a panel gap. The gap has two selections of curves.
#[when(regex = "^I select the split curve-on-surface(?: and build)?$")]
fn when_select_split_cos(world: &mut BddWorld) {
    let curve = edge_near(world, FIXTURE_CURVE)[4];
    remember(world, SPLIT_PLACE, &curve);
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let is_gap = nodes.iter().any(|node| node.name == GAP_CURVES);
    let field = if is_gap { GAP_CURVES } else { CURVES };
    show_field(world, field);
    pick_edge_near(world, field, FIXTURE_CURVE);
    accept(world);
}

/// At the split curve, the panel starts again 1.5 mm to each side along X.
#[then("the panel is trimmed leaving a 3 mm gap centred on the curve")]
fn then_panel_has_gap(world: &mut BddWorld) {
    let [x, y, _] = recall(world, SPLIT_PLACE)[..] else {
        panic!("the split curve: expected a place with three coordinates");
    };
    let beside = |steps: &[f64]| steps.iter().map(|step| [x + step, y]).collect::<Vec<_>>();
    let (outside, inside) = (beside(&[-0.18, 0.18]), beside(&[-0.13, 0.0, 0.13]));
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
