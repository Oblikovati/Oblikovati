// SPDX-License-Identifier: GPL-2.0-only
//! Boolean operations, stitch, and unstitch of closed shells. The application has the Boolean
//! operations in the Combine panel, and it has no unstitch (#4304, review of #4453).

use crate::{
    steps::{
        advanced_surfacing::{
            assertions::live_bodies,
            audit::collections::add_level_patch,
            geometry_probe::Point3,
            shared::{
                add_named_feature, assert_live_ui_text, click_ui_widget, list_model_features,
            },
            surfaces_ext::faces::{add_cube, add_cube_faces, edges_of, only_body, volume_of},
            tool_picks::{
                accept, assert_nothing_made, begin, made, pick_at, pick_from_corner,
                pick_from_low_corner,
            },
            tool_windows::{fill_field, set_checked},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::json::EmptyObject;
use serde_json::json;

const COMBINE: &str = "Modify.Combine";
const SHELL_STITCH: &str = "Surface.ShellStitch";
const BOX_FACES: &str = "BoxFace";
/// Side of a shell in cm, when the text of the scenario gives no size.
const SIDE_CM: f64 = 10.0;

/// Shell B has its lowest corner in the middle of shell A.
#[given("two overlapping closed shells A and B")]
fn given_overlapping_shells(world: &mut BddWorld) {
    add_cube(world, "ShellA", [0.0; 3], SIDE_CM);
    add_cube(world, "ShellB", [5.0; 3], SIDE_CM);
}

#[given("two closed box shells 50 mm apart")]
fn given_shells_apart(world: &mut BddWorld) {
    add_cube(world, "ShellA", [0.0; 3], SIDE_CM);
    add_cube(world, "ShellB", [SIDE_CM + 5.0, 0.0, 0.0], SIDE_CM);
}

#[given("a 50 mm box shell A containing a 10 mm box shell B")]
fn given_shell_in_shell(world: &mut BddWorld) {
    add_cube(world, "ShellA", [0.0; 3], 5.0);
    add_cube(world, "ShellB", [2.0; 3], 1.0);
}

/// Each shell shares 4 x 9 x 9 cm with the next one, and the first one is away from the last one.
#[given("three overlapping closed box shells are selected")]
fn given_three_overlapping_shells(world: &mut BddWorld) {
    for (name, step) in [("ShellA", 0.0), ("ShellB", 1.0), ("ShellC", 2.0)] {
        add_cube(world, name, [6.0 * step, step, step], SIDE_CM);
    }
}

/// A place on the top side of each shell that no other shell covers.
fn visible_place(world: &BddWorld, name: &str) -> Point3 {
    let ends = edges_of(world, name).concat();
    let low: Point3 = std::array::from_fn(|i| ends.iter().map(|p| p[i]).fold(f64::MAX, f64::min));
    let high = ends.iter().map(|p| p[2]).fold(f64::MIN, f64::max);
    let from_corner = if name == "ShellA" { 1.0 } else { 9.0 };
    [low[0] + from_corner, low[1] + from_corner, high]
}

/// Combine shell A with the other shells by the choice `operation`, and leave the panel open.
fn combine(world: &mut BddWorld, operation: &str) {
    let features = list_model_features(world);
    let shells = ["ShellA", "ShellB", "ShellC"].into_iter();
    let shells: Vec<&str> = shells
        .filter(|name| features.iter().any(|f| f.name == *name))
        .collect();
    begin(world, COMBINE);
    for (index, name) in shells.into_iter().enumerate() {
        let field = if index == 0 { "Base" } else { "Toolbody" };
        pick_shell(world, field, name);
    }
    click_ui_widget(world, operation);
    expect::radio_chosen(world, operation);
}

/// A shell inside another one is not in the view, thus the user takes it from the browser.
fn pick_shell(world: &mut BddWorld, field: &str, name: &str) {
    let is_hidden = name == "ShellB" && edges_of(world, name)[0][0][2] < 3.5;
    if is_hidden {
        let pressed = world.click_widget_with_role(field, "button");
        pressed.unwrap_or_else(|e| panic!("press {field:?}: {e}"));
        return click_ui_widget(world, name);
    }
    let at = visible_place(world, name);
    pick_at(world, field, at);
}

#[when("I subtract B from A")]
fn when_subtract_b_from_a(world: &mut BddWorld) {
    combine(world, "Cut");
    accept(world);
}

#[when("I unite them")]
fn when_unite_shells(world: &mut BddWorld) {
    combine(world, "Join");
    accept(world);
}

/// Start the intersection of the shells. A step that expects a refusal reads the open panel.
///
/// # Example
/// `intersect_shells(world);`
pub(crate) fn intersect_shells(world: &mut BddWorld) {
    combine(world, "Intersect");
    click_ui_widget(world, "OK");
}

/// The model has one closed body with `shells` shells and this volume in cm³.
fn assert_one_shell(world: &BddWorld, shells: i64, volume: f64) {
    let body = only_body(world);
    assert!(
        body.solid && body.shells == shells,
        "expected {shells} closed shells, got {body:?}"
    );
    let read = volume_of(world, &body);
    assert!(
        (read - volume).abs() < 1e-3 * volume,
        "expected {volume} cm³, got {read}"
    );
}

/// The common part of the overlapping shells is a cube with sides of 5 cm.
#[then("one shell remains that bounds only the shared volume")]
fn then_shared_volume(world: &mut BddWorld) {
    expect::dialog_open(world, false);
    assert_one_shell(world, 1, 125.0);
}

#[then("one shell remains that is A without the overlapping volume")]
fn then_a_without_overlap(world: &mut BddWorld) {
    assert_one_shell(world, 1, 875.0);
}

#[then("one shell with an internal cavity is created")]
fn then_shell_with_cavity(world: &mut BddWorld) {
    assert_one_shell(world, 2, 124.0);
}

#[then("one shell bounds the combined volume")]
fn then_combined_volume(world: &mut BddWorld) {
    assert_one_shell(world, 1, 1875.0);
}

#[then("one closed shell is created")]
fn then_three_are_one(world: &mut BddWorld) {
    assert_one_shell(world, 1, 3.0 * 1000.0 - 2.0 * 4.0 * 9.0 * 9.0);
}

#[then(r#"nothing is created and the prompt reads "shells do not overlap""#)]
fn then_disjoint_shells_prompt(world: &mut BddWorld) {
    assert_nothing_made(world);
    expect::status(world, &["shells do not overlap"]);
}

#[given("six surfaces forming a closed box with matching edges")]
fn given_six_box_surfaces(world: &mut BddWorld) {
    add_cube_faces(world, BOX_FACES, [0.0; 3], SIDE_CM);
}

/// The top side is 0.5 mm above the other five.
#[given("six cube faces with one 0.5 mm gap and tolerance 0.01")]
fn given_box_surfaces_with_gap(world: &mut BddWorld) {
    add_cube_faces(world, BOX_FACES, [0.0; 3], SIDE_CM);
    let top = list_model_features(world).pop().expect("the top side");
    let client = world.client().expect("wire client");
    let deleted = client
        .features()
        .delete(&oblikovati_api::wire::FeatureRefArgs { id: top.id });
    deleted.unwrap_or_else(|e| panic!("features.delete({:?}): {e}", top.name));
    let sides = [0.0, SIDE_CM];
    add_level_patch(world, "LiftedTop", [sides, sides], SIDE_CM + 0.05);
}

/// Open the Shell Stitch panel, let the shell replace its surfaces, and pick the six sides: three from each of two opposite corners.
fn pick_six_sides(world: &mut BddWorld) {
    begin(world, SHELL_STITCH);
    set_checked(world, "Keep Originals", false);
    let [low, middle, high] = [0.0, SIDE_CM / 2.0, SIDE_CM];
    for at in [
        [high, middle, middle],
        [middle, high, middle],
        [middle, middle, high],
    ] {
        pick_from_corner(world, "Surfaces", at);
    }
    for at in [
        [low, middle, middle],
        [middle, low, middle],
        [middle, middle, low],
    ] {
        pick_from_low_corner(world, "Surfaces", at);
    }
    expect::field_value(world, "Surfaces", "6 (min 2)");
}

/// Stitch all surfaces of the part into the shell `ShellStitch21`.
///
/// # Example
/// `stitch_adjacent_patches(world);`
pub(crate) fn stitch_adjacent_patches(world: &mut BddWorld) {
    let client = world.client().expect("wire client");
    let listed = client.work_surfaces().list().expect("work_surfaces.list");
    let surfaces = listed.surfaces.unwrap_or_default().into_iter();
    let surfaces: Vec<String> = surfaces.map(|s| s.ref_).collect();
    let args = json!({
        "surfaces": surfaces, "tolerance": "0.1 mm", "maintainAsSurface": true
    });
    add_named_feature(world, "stitch", args, "ShellStitch21");
}

#[when("I shell-stitch them")]
fn when_shell_stitch(world: &mut BddWorld) {
    let features = list_model_features(world);
    if features.iter().any(|f| f.name == "StitchPatchA") {
        stitch_adjacent_patches(world);
        return;
    }
    pick_six_sides(world);
    accept(world);
}

/// The button of the panel that stitches has the name OK in the application.
#[when("I click Stitch")]
fn when_click_stitch(world: &mut BddWorld) {
    pick_six_sides(world);
    set_checked(world, "Use Construction Options", false);
    fill_field(world, "Tolerance", "0.01 mm");
    accept(world);
}

#[then("one closed shell object replaces the six surfaces")]
fn then_shell_replaces_surfaces(world: &mut BddWorld) {
    let body = only_body(world);
    assert_eq!(
        (body.shells, body.faces, body.edges),
        (1, 6, 12),
        "shell {body:?}"
    );
}

#[then("one open shell is created and the prompt reports the free edges")]
fn then_open_shell_reports_free_edges(world: &mut BddWorld) {
    let body = only_body(world);
    assert!(
        !body.solid && body.shells == 1,
        "expected one open shell, got {body:?}"
    );
    assert_live_ui_text(world, "free");
}

#[given("a closed shell made of six trimmed faces")]
fn given_closed_shell_six_trimmed(world: &mut BddWorld) {
    add_cube(world, "TrimmedShell1", [0.0; 3], SIDE_CM);
}

#[when("I unstitch it")]
fn when_unstitch_shell(world: &mut BddWorld) {
    begin(world, "Shell Unstitch");
    pick_at(world, "Shell", [5.0, 5.0, SIDE_CM]);
    accept(world);
}

#[then("the shell is replaced by its individual surfaces")]
fn then_individual_surfaces(world: &mut BddWorld) {
    let bodies = live_bodies(world);
    let is_surface = |body: &&oblikovati_api::wire::BodyInfo| body.faces == 1 && !body.solid;
    let count = bodies.iter().filter(is_surface).count();
    assert_eq!((count, bodies.len()), (6, 6), "surfaces in {bodies:?}");
}

#[then("six trimmed surfaces are created under one group")]
fn then_surfaces_in_one_group(world: &mut BddWorld) {
    then_individual_surfaces(world);
    let client = world.client().expect("wire client");
    let listed = client.collections().list(&EmptyObject::default());
    let groups = listed
        .expect("collections.list")
        .collections
        .unwrap_or_default();
    let members = groups
        .iter()
        .map(|g| g.body_keys.as_ref().map_or(0, Vec::len));
    assert_eq!(members.collect::<Vec<_>>(), [6], "members of each group");
}

/// Plane A is level, and plane B stands across its middle.
#[given("two crossing surfaces")]
fn given_crossing_surfaces(world: &mut BddWorld) {
    add_level_patch(world, "PlaneA", [[0.0, 10.0], [0.0, 10.0]], 0.0);
    let row = |z: f64| [0.0, 5.0, 10.0].map(|y| [5.0, y, z]);
    let args = json!({ "uCurves": [row(-5.0), row(0.0), row(5.0)] });
    add_named_feature(world, "networkSurface", args, "PlaneB");
}

#[given("two parallel planes 10 mm apart")]
fn given_parallel_planes(world: &mut BddWorld) {
    for (name, z) in [("PlaneA", 0.0), ("PlaneB", 1.0)] {
        add_level_patch(world, name, [[0.0, 10.0], [0.0, 10.0]], z);
    }
}

/// Start the tool that makes curves where the two planes cross.
///
/// # Example
/// `intersect_planes(world);`
pub(crate) fn intersect_planes(world: &mut BddWorld) {
    begin(world, "Intersect Surfaces");
    pick_at(world, "Surfaces", [2.0, 5.0, 0.0]);
    pick_from_corner(world, "Surfaces", [5.0, 5.0, 3.0]);
    click_ui_widget(world, "OK");
}

#[then("a curve-on-surface is created on each surface along their intersection")]
fn then_curves_along_intersection(world: &mut BddWorld) {
    let edges = edges_of(world, &made(world));
    let on_line = |edge: &&Vec<Point3>| {
        let is_near = |at: &Point3| (at[0] - 5.0).abs() < 1e-3 && at[2].abs() < 1e-3;
        edge.iter().all(is_near)
    };
    let count = edges.iter().filter(on_line).count();
    assert_eq!(count, 2, "curves at x = 5 cm and z = 0, from {edges:?}");
}
