// SPDX-License-Identifier: GPL-2.0-only
//! Region points and trim stages in the Trim Surface panel, and after a save (#4405).

use crate::{
    a11y::A11yNode,
    steps::{
        advanced_surfacing::{
            audit::{drawn_panels::look_down_at, reopened_surfaces::edit_last_feature},
            domain_checks::create_keypoint_line,
            drawn_marks::line_width,
            edit_panel::{close_with, show_field},
            geometry_probe::Point3,
            shared::{click_ui_widget, list_model_features},
            tool_picks::{accept, begin, pick_at},
            visible_region::{Place, assert_drawn_at},
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then};

use super::trim_stages::{IN_CIRCLE, OUT_OF_CIRCLE, PATCH, given_patch_with_closed_cos};

const TOOL: &str = "Cutting Plane, Edge, or Curve";
const KEEP: &str = "Points in Regions to Keep";
const DISCARD: &str = "Points in Regions to Discard";
const DIVIDE: &str = "Points in Regions to Divide";
/// A place on the circle in the middle of the patch, and one inside it.
const ON_CIRCLE: Point3 = [7.0, 5.0, 0.0];
const PIN: Point3 = [5.6, 5.4, 0.0];
/// The first stage keeps the part before X = 8 cm; the second one removes the part before X = 2 cm.
const STAGES: [(f64, &str, Point3); 2] = [
    (8.0, KEEP, [5.0, 3.1, 0.0]),
    (2.0, DISCARD, [1.1, 3.1, 0.0]),
];
const LEFT: [Place; 3] = [[2.3, 5.01], [5.0, 5.01], [7.7, 5.01]];
const REMOVED: [Place; 2] = [[1.0, 5.01], [9.0, 5.01]];
/// Distance in cm along X and Y from a pin to a place that has no mark.
const BESIDE: [f64; 2] = [-1.2, -0.8];

/// The panel is longer than its window, thus the field must be in view before its button is pressed.
fn pick_point(world: &mut BddWorld, field: &str, at: Point3) {
    show_field(world, field);
    pick_at(world, field, at);
}

fn name_of_last(world: &BddWorld) -> String {
    let features = list_model_features(world);
    features.last().expect("a feature").name.clone()
}

#[given("a patch with a closed curve-on-surface, trimmed by a region pin placed inside the curve")]
fn given_patch_trimmed_by_pin(world: &mut BddWorld) {
    given_patch_with_closed_cos(world);
    begin(world, "Surface.Trim");
    pick_at(world, "Target Surface", [2.0, 2.0, 0.0]);
    pick_at(world, TOOL, ON_CIRCLE);
    pick_point(world, KEEP, PIN);
    accept(world);
    let trim = name_of_last(world);
    assert_drawn_at(world, &trim, &IN_CIRCLE, &OUT_OF_CIRCLE);
}

#[then("the region pin is shown at the same place on the patch with the same action")]
fn then_pin_is_shown(world: &mut BddWorld) {
    assert_pin(world, KEEP, PIN);
}

/// Only the field `action` has a point, and the view has a mark at `at` and not beside it.
fn assert_pin(world: &mut BddWorld, action: &str, at: Point3) {
    for field in [KEEP, DISCARD, DIVIDE] {
        let count = if field == action {
            "1 (min 0)"
        } else {
            "0 (min 0)"
        };
        show_field(world, field);
        expect::field_value(world, field, count);
    }
    look_down_at(world, at);
    assert!(line_width(world, at) > 0, "no mark at the pin {at:?} cm");
    let beside = [at[0] + BESIDE[0], at[1] + BESIDE[1], at[2]];
    assert_eq!(line_width(world, beside), 0, "a mark at {beside:?} cm");
}

#[given("a patch trimmed in two stages with one region pin in each stage")]
fn given_two_stages(world: &mut BddWorld) {
    super::super::audit::collections::add_flat_patch(world, PATCH, [0.0, 10.0], [0.0, 10.0]);
    for (x, ..) in STAGES {
        create_keypoint_line(world, &format!("Line{x}"), [x, -1.0, 0.0], [x, 11.0, 0.0]);
    }
    begin(world, "Surface.Trim");
    pick_at(world, "Target Surface", [5.0, 2.0, 0.0]);
    for (number, (x, action, pin)) in STAGES.into_iter().enumerate() {
        if number > 0 {
            show_field(world, "Add Trim Stage");
            click_ui_widget(world, "Add Trim Stage");
        }
        show_field(world, TOOL);
        pick_at(world, TOOL, [x, 6.0, 0.0]);
        pick_point(world, action, pin);
    }
    accept(world);
    assert_two_stages(world);
}

fn assert_two_stages(world: &mut BddWorld) {
    let trim = name_of_last(world);
    assert_drawn_at(world, &trim, &LEFT, &REMOVED);
}

#[then("the patch still has two trim stages")]
fn then_still_two_stages(world: &mut BddWorld) {
    assert_two_stages(world);
    edit_last_feature(world);
    assert_eq!(stage_rows(world).len(), STAGES.len(), "rows of trim stages");
    close_with(world, "Cancel");
}

/// The regions of each trim stage, as the list in the panel shows them.
fn stage_rows(world: &BddWorld) -> Vec<A11yNode> {
    let nodes = world.query_widgets().expect("query widgets");
    let is_row = |node: &&A11yNode| ["1 keep", "1 discard"].contains(&node.name.as_str());
    nodes.iter().filter(is_row).cloned().collect()
}

/// Show the stage `number` in the fields of the panel, with the menu of its row in the list.
fn show_stage(world: &mut BddWorld, number: usize) {
    show_field(world, "Target Surface");
    let rows = stage_rows(world);
    let place = rows.get(number).and_then(A11yNode::center);
    let place = place.unwrap_or_else(|| panic!("trim stage {number}: expected a row in {rows:?}"));
    world.right_click_at(place).expect("right-click the row");
    let edit = world.click_widget_with_role("Edit", "list item");
    edit.unwrap_or_else(|e| panic!("choose Edit of trim stage {number}: {e}"));
    world.settle_input();
}

#[then("editing either stage shows its trim curves and its region pin with the same action")]
fn then_each_stage_shows_its_pin(world: &mut BddWorld) {
    edit_last_feature(world);
    for (number, (x, action, pin)) in STAGES.into_iter().enumerate() {
        show_stage(world, number);
        show_field(world, TOOL);
        expect::field_value(world, TOOL, "1/1");
        expect::text_shown(world, &[&format!("Line{x}")]);
        assert_pin(world, action, pin);
    }
    close_with(world, "Cancel");
}
