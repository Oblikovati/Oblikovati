// SPDX-License-Identifier: GPL-2.0-only
//! Evaluation diagnostics and analysis steps (#4304).

use crate::steps::{
    advanced_surfacing::{
        audit::{
            collections::{add_flat_patch, add_level_patch},
            drawn_panels::{click_panel, look_down_at, pixel_of},
            notes::{recall, remember},
        },
        geometry_probe::{distance, dot, edge_samples, minus},
        nav_pick::view_pick::assert_picked,
        shared::{add_named_feature, click_ui_widget, start_named_tool},
        subd_mesh_ext::meshes::{add_mesh, grid},
        surfaces_ext::faces::add_box,
        tool_picks::{assert_value_refused, keep_features, new_features},
        tool_windows::{fill_field, open_tool},
    },
    drawing::frame_probe::pictures_at,
    expect,
    shell::live_controls::eventually,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use serde_json::json;

const DIAGNOSTIC_COLOUR: &str = "Diagnostic Color";
const ASSIGN: &str = "Assign Diagnostic Color as Hardware Shader";
const CHECK_MODEL: &str = "Check Model";
const CONTACT: &str = "Contact Analysis";
const DEVIATION: &str = "Deviation Map";
const HIGHLIGHTS: &str = "Highlights";
/// Panels side by side, with their diagnostic colour.
const COLOURED: [(&str, &str); 3] = [
    ("RedSrf1", "255 0 0"),
    ("RedSrf2", "255 0 0"),
    ("BlueSrf", "0 0 255"),
];
const CHECKED: &str = "CheckedSrf";
const PANEL: &str = "InteriorPanel";
const SCAN: &str = "ScanMesh";
const MEASURED: &str = "MeasuredSrf";

/// Add the first `count` coloured panels.
fn add_coloured(world: &mut BddWorld, count: usize) {
    for (index, (name, colour)) in COLOURED.iter().take(count).enumerate() {
        let start = 12.0 * index as f64;
        add_flat_patch(world, name, [start, start + 10.0], [0.0, 10.0]);
        open_tool(world, DIAGNOSTIC_COLOUR);
        fill_field(world, "Color", colour);
        click_panel(world, name);
        click_ui_widget(world, "OK");
    }
}

#[given("the diagnostic-colour plug-in is loaded and a surface has a diagnostic colour")]
fn given_diag_plugin_loaded_one_surface(world: &mut BddWorld) {
    add_coloured(world, 1);
}

#[given("three surfaces where two share a red diagnostic colour and one is blue")]
fn given_three_surfaces_two_red_one_blue(world: &mut BddWorld) {
    add_coloured(world, 3);
}

#[when(regex = r"^I assign (?:the diagnostic colour as its shader|diagnostic colours as shaders)$")]
fn when_assign_diag_colors_as_shaders(world: &mut BddWorld) {
    let count = shader_count(world) as f64;
    remember(world, "shader-count", &[count]);
    start_named_tool(world, ASSIGN);
    click_ui_widget(world, "OK");
}

fn shader_count(world: &BddWorld) -> usize {
    let client = world.client().expect("wire client");
    let listed = client.appearances().list().expect("appearances.list");
    listed.appearances.unwrap_or_default().len()
}

/// The tool made `count` shaders.
fn assert_shaders_made(world: &BddWorld, count: usize) {
    let before = recall(world, "shader-count")[0] as usize;
    assert_eq!(shader_count(world) - before, count, "shaders of the tool");
}

#[then("the surface's hardware shader uses its diagnostic colour")]
fn then_shader_uses_diag_color(world: &mut BddWorld) {
    assert_shaders_made(world, 1);
    assert_place_colour(world, [5.0, 5.0], Hue::Red);
}

#[then("two shaders are created and the two red surfaces share one")]
fn then_two_shaders_shared_red(world: &mut BddWorld) {
    assert_shaders_made(world, 2);
    for (x, colour) in [(5.0, Hue::Red), (17.0, Hue::Red), (29.0, Hue::Blue)] {
        assert_place_colour(world, [x, 5.0], colour);
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
enum Hue {
    Red,
    Green,
    Blue,
    Grey,
}

/// The channel that is clearly stronger than the others, or grey.
fn hue([red, green, blue]: [u8; 3]) -> Hue {
    let channels = [(red, Hue::Red), (green, Hue::Green), (blue, Hue::Blue)];
    let strongest = channels.into_iter().max_by_key(|(value, _)| *value);
    let (value, hue) = strongest.expect("three channels");
    let others = channels.iter().filter(|(_, other)| *other != hue);
    let next = others.map(|(value, _)| *value).max().unwrap_or_default();
    if value.saturating_sub(next) < 40 {
        return Hue::Grey;
    }
    hue
}

/// The view from the top shows the colour `expected` at the place `[x, y]` cm.
fn assert_place_colour(world: &mut BddWorld, [x, y]: [f64; 2], expected: Hue) {
    let at = [x, y, 0.0];
    look_down_at(world, at);
    let [left, top] = pixel_of(world, at);
    eventually("the colour of a place", || {
        let colour = pictures_at(world, &[[left - 2, top - 2, 4, 4]], 1)[0][0];
        let message = || format!("[{x}, {y}] cm: expected {expected:?}, got {colour:?}");
        (hue(colour) == expected).then_some(()).ok_or_else(message)
    });
}

/// The tip of a cone is an edge without a length, and its circles have knots of a high multiplicity.
#[given("a scene containing a surface with a multi-knot and a zero-length edge")]
fn given_scene_multiknot_and_zero_edge(world: &mut BddWorld) {
    let args = json!({
        "shape": "cone", "radius": "20 mm", "secondRadius": "0 mm", "height": "30 mm"
    });
    add_named_feature(world, "surfacePrimitive", args, CHECKED);
}

#[when("I run Check Model on all objects")]
fn when_run_check_model_all(world: &mut BddWorld) {
    open_tool(world, CHECK_MODEL);
    click_ui_widget(world, "Check");
}

#[then("the report lists both problems and identifies the affected surface")]
fn then_check_model_lists_both(world: &mut BddWorld) {
    expect::text_shown(world, &["Multi-Knot", "Zero Length Edge", CHECKED]);
}

#[given(regex = r"^a surface with a ([0-9.]+) mm edge and Short Edges on at ([0-9.]+)$")]
fn given_surface_short_edge(world: &mut BddWorld, edge_mm: f64, thresh_mm: f64) {
    add_level_patch(world, CHECKED, [[0.0, edge_mm / 10.0], [0.0, 5.0]], 0.0);
    open_tool(world, CHECK_MODEL);
    fill_field(world, "Short Edges", &thresh_mm.to_string());
    expect::widget_checked(world, &["Short Edges"], true);
}

#[when("I click Check")]
fn when_click_check(world: &mut BddWorld) {
    click_ui_widget(world, "Check");
}

#[then(regex = r"^the results list shows a Short Edge row with value ([0-9.]+)$")]
fn then_results_show_short_edge(world: &mut BddWorld, expected_mm: f64) {
    let value = expected_mm.to_string();
    eventually("the results list", || {
        let nodes = world.query_widgets().map_err(|cause| cause.to_string())?;
        let rows = nodes.iter().filter(|node| node.role == "list item");
        let rows: Vec<_> = rows.map(|row| row.name.clone()).collect();
        let is_short = |row: &String| row.contains("Short Edge") && row.contains(&value);
        let message = || format!("expected a Short Edge of {value} mm, got {rows:?}");
        rows.iter().any(is_short).then_some(()).ok_or_else(message)
    });
}

#[then("clicking the row selects the surface and marks the edge location")]
fn then_clicking_row_selects_and_marks(world: &mut BddWorld) {
    click_ui_widget(world, "Short Edge");
    expect::browser_rows(world, &[CHECKED], true);
    assert_picked(world, &[CHECKED]);
    expect::text_shown(world, &["Short Edge"]);
}

#[given("an interior panel with a sharp convex edge")]
fn given_panel_sharp_convex_edge(world: &mut BddWorld) {
    add_box(world, PANEL, [[0.0, 0.0, -10.0], [10.0; 3]]);
}

/// Start the analysis of the panel with the radius of the sphere and the smallest radius, in mm.
fn analyse_contact(world: &mut BddWorld, sphere: f64, smallest: f64) {
    open_tool(world, CONTACT);
    fill_field(world, "Sphere Radius", &sphere.to_string());
    fill_field(world, "Radius", &smallest.to_string());
    click_panel(world, PANEL);
    click_ui_widget(world, "OK");
}

#[when(
    regex = r"^I run contact analysis with a ([0-9.]+) mm sphere and a minimum radius of ([0-9.]+) mm$"
)]
fn when_run_contact_analysis(world: &mut BddWorld, diameter_mm: f64, min_r_mm: f64) {
    analyse_contact(world, diameter_mm / 2.0, min_r_mm);
}

/// The top of the box is flat in the middle, and its side is sharp.
#[then("the region around the sharp edge is marked as non-compliant")]
fn then_region_marked_non_compliant(world: &mut BddWorld) {
    assert_place_colour(world, [9.95, 5.0], Hue::Red);
    assert_not_red(world, [5.0, 5.0]);
}

fn assert_not_red(world: &mut BddWorld, [x, y]: [f64; 2]) {
    let [left, top] = pixel_of(world, [x, y, 0.0]);
    let colour = pictures_at(world, &[[left - 2, top - 2, 4, 4]], 1)[0][0];
    assert_ne!(hue(colour), Hue::Red, "[{x}, {y}] cm has {colour:?}");
}

/// The panel is a trough along Y with the radius `radius_mm` at its lowest place, X = 5 cm.
#[given(regex = r"^an interior panel with a ([0-9.]+) mm concave fillet$")]
fn given_panel_concave_fillet(world: &mut BddWorld, radius_mm: f64) {
    // The curvature at the middle of a quadratic with this corner is 1 / radius.
    let (half, depth) = (4.0, 8.0 / (radius_mm / 10.0));
    let row = |y: f64| [[5.0 - half, y, 0.0], [5.0, y, -depth], [5.0 + half, y, 0.0]];
    let args = json!({ "uCurves": [row(0.0), row(5.0), row(10.0)] });
    add_named_feature(world, "networkSurface", args, PANEL);
}

#[when(regex = r"^I set Sphere Radius ([0-9.]+) and Radius ([0-9.]+)$")]
fn when_set_contact_sphere_and_radius(world: &mut BddWorld, sphere_r: f64, min_r: f64) {
    analyse_contact(world, sphere_r, min_r);
}

#[then("the fillet region shows red where the sphere can reach it")]
fn then_fillet_shows_red(world: &mut BddWorld) {
    assert_place_colour(world, [5.0, 5.0], Hue::Red);
}

/// Start the map with its two distances in mm.
fn start_deviation_map(world: &mut BddWorld, acceptable: f64, ramp: f64) {
    open_tool(world, DEVIATION);
    fill_field(world, "Acceptable Distance", &acceptable.to_string());
    fill_field(world, "Ramp Distance", &ramp.to_string());
}

#[given(
    regex = r"^Deviation Map is active with Acceptable Distance ([0-9.]+) mm and Ramp Distance ([0-9.]+) mm$"
)]
fn given_deviation_map_active(world: &mut BddWorld, accept_mm: f64, ramp_mm: f64) {
    start_deviation_map(world, accept_mm, ramp_mm);
}

/// The mesh is on the surface at X = 0, and it goes 10 mm away from it at X = 10 cm.
#[when("I select the surface and then the mesh")]
fn when_select_surface_and_mesh(world: &mut BddWorld) {
    add_flat_patch(world, MEASURED, [0.0, 10.0], [0.0, 10.0]);
    let slope = |x: f64, _: f64| -x / 10.0;
    let scan = grid([0.0; 2], [10.0; 2], 20, slope, |_, _| true);
    add_mesh(world, SCAN, &scan);
    for name in [MEASURED, SCAN] {
        click_ui_widget(world, name);
    }
}

#[then(regex = r"^regions within ([0-9.]+) mm are shown as acceptable$")]
fn then_regions_acceptable(world: &mut BddWorld, mm: f64) {
    // The distance in mm is the place along X in cm.
    assert_place_colour(world, [mm / 2.0, 5.0], Hue::Green);
}

#[then(regex = r"^regions beyond ([0-9.]+) mm are shown in the saturated end colour$")]
fn then_regions_saturated(world: &mut BddWorld, mm: f64) {
    for x in [mm + 1.0, 9.5] {
        assert_place_colour(world, [x, 5.0], Hue::Red);
    }
}

#[then("a Ramp Distance not greater than Acceptable Distance is refused")]
fn then_ramp_not_greater_refused(world: &mut BddWorld) {
    let acceptable = expect::number_in_field(world, "Acceptable Distance");
    fill_field(world, "Ramp Distance", &acceptable.to_string());
    assert_value_refused(world, &["Ramp Distance"]);
}

#[given(
    "a coloured surface extending beyond the reference set by more than twice the Ramp Distance"
)]
fn given_surface_extending_beyond_ref(world: &mut BddWorld) {
    add_flat_patch(world, MEASURED, [0.0, 10.0], [0.0, 10.0]);
    add_level_patch(world, "ReferenceSrf", [[0.0, 5.0], [0.0, 10.0]], -0.01);
    start_deviation_map(world, 0.1, 1.0);
}

#[when("I build the deviation map")]
fn when_build_deviation_map(world: &mut BddWorld) {
    for name in [MEASURED, "ReferenceSrf"] {
        click_ui_widget(world, name);
    }
    click_ui_widget(world, "OK");
}

/// A hatched area has two greys, and the area with a distance has a colour.
#[then("those samples are drawn grey with hatching and a legend with band limits in mm is shown")]
fn then_hatched_grey_and_legend(world: &mut BddWorld) {
    assert_place_colour(world, [2.0, 5.0], Hue::Green);
    look_down_at(world, [8.0, 5.0, 0.0]);
    let [left, top] = pixel_of(world, [8.0, 5.0, 0.0]);
    let area = pictures_at(world, &[[left - 20, top - 20, 40, 40]], 40).remove(0);
    let is_grey = area.iter().all(|colour| hue(*colour) == Hue::Grey);
    let level = |colour: &[u8; 3]| colour[1];
    let levels = [area.iter().map(level).min(), area.iter().map(level).max()];
    let contrast = levels[1].zip(levels[0]).map_or(0, |(high, low)| high - low);
    assert!(
        is_grey && contrast > 20,
        "expected grey hatching, got {levels:?}"
    );
    expect::text_shown(world, &["0.1 mm", "1 mm"]);
}

#[given(regex = r"^Highlights is active with (\d+) lights$")]
fn given_highlights_active(world: &mut BddWorld, lights: usize) {
    open_tool(world, HIGHLIGHTS);
    fill_field(world, "Number of Lights", &lights.to_string());
    keep_features(world);
}

#[then("five highlight curves-on-surface are created on both patches")]
fn then_five_highlight_cos_created(world: &mut BddWorld) {
    let curves = new_features(world);
    // Each of the five lights makes one curve on each of the two patches.
    assert_eq!(curves.len(), 10, "highlight curves: {curves:?}");
}

/// Two curves of one light have different directions where they meet.
#[then("they show a visible kink where they cross the tangent-discontinuous edge")]
fn then_visible_kink_at_edge(world: &mut BddWorld) {
    let curves = new_features(world);
    let (first, second) = curves.split_at(curves.len() / 2);
    for (before, after) in first.iter().zip(second) {
        let [a, b] = [before, after].map(|name| edge_samples(world, name, 0, 21));
        let turn = turn_degrees([a[19], a[20]], [b[0], b[1]]);
        assert!(
            turn > 0.5,
            "{before:?} to {after:?}: a turn of {turn} degrees"
        );
    }
}

/// Angle between two directed segments.
fn turn_degrees(first: [[f64; 3]; 2], second: [[f64; 3]; 2]) -> f64 {
    let [a, b] = [first, second].map(|[start, end]| minus(end, start));
    let sizes = distance(first[0], first[1]) * distance(second[0], second[1]);
    (dot(a, b) / sizes).clamp(-1.0, 1.0).acos().to_degrees()
}

#[given("Visual is on")]
fn given_visual_is_on(world: &mut BddWorld) {
    open_tool(world, HIGHLIGHTS);
    click_ui_widget(world, "Visual");
    expect::widget_checked(world, &["Visual"], true);
}

#[then("Display Tolerance is disabled")]
fn then_display_tolerance_disabled(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Display Tolerance"], false);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_colour_has_the_hue_of_its_strongest_channel() {
        assert_eq!(hue([200, 40, 30]), Hue::Red);
        assert_eq!(hue([30, 160, 90]), Hue::Green);
        assert_eq!(hue([130, 128, 140]), Hue::Grey);
    }

    #[test]
    fn a_turn_is_the_angle_between_two_segments() {
        let along = [[0.0; 3], [1.0, 0.0, 0.0]];
        assert!(turn_degrees(along, along).abs() < 1e-6);
        let up = [[1.0, 0.0, 0.0], [1.0, 2.0, 0.0]];
        assert!((turn_degrees(along, up) - 90.0).abs() < 1e-9);
    }
}
