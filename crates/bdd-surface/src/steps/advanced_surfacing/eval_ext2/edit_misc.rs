// SPDX-License-Identifier: GPL-2.0-only
//! Miscellaneous surface editing steps (#4304).

use crate::steps::advanced_surfacing::{
    audit::{
        collections::{add_centred_patch, add_flat_patch, body_box},
        drawn_panels::{click_panel, look_down_at, pixel_of},
        notes::{recall, remember},
    },
    drawn_marks::{assert_marks_here, remember_marks_here},
    edit_panel::set_open_choice,
    eval::blackbox::{tap_named_key, type_ui_text},
    geometry_probe::{Point3, distance, feature_body, surface_at},
    nav_pick::view_pick::drag_places,
    primary::skin::{add_crowned_skin, assert_crowned_skin_open},
    shared::{add_named_feature, click_ui_widget, start_named_tool},
    surfaces_ext::surface_results::delete_feature_named,
    tool_picks::made,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use serde_json::json;

const EDITED: &str = "EditedSrf";
const QUERY: &str = "Query Edit";
/// Middle in cm of the edited surface.
const MIDDLE: Point3 = [5.0, 5.0, 0.0];
/// Parameters of the middle of each side of a surface.
const SIDES: [[f64; 2]; 4] = [[0.0, 0.5], [1.0, 0.5], [0.5, 0.0], [0.5, 1.0]];

/// Point and unit normal at the middle of each side, one after the other.
fn side_poses(world: &BddWorld) -> Vec<f64> {
    let poses = SIDES.map(|uv| surface_at(world, EDITED, uv));
    let numbers = poses.iter().flat_map(|(point, normal)| [point, normal]);
    numbers.flatten().copied().collect()
}

#[given("a surface with Initial boundary constraint Position And Tangent")]
fn given_surface_tangent_boundary(world: &mut BddWorld) {
    add_flat_patch(world, EDITED, [0.0, 10.0], [0.0, 10.0]);
    start_named_tool(world, "Object Editor");
    set_open_choice(world, "Initial boundary constraint", "Position And Tangent");
    click_panel(world, EDITED);
    let sides = side_poses(world);
    remember(world, "sides", &sides);
}

#[when(regex = r#"^I drag an interior handle (\d+(?:\.\d+)?) mm$"#)]
fn when_drag_interior_handle(world: &mut BddWorld, by_mm: f64) {
    look_down_at(world, MIDDLE);
    drag_places(world, MIDDLE, [MIDDLE[0] + by_mm / 10.0, MIDDLE[1], 0.0]);
}

#[then("the surface edges keep their position and tangent")]
fn then_surface_edges_keep_pos_tangent(world: &mut BddWorld) {
    let moved = distance(surface_at(world, EDITED, [0.5, 0.5]).0, MIDDLE);
    assert!(moved > 0.05, "expected a moved interior, got {moved} cm");
    let [before, after] = [recall(world, "sides"), side_poses(world)];
    let is_kept = before.iter().zip(&after).all(|(a, b)| (a - b).abs() < 1e-4);
    assert!(is_kept, "sides: expected {before:?}, got {after:?}");
}

/// The numbers of isoparms that the scenarios of Patch Precision expect.
const ISOPARMS: [u8; 2] = [4, 5];
/// The surface "BasePatch" goes from -6 cm to 6 cm along X and along Y.
const PATCH_SIDE: f64 = 12.0;

/// The places in cm on the curves of constant X of a surface with one span, and the places between
/// them. All are between its first two curves of constant Y.
fn isoparm_places(count: u8) -> [Vec<Point3>; 2] {
    let step = PATCH_SIDE / f64::from(count);
    let along = |steps: f64| steps * step - PATCH_SIDE / 2.0;
    let curves = (1..count).map(|index| [along(f64::from(index)), along(0.5), 0.0]);
    let between = (0..count).map(|index| [along(f64::from(index) + 0.5), along(0.5), 0.0]);
    [curves.collect(), between.collect()]
}

/// Add the surface, and keep its picture without isoparms.
fn add_surface_without_isoparms(world: &mut BddWorld) {
    add_centred_patch(world, "BasePatch");
    look_down_at(world, [0.0; 3]);
    for count in ISOPARMS {
        let [curves, between] = isoparm_places(count);
        remember_marks_here(world, &format!("curves-{count}"), &curves);
        remember_marks_here(world, &format!("between-{count}"), &between);
    }
}

/// The view shows the label and the curves of `count` isoparms, and nothing between them.
fn assert_isoparms(world: &mut BddWorld, count: u8) {
    expect::text_shown(world, &[&format!("{count} isoparms per span")]);
    let [curves, between] = isoparm_places(count);
    assert_marks_here(world, &format!("curves-{count}"), &curves, true);
    assert_marks_here(world, &format!("between-{count}"), &between, false);
}

/// Answer the prompt of the Patch Precision tool for the surface "BasePatch".
fn enter_patch_precision(world: &mut BddWorld, entry: &str) {
    start_named_tool(world, "Patch Precision");
    click_ui_widget(world, "BasePatch");
    type_ui_text(world, entry);
    tap_named_key(world, "Return");
}

#[given("a surface showing one isoparm per span")]
fn given_surface_one_isoparm(world: &mut BddWorld) {
    add_surface_without_isoparms(world);
    enter_patch_precision(world, "1");
    let corners = body_box(world, "BasePatch").concat();
    remember(world, "patch-box", &corners);
}

#[given(regex = r#"^a surface with patch precision (\d+)$"#)]
fn given_surface_patch_precision(world: &mut BddWorld, n: u8) {
    add_surface_without_isoparms(world);
    enter_patch_precision(world, &n.to_string());
}

#[when(regex = r#"^I increase its patch precision to (\d+)$"#)]
fn when_increase_patch_precision(world: &mut BddWorld, n: u8) {
    enter_patch_precision(world, &n.to_string());
}

#[when(regex = r#"^I enter REL (\d+)$"#)]
fn when_enter_rel_precision(world: &mut BddWorld, delta: u8) {
    enter_patch_precision(world, &format!("REL {delta}"));
}

#[then("four isoparms are drawn per span and the surface geometry is unchanged")]
fn then_four_isoparms_unchanged(world: &mut BddWorld) {
    assert_isoparms(world, 4);
    let corners = body_box(world, "BasePatch").concat();
    assert_eq!(
        corners,
        recall(world, "patch-box"),
        "corners of the surface"
    );
}

#[then(regex = r#"^the surface shows (\d+) isoparms per span$"#)]
fn then_surface_shows_n_isoparms(world: &mut BddWorld, expected: u8) {
    assert_isoparms(world, expected);
}

#[given("a skin surface committed in the Model Browser")]
fn given_skin_with_history(world: &mut BddWorld) {
    add_crowned_skin(world);
}

#[given("a surface is present")]
fn given_surface_present(world: &mut BddWorld) {
    add_centred_patch(world, "BasePatch");
}

#[given("a surface with no construction history")]
fn given_surface_no_history(world: &mut BddWorld) {
    add_flat_patch(world, EDITED, [0.0, 10.0], [0.0, 10.0]);
    let key = feature_body(world, EDITED).key;
    let args = json!({ "bodyKey": key });
    add_named_feature(world, "convertToBaseFeature", args, "BaseSrf");
    // The source has the same place, and a click must not find it.
    delete_feature_named(world, EDITED);
}

#[when("I query edit it")]
fn when_query_edit(world: &mut BddWorld) {
    start_named_tool(world, QUERY);
    let skin = made(world);
    click_panel(world, &skin);
}

/// The alternate pick is a click with the right button.
#[when("I query it with the alternate pick")]
fn when_query_alternate_pick(world: &mut BddWorld) {
    start_named_tool(world, QUERY);
    let [low, high] = body_box(world, "BasePatch");
    let middle = std::array::from_fn(|axis| (low[axis] + high[axis]) / 2.0);
    look_down_at(world, middle);
    let clicked = world.right_click_at(pixel_of(world, middle));
    clicked.unwrap_or_else(|e| panic!("right-click the surface at {middle:?} cm: {e}"));
}

#[when("I left-click it with Query Edit")]
fn when_left_click_query_edit(world: &mut BddWorld) {
    start_named_tool(world, QUERY);
    click_panel(world, "BaseSrf");
}

#[then("the skin options open with the surface's stored settings and its input curves highlighted")]
fn then_skin_options_open(world: &mut BddWorld) {
    assert_crowned_skin_open(world);
}

#[then("its degree, spans and other geometric information are reported")]
fn then_geo_info_reported(world: &mut BddWorld) {
    expect::panel_open(world, &["Information"], true);
    // BasePatch is flat, goes through three points along each side, and has a side of 120 mm.
    let rows = [
        ("Object", "Surface"),
        ("Degree U", "2"),
        ("Degree V", "2"),
        ("Spans U", "1"),
        ("Spans V", "1"),
        ("Area", "14400.0000 mm²"),
    ];
    for (label, value) in rows {
        expect::field_value(world, label, value);
    }
}
