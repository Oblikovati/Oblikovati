// SPDX-License-Identifier: GPL-2.0-only
//! Class-A surface boundary and continuity steps (#4304).

use crate::steps::advanced_surfacing::{
    audit::{collections::add_level_patch, drawn_panels::look_down_at},
    domain_checks::create_keypoint_line,
    drawn_marks::{StationMark, assert_station_mark},
    edit_panel::{options_of, set_open_choice},
    eval::blackbox::{ensure_part_doc, failed_feature},
    geometry_probe::Point3,
    locator_text::{DEGREES, assert_label_at, assert_value_shown},
    shared::{add_named_feature, click_ui_widget, exec_cmd, start_named_tool},
    tool_picks::pick_at,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use serde_json::json;

const BADGES: &str = "Edge Continuity Badges";
/// The continuity of the free curve, and the one of the surface edge, in the order of the picks.
const FREE_BOUNDARY: &str = "Boundary 1 Continuity";
const SURFACE_BOUNDARY: &str = "Boundary 2 Continuity";
/// Ends in cm of the free curve.
const FREE_LINE: [Point3; 2] = [[0.0, -3.0, 0.0], [10.0, -3.0, 0.0]];
/// Places along X in cm where two strips meet.
const BORDERS: [f64; 2] = [5.0, 10.0];

#[given(
    "a Class-A surface tool that accepts boundaries is active in the dockable Properties panel"
)]
fn given_class_a_tool_active(world: &mut BddWorld) {
    create_keypoint_line(world, "FreeBoundary", FREE_LINE[0], FREE_LINE[1]);
    add_level_patch(world, "BoundarySrf", [[0.0, 10.0], [-12.0, -6.0]], 0.0);
    exec_cmd(world, "Surface.BoundaryPatch");
    expect::panel_open(world, &["Boundary Patch"], true);
}

#[when("I select a free curve as one boundary and a surface edge as another")]
fn when_select_free_curve_and_surface_edge(world: &mut BddWorld) {
    let on_edge = [5.0, -6.0, 0.0];
    for at in [[5.0, FREE_LINE[0][1], 0.0], on_edge] {
        pick_at(world, "Edges or Profile", at);
    }
    click_ui_widget(world, "Continuity per Boundary");
}

#[then("the free-curve boundary offers only G0 Position, Implied Tangent and Implied Curvature")]
fn then_free_curve_offers_only(world: &mut BddWorld) {
    let offered = options_of(world, FREE_BOUNDARY);
    let expected = ["G0 Position", "Implied Tangent", "Implied Curvature"];
    assert_eq!(offered, expected, "{FREE_BOUNDARY}");
}

#[then("the surface-edge boundary offers at least G0 Position, G1 Tangent and G2 Curvature")]
fn then_surface_edge_offers_at_least(world: &mut BddWorld) {
    let offered = options_of(world, SURFACE_BOUNDARY);
    let has = |option: &&str| offered.iter().any(|name| name == option);
    let expected = ["G0 Position", "G1 Tangent", "G2 Curvature"];
    assert!(
        expected.iter().all(has),
        "{SURFACE_BOUNDARY}: expected {expected:?}, got {offered:?}"
    );
}

/// The Boundary Patch makes a G3 side at a surface, thus this list has it. No tool can continue a
/// free curve with G3.
#[then("G3 Curvature is offered only by tools that support it")]
fn then_g3_offered_only_by_supporting_tools(world: &mut BddWorld) {
    let offers_g3 = |options: Vec<String>| options.iter().any(|name| name.starts_with("G3"));
    assert!(!offers_g3(options_of(world, FREE_BOUNDARY)));
    assert!(offers_g3(options_of(world, SURFACE_BOUNDARY)));
    set_open_choice(world, SURFACE_BOUNDARY, "G3 Curvature");
}

/// The first two strips are tangent, and the third one has a slope of 3 degrees.
#[given(
    "a surface tool result is previewed with Edge Continuity Badges enabled in Live Diagnostics"
)]
fn given_surface_tool_preview_with_continuity_check(world: &mut BddWorld) {
    let slope = 3.0_f64.to_radians().tan();
    let height = |x: f64| (x - BORDERS[1]).max(0.0) * slope;
    for (name, x0) in [
        ("StripA", 0.0),
        ("StripB", BORDERS[0]),
        ("StripC", BORDERS[1]),
    ] {
        add_strip(world, name, x0, height);
    }
    start_named_tool(world, BADGES);
}

/// Add a strip with a width of 5 cm from `x0` along X. Z is `height` at each X.
fn add_strip(world: &mut BddWorld, name: &str, x0: f64, height: impl Fn(f64) -> f64) {
    let row = |y: f64| [x0, x0 + 2.5, x0 + 5.0].map(|x| [x, y, height(x)]);
    let args = json!({ "uCurves": [row(0.0), row(5.0), row(10.0)] });
    add_named_feature(world, "networkSurface", args, name);
}

#[when("the requested continuity is achieved on a boundary")]
fn when_requested_continuity_achieved(world: &mut BddWorld) {
    set_open_choice(world, "Requested Continuity", "G1");
}

#[then("that boundary displays locators indicating the achieved level")]
fn then_boundary_displays_locators(world: &mut BddWorld) {
    look_down_at(world, [BORDERS[0], 5.0, 0.0]);
    assert_label_at(world, "G1", [BORDERS[0], 5.0, 0.0]);
}

/// The badge of the second border has its own words with the angle, thus it needs no color.
#[then(
    "a boundary that misses the requested level is flagged distinctly from one that achieves it, not by color alone"
)]
fn then_missing_boundary_flagged_distinctly(world: &mut BddWorld) {
    assert_label_at(world, "misses G1", [BORDERS[1], 5.0, 0.0]);
    assert_value_shown(world, 3.0, DEGREES);
}

#[then(regex = r#"^its status reads "([^"]+)" with the reason "([^"]+)"$"#)]
fn then_status_reads_with_reason(world: &mut BddWorld, status: String, reason: String) {
    assert!(
        status.eq_ignore_ascii_case("failed to build"),
        "unsupported feature status {status:?}: expected \"failed to build\""
    );
    let failed = failed_feature(world);
    assert!(
        failed
            .health
            .to_ascii_lowercase()
            .contains(&reason.to_ascii_lowercase()),
        "feature {:?} health {:?}: expected the reason {reason:?}",
        failed.name,
        failed.health
    );
}

#[given("Explicit Control is off in Class-A Structure")]
fn given_explicit_control_off(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[then("the continuity check reports G2 failures with their numeric deviation")]
fn then_continuity_check_reports_g2_failures(world: &mut BddWorld) {
    start_named_tool(world, BADGES);
    expect::text_shown(world, &["misses G2", "%"]);
}

/// The border is straight at one end, and its curvature increases to the other end. Both sides are
/// tangent there, thus G2 is correct only at the straight end.
#[given("a blend whose G2 check fails at some stations")]
fn given_blend_g2_fails_some_stations(world: &mut BddWorld) {
    add_strip(world, "StationA", 0.0, |_| 0.0);
    let row = |y: f64| [[5.0, y, 0.0], [7.5, y, 0.0], [10.0, y, y / 10.0]];
    let args = json!({ "uCurves": [row(0.0), row(5.0), row(10.0)] });
    add_named_feature(world, "networkSurface", args, "StationB");
    start_named_tool(world, BADGES);
    set_open_choice(world, "Requested Continuity", "G2");
}

/// The mark is a drawing without a name, thus the step reads its shape in the picture.
#[then("each failing station shows a hollow triangle with its percentage deviation")]
fn then_failing_station_hollow_triangle(world: &mut BddWorld) {
    let worst = [BORDERS[0], 10.0, 0.0];
    look_down_at(world, worst);
    assert_label_at(world, "%", worst);
    assert_station_mark(world, worst, StationMark::HollowTriangle);
}

#[then("each passing station shows a filled circle")]
fn then_passing_station_filled_circle(world: &mut BddWorld) {
    let straight = [BORDERS[0], 0.0, 0.0];
    look_down_at(world, straight);
    assert_station_mark(world, straight, StationMark::FilledCircle);
}
