// SPDX-License-Identifier: GPL-2.0-only
//! Steps of the Display menu: Bounding Box, Display Control, Draw Precision, Draw Style, Hide
//! Unselected and Invisible (#4304).

use crate::steps::advanced_surfacing::{
    audit::{
        collections::{
            add_centred_patch, add_flat_patch, body_box, create_set_of_panels, find_collection,
        },
        drawn_panels::{area_at, assert_drawn, click_panel, click_place, look_down_at},
        notes::{recall, remember},
    },
    domain_checks::create_keypoint_line,
    drawn_marks::{assert_marks, line_width, remember_places},
    edit_panel::set_open_choice,
    geometry_probe::{Point3, edge_samples, gaps, largest},
    nav_pick::view_pick::{assert_reported, pick_all},
    shared::{add_named_feature, click_ui_widget, start_named_tool},
    surfaces_ext::surface_results::{
        SIDE_CURVES, assert_follows_boundary, create_surface_from_boundaries, lift_first_side,
    },
    tool_windows::{fill_tool, open_tool, set_checked},
};
use crate::steps::{drawing::frame_probe::pictures_at, expect};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use serde_json::json;

const DIAMOND: &str = "DiamondSrf";
/// A place in cm on an edge of the bounding box, and away from the diamond.
const ON_BOX: Point3 = [1.5, 0.0, 0.0];
const IN_DIAMOND: Point3 = [5.0, 5.0, 0.0];
/// The step "a picked surface" makes this surface.
const PICKED: &str = "Srf1";
/// The step "a templated surface" makes this surface.
const TEMPLATED: &str = "TemplatedSrf1";
const PANELS: [&str; 5] = ["Panel1", "Panel2", "Panel3", "Panel4", "Panel5"];
const GROUP: &str = "PanelGroup";
const PRECISION: &str = "Increase Draw Precision";
const TOLERANCE: &str = "Wireframe Chord Tolerance";
const CURVED: &str = "CoarseCylinder";
const STYLED: &str = "StyledLine";
const DRIVEN: &str = "DrivenSrf";

/// Add a flat square that stands on one corner, thus its bounding box has empty corners, and its
/// sides are not parallel to the rows of pixels.
fn add_diamond(world: &mut BddWorld) {
    let row = |x: f64, y: f64| [0.0, 2.5, 5.0].map(|step| [x + step, y + step, 0.0]);
    let args = json!({ "uCurves": [row(5.0, 0.0), row(2.5, 2.5), row(0.0, 5.0)] });
    add_named_feature(world, "networkSurface", args, DIAMOND);
}

#[given("a heavy picked surface")]
fn given_heavy_picked_surface(world: &mut BddWorld) {
    add_diamond(world);
    remember_places(world, DIAMOND, &[IN_DIAMOND]);
    pick_all(world, &[DIAMOND]);
}

#[when("I switch it to bounding box")]
fn when_switch_to_bounding_box(world: &mut BddWorld) {
    start_named_tool(world, "Bounding Box");
}

#[then("only its bounding box is drawn")]
fn then_only_bbox_drawn(world: &mut BddWorld) {
    assert_marks(world, DIAMOND, &[IN_DIAMOND], true);
    assert!(line_width(world, ON_BOX) > 0, "no line at {ON_BOX:?} cm");
}

#[given("a surface in bounding-box display")]
fn given_surface_in_bbox_display(world: &mut BddWorld) {
    given_heavy_picked_surface(world);
    when_switch_to_bounding_box(world);
    pick_all(world, &[]);
}

#[when("I click on its box edge")]
fn when_click_box_edge(world: &mut BddWorld) {
    look_down_at(world, ON_BOX);
    click_place(world, ON_BOX);
}

#[then("the surface is picked")]
fn then_surface_is_picked(world: &mut BddWorld) {
    assert_reported(world, &[DIAMOND]);
}

/// The middle and the four corners of the flat surface `name`. The hull goes through the corners.
fn corners(world: &BddWorld, name: &str) -> [Point3; 5] {
    let [low, high] = body_box(world, name);
    let middle = std::array::from_fn(|axis| (low[axis] + high[axis]) / 2.0);
    let at = |x: [f64; 3], y: [f64; 3]| [x[0], y[1], low[2]];
    [
        middle,
        at(low, low),
        at(high, low),
        at(high, high),
        at(low, high),
    ]
}

fn keep_corners(world: &mut BddWorld, name: &str) {
    let places = corners(world, name);
    remember_places(world, name, &places[1..]);
}

fn assert_corner_marks(world: &mut BddWorld, name: &str, is_new: bool) {
    let places = corners(world, name);
    assert_marks(world, name, &places[1..], is_new);
}

#[when("I show CVs and hulls through Display Control")]
fn when_show_cvs_and_hulls(world: &mut BddWorld) {
    show_for(world, PICKED, &[PICKED], &["CVs", "Hulls"]);
}

/// Pick `picked`, and show only the `wanted` parts of it. The outline of a picked surface hides
/// its hull, thus no surface of `compared` is picked in the pictures before and after.
fn show_for(world: &mut BddWorld, picked: &str, compared: &[&str], wanted: &[&str]) {
    pick_all(world, &[]);
    for name in compared {
        keep_corners(world, name);
    }
    pick_all(world, &[picked]);
    open_tool(world, "Display Control");
    set_open_choice(world, "Scope", "Active");
    for part in ["CVs", "Hulls"] {
        set_checked(world, part, wanted.contains(&part));
    }
    click_ui_widget(world, "OK");
    pick_all(world, &[]);
}

#[then("the surface's CVs and hulls are drawn")]
fn then_cvs_and_hulls_drawn(world: &mut BddWorld) {
    assert_corner_marks(world, PICKED, true);
}

#[given("two surfaces with one picked")]
fn given_two_surfaces_one_picked(world: &mut BddWorld) {
    add_panels(world, 2);
    pick_all(world, &PANELS[..1]);
}

#[when("I show Hulls with Scope Active")]
fn when_show_hulls_scope_active(world: &mut BddWorld) {
    show_for(world, PANELS[0], &PANELS[..2], &["Hulls"]);
}

#[then("only the picked surface shows its hull")]
fn then_only_picked_shows_hull(world: &mut BddWorld) {
    assert_corner_marks(world, PANELS[0], true);
    assert_corner_marks(world, PANELS[1], false);
}

/// Shape of the surface, and the tolerance that the window shows.
#[given("a coarsely drawn curved surface")]
fn given_coarsely_drawn_surface(world: &mut BddWorld) {
    let args = json!({ "shape": "cylinder", "radius": "50 mm", "height": "20 mm" });
    add_named_feature(world, "surfacePrimitive", args, CURVED);
    let outline = edge_samples(world, CURVED, 0, 21).concat();
    remember(world, "curved-outline", &outline);
    open_tool(world, "Draw Precision");
    let tolerance = expect::number_in_field(world, TOLERANCE);
    remember(world, "draw-tolerance", &[tolerance]);
}

#[when("I increase draw precision")]
#[when("I choose Increase Draw Precision")]
fn when_increase_draw_precision(world: &mut BddWorld) {
    start_named_tool(world, PRECISION);
}

#[then("its outline and shading look smoother and the geometry is unchanged")]
fn then_smoother_geometry_unchanged(world: &mut BddWorld) {
    let before = recall(world, "draw-tolerance")[0];
    let after = expect::number_in_field(world, TOLERANCE);
    assert!(
        after < before,
        "{TOLERANCE}: {before} before, {after} after"
    );
    let outline = recall(world, "curved-outline");
    let points: Vec<Point3> = outline.chunks(3).map(|p| [p[0], p[1], p[2]]).collect();
    let change = largest(&gaps(&edge_samples(world, CURVED, 0, 21), &points));
    assert!(change < 1e-9, "the outline moved by {change} cm");
}

#[given(regex = r"^Wireframe Chord Tolerance ([0-9.]+)$")]
fn given_wireframe_chord_tolerance(world: &mut BddWorld, tol: f64) {
    add_centred_patch(world, "BasePatch");
    fill_tool(world, "Draw Precision", &[(TOLERANCE, &tol.to_string())]);
}

#[then(regex = r"^the tolerance becomes ([0-9.]+)$")]
fn then_tolerance_becomes(world: &mut BddWorld, expected: f64) {
    open_tool(world, "Draw Precision");
    let shown = expect::number_in_field(world, TOLERANCE);
    assert!(
        (shown - expected).abs() < 1e-6,
        "{TOLERANCE}: expected {expected}, got {shown}"
    );
}

#[given("default draw style")]
fn given_default_draw_style(world: &mut BddWorld) {
    create_keypoint_line(world, STYLED, [-5.0, 0.0, 0.0], [5.0, 0.0, 0.0]);
    let width = line_width(world, [0.0; 3]);
    assert!(width > 0, "expected a line in the view");
    remember(world, "line-width", &[width as f64]);
}

#[when("I set curves to a thicker line width")]
fn when_set_curves_thicker(world: &mut BddWorld) {
    fill_tool(world, "Draw Style", &[("Curve Line Width", "4")]);
}

#[then("curves are drawn thicker")]
fn then_curves_drawn_thicker(world: &mut BddWorld) {
    let before = recall(world, "line-width")[0];
    let after = line_width(world, [0.0; 3]) as f64;
    assert!(
        after > before,
        "width in pixels: {before} before, {after} after"
    );
}

#[when("I set the Reference colour to blue")]
fn when_set_reference_color_blue(world: &mut BddWorld) {
    fill_tool(world, "Draw Style", &[("Reference Color", "0 0 255")]);
}

#[then("the templated surface is drawn in blue")]
fn then_templated_surface_drawn_blue(world: &mut BddWorld) {
    let middle = corners(world, TEMPLATED)[0];
    look_down_at(world, middle);
    let area = area_at(world, middle);
    let [red, green, blue] = pictures_at(world, &[area], 1)[0][0];
    let others = red.max(green);
    assert!(
        blue > others.saturating_add(40),
        "expected blue, got {:?}",
        [red, green, blue]
    );
}

/// Add `count` panels of 10 cm in a row, with a free space of 5 cm between them.
fn add_panels(world: &mut BddWorld, count: usize) {
    for (index, panel) in PANELS.iter().take(count).enumerate() {
        let start = 15.0 * index as f64;
        add_flat_patch(world, panel, [start, start + 10.0], [0.0, 10.0]);
    }
}

#[given("one picked surface among five")]
fn given_one_picked_among_five(world: &mut BddWorld) {
    add_panels(world, 5);
    pick_all(world, &PANELS[..1]);
}

#[given("a group with two surfaces where one is picked")]
fn given_group_with_two_surfaces_one_picked(world: &mut BddWorld) {
    create_set_of_panels(world, GROUP, &PANELS[..2]);
    pick_all(world, &PANELS[..1]);
}

#[when("I hide unselected surfaces")]
fn when_hide_unselected_surfaces(world: &mut BddWorld) {
    start_named_tool(world, "Hide Unselected");
}

/// The first panel is drawn, and the others up to `count` are not.
fn assert_only_first_drawn(world: &mut BddWorld, count: usize) {
    for (index, panel) in PANELS.iter().take(count).enumerate() {
        assert_drawn(world, panel, index == 0);
    }
}

#[then("only the picked surface remains visible")]
fn then_only_picked_remains_visible(world: &mut BddWorld) {
    assert_only_first_drawn(world, 5);
}

#[then("the picked surface and its group stay visible and the other surface is hidden")]
fn then_picked_and_group_visible_other_hidden(world: &mut BddWorld) {
    assert_only_first_drawn(world, 2);
    assert!(find_collection(world, GROUP).visible, "{GROUP} is hidden");
}

#[when("I choose Invisible")]
fn when_choose_invisible(world: &mut BddWorld) {
    start_named_tool(world, "Invisible");
}

#[then("the surface is no longer drawn or pickable")]
fn then_surface_not_drawn_or_pickable(world: &mut BddWorld) {
    assert_drawn(world, PICKED, false);
    click_panel(world, PICKED);
    assert_reported(world, &[]);
}

#[given("a surface committed in the Model Browser from a curve")]
fn given_surface_built_with_history_from_curve(world: &mut BddWorld) {
    create_surface_from_boundaries(world, DRIVEN);
}

#[when("I make the curve invisible and then move it")]
fn when_make_curve_invisible_and_move(world: &mut BddWorld) {
    click_ui_widget(world, SIDE_CURVES[0]);
    start_named_tool(world, "Invisible");
    lift_first_side(world);
}

#[then("the surface updates")]
fn then_surface_updates(world: &mut BddWorld) {
    assert_follows_boundary(world, DRIVEN);
}

#[given("a shaded model with jagged edges")]
fn given_shaded_model_jagged(world: &mut BddWorld) {
    add_diamond(world);
}

#[when("I toggle shaded anti-alias on")]
fn when_toggle_shaded_aa_on(world: &mut BddWorld) {
    start_named_tool(world, "Shaded Anti-Alias");
}

#[then("shaded edges are smoothed")]
fn then_shaded_edges_smoothed(world: &mut BddWorld) {
    expect::widget_checked(world, &["Shaded Anti-Alias"], true);
}

#[given(regex = r"^the GPU supports at most (\d+) samples$")]
fn given_gpu_max_samples(world: &mut BddWorld, max_samples: u32) {
    open_tool(world, "Display Preferences");
    expect::text_shown(world, &[&format!("Maximum samples {max_samples}")]);
}

#[when(regex = r"^I choose (\d+) samples$")]
fn when_choose_aa_samples(world: &mut BddWorld, requested: u32) {
    for label in ["Samples", &requested.to_string()] {
        click_ui_widget(world, label);
    }
    click_ui_widget(world, "Apply");
}

#[then(regex = r"^(\d+) samples are used and a warning is shown once$")]
fn then_samples_used_and_warning_once(world: &mut BddWorld, expected: u32) {
    expect::field_value(world, "Samples", &expected.to_string());
    let nodes = world.query_widgets().expect("query AccessKit widgets");
    let warnings = nodes
        .iter()
        .filter(|node| node.name.contains("samples are not available"));
    assert_eq!(warnings.count(), 1, "warnings about the samples");
}
