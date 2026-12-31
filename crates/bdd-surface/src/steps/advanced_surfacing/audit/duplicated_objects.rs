// SPDX-License-Identifier: GPL-2.0-only
//! Copies and instances that Duplicate Object made of one surface (#4405).

use super::collections::add_centred_patch;
use crate::steps::advanced_surfacing::{
    edit_panel::{self, set_open_choice},
    geometry_probe::{Point3, edit_arguments, surface_at},
    shared::{click_ui_widget, list_model_features, start_named_tool},
    tool_windows::{fill_field, open_tool},
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use serde_json::json;

const SOURCE: &str = "BasePatch";
const DUPLICATE: &str = "BasePatch#2";
/// How far the step moves the middle control vertex of the source, in cm.
const VERTEX_CM: f64 = 3.0;
/// The middle of a curve of degree 2 is (P0 + 2 P1 + P2) / 4, thus it goes half as far.
const LIFT_CM: f64 = VERTEX_CM / 2.0;
const SAME_PLACE_CM: f64 = 1e-6; // tol:display

/// Make `count` duplicates of one surface with the Geometry Type `geometry`.
fn duplicate_surface(world: &mut BddWorld, geometry: &str, count: usize, x_mm: f64) {
    add_centred_patch(world, SOURCE);
    click_ui_widget(world, SOURCE);
    open_tool(world, "Duplicate Object");
    fill_field(world, "Number", &count.to_string());
    fill_field(world, "Translation X", &x_mm.to_string());
    set_open_choice(world, "Geometry Type", geometry);
    click_ui_widget(world, "OK");
    expect::dialog_open(world, false);
}

#[given(
    regex = r#"^a surface duplicated once with Geometry Type (Copy|Instance)(?: and Translation X (\d+))?$"#
)]
fn given_duplicated_once(world: &mut BddWorld, geometry: String, x: String) {
    let x_mm = if x.is_empty() {
        0.0
    } else {
        x.parse().expect("mm")
    };
    duplicate_surface(world, &geometry, 1, x_mm);
    assert!(
        middle(world, DUPLICATE)[2].abs() <= SAME_PLACE_CM,
        "flat duplicate"
    );
}

fn middle(world: &BddWorld, name: &str) -> Point3 {
    surface_at(world, name, [0.5; 2]).0
}

fn count_instances(world: &BddWorld) -> usize {
    let features = list_model_features(world);
    let instances = features.iter().filter(|feature| feature.kind == "instance");
    instances.count()
}

/// The world position of the instance of the step "translated by", in cm.
const TRANSLATED_X_CM: f64 = 1.0;

#[given(regex = r#"^an instance of a surface(?: translated by "10 0 0")?$"#)]
fn given_picked_instance(world: &mut BddWorld) {
    make_picked_instance(world, 1);
}

#[given("a master with three instances and one instance picked")]
fn given_three_instances_one_picked(world: &mut BddWorld) {
    make_picked_instance(world, 3);
}

/// Make `count` instances, and pick the first one.
fn make_picked_instance(world: &mut BddWorld, count: usize) {
    duplicate_surface(world, "Instance", count, 10.0 * TRANSLATED_X_CM);
    assert_eq!(count_instances(world), count, "instances at the start");
    click_ui_widget(world, DUPLICATE);
}

#[given("an instance of a surface that I have expanded")]
fn given_expanded_instance(world: &mut BddWorld) {
    make_picked_instance(world, 1);
    when_expand_instances(world);
    assert_eq!(count_instances(world), 0, "instances after the expansion");
}

#[when("I expand instances")]
fn when_expand_instances(world: &mut BddWorld) {
    start_named_tool(world, "Expand Instances");
}

/// A change of the source does not come to the surface, and the surface takes its own change.
#[then("the instance becomes an independent surface that can be edited separately")]
fn then_instance_independent(world: &mut BddWorld) {
    assert_eq!(count_instances(world), 0, "instances after the expansion");
    when_move_source_vertex(world);
    assert_height(world, 0.0);
    edit_arguments(
        world,
        DUPLICATE,
        &json!({ "translation": ["10 mm", "0 mm", "20 mm"] }),
    );
    assert_height(world, 2.0);
    let source = middle(world, SOURCE)[2];
    assert!(
        (source - LIFT_CM).abs() <= SAME_PLACE_CM,
        "source: {source} cm"
    );
}

#[then("the picked one becomes real geometry and the other two remain instances")]
fn then_others_remain_instances(world: &mut BddWorld) {
    assert_eq!(count_instances(world), 2, "instances after the expansion");
    when_move_source_vertex(world);
    assert_height(world, 0.0);
    for sibling in ["BasePatch#3", "BasePatch#4"] {
        let height = middle(world, sibling)[2];
        assert!(
            (height - LIFT_CM).abs() <= SAME_PLACE_CM,
            "{sibling}: {height} cm"
        );
    }
}

#[then("the new surface is at the same world position as the instance was")]
fn then_expanded_keeps_place(world: &mut BddWorld) {
    assert_eq!(count_instances(world), 0, "instances after the expansion");
    let place = middle(world, DUPLICATE);
    let gap = (place[0] - TRANSLATED_X_CM).abs() + place[1].abs() + place[2].abs();
    assert!(gap <= SAME_PLACE_CM, "place of the surface: {place:?} cm");
}

#[then("the expanded surface is unchanged")]
fn then_expanded_unchanged(world: &mut BddWorld) {
    assert_eq!(count_instances(world), 0, "instances in the reopened part");
    assert_height(world, 0.0);
}

#[when(regex = "^I move a control vertex of the (?:source|original) surface$")]
fn when_move_source_vertex(world: &mut BddWorld) {
    let line = |y: f64, z: f64| [[-6.0, y, 0.0], [0.0, y, z], [6.0, y, 0.0]];
    let curves = [line(-6.0, 0.0), line(0.0, VERTEX_CM), line(6.0, 0.0)];
    edit_arguments(world, SOURCE, &json!({ "uCurves": curves }));
    let height = middle(world, SOURCE)[2];
    assert!(
        (height - LIFT_CM).abs() <= SAME_PLACE_CM,
        "source: {height} cm"
    );
}

/// The height of the middle of the duplicate in cm.
fn assert_height(world: &BddWorld, expected: f64) {
    let read = middle(world, DUPLICATE);
    assert!(
        (read[2] - expected).abs() <= SAME_PLACE_CM,
        "middle of the duplicate: expected the height {expected} cm, got {read:?} cm"
    );
}

#[then("the instance shows the same change")]
fn then_instance_changed(world: &mut BddWorld) {
    assert_height(world, LIFT_CM);
}

#[then("the copy is unchanged")]
fn then_copy_unchanged(world: &mut BddWorld) {
    assert_height(world, 0.0);
}

/// An instance has the geometry of its source, thus it follows a change after the file was read.
#[then("the duplicate is still an instance of the source")]
fn then_still_instance(world: &mut BddWorld) {
    assert_eq!(count_instances(world), 1, "instances in the reopened part");
    when_move_source_vertex(world);
    assert_height(world, LIFT_CM);
}

#[then(regex = r#"^the translation of the instance reads "(\S+) (\S+) (\S+)"$"#)]
fn then_translation_reads(world: &mut BddWorld, x: f64, y: f64, z: f64) {
    edit_panel::open(world, DUPLICATE);
    let read = ["X", "Y", "Z"].map(|axis| {
        let field = format!("Translation {axis}");
        expect::number_in_field(world, &field)
    });
    assert_eq!(read, [x, y, z], "translation of the instance in mm");
    edit_panel::close_with(world, "Cancel");
}
