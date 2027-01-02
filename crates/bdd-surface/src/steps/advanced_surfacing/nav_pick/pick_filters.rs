// SPDX-License-Identifier: GPL-2.0-only
//! Picks with a tool that takes only some objects: components, sets, visible objects, templates,
//! references, locators, and scans (#4304, review of #4453).

use super::pick_objects::{OVERLAPPED, THREE, add_overlapped};
use super::view_pick::{
    assert_drawn_picked, assert_picked, assert_picked_in_turn, box_around, drag_places, pick_with,
    picked_refs, start_pick,
};
use crate::steps::{
    advanced_surfacing::{
        audit::{
            body_groups::create_group_of_panels,
            collections::{add_flat_patch, body_box},
            drawn_panels::{click_panel, click_place, look_down_at},
            notes::{recall, remember},
            saved_clouds::attach_cloud,
        },
        edit_panel::set_open_choice,
        eval::blackbox::set_viewport_display_mode,
        eval_ext2::locators::{add_points, measure},
        geometry_probe::Point3,
        selection_sets::{choose_radio, create_set, create_set_of_surfaces},
        shared::{add_named_feature, click_ui_widget, send_key, start_named_tool},
        surfaces_ext::faces::add_cube,
        tool_picks::{assert_nothing_made, keep_features},
        tree_rows::shown_rows,
    },
    expect,
    shell::live_controls::eventually,
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{SHADED_RENDERING, WIREFRAME_RENDERING},
    wire::{CreateDocumentArgs, SaveDocumentAsArgs},
};
use serde_json::json;

const MEMBERS: [&str; 3] = ["Member1", "Member2", "Member3"];
const SHARED: &str = "SharedSurface";
/// The binding of "a templated surface" in `shared_steps.rs` makes the first one.
const TEMPLATED: &str = "TemplatedSrf1";
const NORMAL: &str = "NormalSurface";
const REFERENCED: &str = "ReferencedSurface";
const CLOUD: &str = "SparseCloud";
/// A small scan in cm: four corners and one point near a corner, thus its middle is empty.
const CLOUD_POINTS: [Point3; 5] = [
    [0.0, 0.0, 0.0],
    [10.0, 0.0, 0.0],
    [10.0, 10.0, 0.0],
    [0.0, 10.0, 0.0],
    [1.0, 1.0, 0.0],
];
/// The end points of the distance locator in cm.
const LOCATOR_ENDS: [Point3; 2] = [[-2.0, 0.0, 0.0], [2.0, 0.0, 0.0]];
/// A place of its leader away from the label, which is at the middle.
const ON_LEADER: Point3 = [-1.0, 0.0, 0.0];
/// The row of the locator in the browser.
const LOCATOR: &str = "Distance1";

#[given("a group containing two surfaces")]
fn given_group_two_surfaces(world: &mut BddWorld) {
    create_group_of_panels(world, "Group1", &MEMBERS[..2]);
    // The new group stays picked, and a click on a picked object removes it from the picks.
    start_named_tool(world, "Pick Nothing");
}

#[given("all object type filters are off")]
fn given_all_filters_off(world: &mut BddWorld) {
    start_named_tool(world, "Pick Component");
    click_ui_widget(world, "All Off");
}

#[given("a selection set containing three surfaces")]
fn given_selection_set_three(world: &mut BddWorld) {
    create_set_of_surfaces(world, "SelectionSet1", &THREE);
}

#[given(regex = r#"^a surface in sets "([^"]+)" and "([^"]+)"$"#)]
fn given_surface_in_two_sets(world: &mut BddWorld, first: String, second: String) {
    add_flat_patch(world, SHARED, [0.0, 10.0], [0.0, 10.0]);
    for set in [first, second] {
        create_set(world, &set, "Multiple", &[SHARED]);
    }
    start_named_tool(world, "Pick Nothing");
}

#[given("a shaded view in which a front surface hides a back surface")]
fn given_front_hides_back(world: &mut BddWorld) {
    add_overlapped(world);
    set_viewport_display_mode(world, SHADED_RENDERING);
}

#[given("a surface fully behind another in a wireframe view")]
fn given_surface_behind_in_wireframe(world: &mut BddWorld) {
    add_overlapped(world);
    set_viewport_display_mode(world, WIREFRAME_RENDERING);
}

#[given("a templated surface and a normal surface")]
fn given_templated_and_normal(world: &mut BddWorld) {
    super::super::shared_steps::given_templated_surface(world);
    add_flat_patch(world, NORMAL, [15.0, 25.0], [0.0, 10.0]);
}

/// Save a part with a box, and refer to its file from a new part. A reference takes only solids.
#[given("a referenced file is loaded")]
fn given_referenced_file_loaded(world: &mut BddWorld) {
    add_cube(world, "SourceBox", [0.0; 3], 10.0);
    let folder = world.ensure_scratch_dir().expect("scenario scratch dir");
    let file = folder.join("Referenced.opd").to_string_lossy().into_owned();
    let client = world.client().expect("wire client");
    let save = SaveDocumentAsArgs {
        new_full_document_name: file.clone(),
        ..SaveDocumentAsArgs::default()
    };
    let saved = client.documents().save_as(&save);
    saved.unwrap_or_else(|e| panic!("documents.saveAs({save:?}): {e}"));
    let part = CreateDocumentArgs {
        type_: "part".into(),
        ..CreateDocumentArgs::default()
    };
    let made = client.documents().create(&part);
    made.unwrap_or_else(|e| panic!("documents.create({part:?}): {e}"));
    add_named_feature(world, "derive", json!({ "sourcePath": file }), REFERENCED);
}

#[given("a referenced surface picked at Object level")]
fn given_referenced_surface_picked(world: &mut BddWorld) {
    given_referenced_file_loaded(world);
    start_named_tool(world, "Pick Reference");
    set_open_choice(world, "Pick Level", "Object");
    click_panel(world, REFERENCED);
    assert_picked(world, &[REFERENCED]);
}

#[given(regex = r"^(?:a distance locator|a distance locator is present)$")]
fn given_distance_locator(world: &mut BddWorld) {
    add_points(world, &LOCATOR_ENDS);
    measure(world, "Measure Distance", &LOCATOR_ENDS);
    click_ui_widget(world, "OK");
    expect::browser_rows(world, &[LOCATOR], true);
}

fn middle_of([a, b]: [Point3; 2]) -> Point3 {
    std::array::from_fn(|axis| (a[axis] + b[axis]) / 2.0)
}

#[given(regex = r"^(?:a point cloud is loaded|a sparse point cloud)$")]
fn given_point_cloud(world: &mut BddWorld) {
    attach_cloud(world, CLOUD, &CLOUD_POINTS);
    look_down_at(world, middle_of([CLOUD_POINTS[0], CLOUD_POINTS[2]]));
}

#[when("I pick one surface with Pick Component")]
fn when_pick_one_surface_component(world: &mut BddWorld) {
    start_pick(world, "Pick Component");
    click_panel(world, MEMBERS[0]);
}

#[when("I click one of them with Pick Selection Set")]
fn when_click_pick_selection_set(world: &mut BddWorld) {
    pick_with(world, "Pick Selection Set", THREE[0]);
}

#[when("I click it with Pick Selection Set")]
fn when_click_shared_pick_selection_set(world: &mut BddWorld) {
    pick_with(world, "Pick Selection Set", SHARED);
}

#[when(regex = r"^(?:I box-pick over both with Pick Visible|I box with Pick Visible)$")]
fn when_box_pick_visible(world: &mut BddWorld) {
    start_named_tool(world, "Pick Visible");
    box_around(world, &OVERLAPPED);
}

#[when("I pick it with Pick Template")]
fn when_pick_template(world: &mut BddWorld) {
    pick_with(world, "Pick Template", TEMPLATED);
}

#[when("I box both with Pick Template")]
fn when_box_pick_template(world: &mut BddWorld) {
    start_named_tool(world, "Pick Template");
    box_around(world, &[TEMPLATED, NORMAL]);
}

#[when("I pick one of its surfaces with Pick Reference")]
fn when_pick_reference(world: &mut BddWorld) {
    pick_with(world, "Pick Reference", REFERENCED);
}

#[when("I try to move its CVs")]
fn when_try_move_ref_cvs(world: &mut BddWorld) {
    keep_features(world);
    let [low, high] = body_box(world, REFERENCED);
    remember(world, REFERENCED, &[low, high].concat());
    start_named_tool(world, "Move CV");
    // The drag below selects again, thus the reason is in the status bar only now.
    expect::status(world, &["a reference cannot change here"]);
    let beside = [low[0] - 2.0, low[1] - 2.0, low[2]];
    drag_places(world, low, beside);
}

#[when("I pick it with Pick Locator")]
fn when_pick_locator(world: &mut BddWorld) {
    click_with_pick_locator(world, LOCATOR_ENDS[0]);
}

/// OK of the panel with the types starts the picks in the view.
fn click_with_pick_locator(world: &mut BddWorld, at: Point3) {
    start_named_tool(world, "Pick Locator");
    expect::panel_open(world, &["Pick Locator Options"], true);
    click_ui_widget(world, "OK");
    expect::panel_open(world, &["Pick Locator Options"], false);
    click_place(world, at);
}

#[when("I click its leader line")]
fn when_click_leader_line(world: &mut BddWorld) {
    click_with_pick_locator(world, ON_LEADER);
}

#[when("I click one of its points")]
fn when_click_cloud_point(world: &mut BddWorld) {
    click_place(world, CLOUD_POINTS[4]);
}

/// The nearest point of the scan is 7 cm from there, which is much more than 6 px.
#[when("I click empty space inside its bounds farther than 6 px from any point")]
fn when_click_cloud_empty_space(world: &mut BddWorld) {
    click_place(world, middle_of([CLOUD_POINTS[0], CLOUD_POINTS[2]]));
}

#[then("only that surface is picked, not the whole group")]
fn then_only_that_surface_not_group(world: &mut BddWorld) {
    assert_picked(world, &MEMBERS[..1]);
}

#[then(regex = r#"^a chooser lists "([^"]+)" and "([^"]+)"$"#)]
fn then_chooser_lists_two(world: &mut BddWorld, first: String, second: String) {
    expect::panel_open(world, &["Choose Selection Set"], true);
    for set in [&first, &second] {
        choose_radio(world, set);
    }
    click_ui_widget(world, "OK");
    assert_picked(world, &[SHARED]);
}

#[then("only the front surface is picked")]
fn then_only_front_surface_picked(world: &mut BddWorld) {
    assert_picked(world, &OVERLAPPED[..1]);
}

#[then(regex = r"^(?:the templated surface becomes picked|only the templated surface is picked)$")]
fn then_only_templated_picked(world: &mut BddWorld) {
    // The view of two surfaces is too small for the full border of one of them.
    assert_picked_in_turn(world, &[TEMPLATED]);
}

#[then("the referenced surface is picked")]
fn then_referenced_surface_picked(world: &mut BddWorld) {
    assert_picked(world, &[REFERENCED]);
}

#[then("the edit is refused")]
fn then_edit_refused(world: &mut BddWorld) {
    assert_nothing_made(world);
    let read = body_box(world, REFERENCED);
    let before = recall(world, REFERENCED);
    assert_eq!(read.concat(), before, "box in cm of the referenced body");
}

#[then("the locator is picked and can be deleted")]
fn then_locator_picked_and_deletable(world: &mut BddWorld) {
    then_locator_picked(world);
    send_key(world, "Delete");
    expect::browser_rows(world, &[LOCATOR], false);
}

#[then("the locator is picked")]
fn then_locator_picked(world: &mut BddWorld) {
    assert_only_row(world, LOCATOR);
    assert_drawn_picked(world, ON_LEADER, true);
}

#[then("the whole cloud object is picked")]
fn then_whole_cloud_picked(world: &mut BddWorld) {
    assert_only_row(world, CLOUD);
}

/// The application reports one picked item, and only the browser row `name` is marked.
fn assert_only_row(world: &BddWorld, name: &str) {
    eventually("picked item", || {
        let refs = picked_refs(world)?;
        let rows = shown_rows(world);
        let chosen: Vec<_> = rows.iter().filter(|row| row.is_chosen).collect();
        let is_only = refs.len() == 1 && matches!(chosen[..], [row] if row.name == name);
        let message = || format!("expected only {name:?} picked, got {refs:?} and {chosen:?}");
        is_only.then_some(()).ok_or_else(message)
    });
}
