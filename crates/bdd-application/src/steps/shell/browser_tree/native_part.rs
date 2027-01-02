// SPDX-License-Identifier: GPL-2.0-only
//! The parts of the workspace scenarios: open them, edit their sketch, and read their feature rows.

use super::{tree, view_colors};
use crate::{
    steps::{
        expect,
        shell::{
            click_free_space,
            live_controls::{await_control, click, eventually, expect_mark},
            shared as ops,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const NATIVE: &str = "fixtures/cad/workspace-layout-native.opd";
const POINTS: &str = "fixtures/cad/workspace-layout-points.opd";
const LONG_NAMES: &str = "Show Extended Names";

#[given("`fixtures/cad/workspace-layout-native.opd` is open in the MCAD Software")]
#[given("`fixtures/cad/workspace-layout-native.opd` is active in the MCAD Software")]
#[given(
    "`fixtures/cad/workspace-layout-native.opd` is open in the MCAD Software with nested model browser branches"
)]
#[given(
    "`fixtures/cad/workspace-layout-native.opd` is active in the MCAD Software with a 20 mm new-solid extrusion"
)]
#[given(
    "`fixtures/cad/workspace-layout-native.opd` is active in the MCAD Software with an extrusion and its underlying dimensioned sketch"
)]
#[given("a part with nested model browser branches is open in the MCAD Software")]
fn open_native(world: &mut BddWorld) {
    ops::open_fixture_live(world, NATIVE);
}

#[given(
    "`fixtures/cad/workspace-layout-native.opd` is open in the MCAD Software with an expanded Extrusion1 branch"
)]
fn open_with_branch(world: &mut BddWorld) {
    open_native(world);
    if let Ok(tab) = crate::steps::shell::live_controls::control(world, "tab", "Model")
        && !tab.checked
    {
        click(world, "tab", "Model");
    }
    tree::set_open(world, ["Extrusion1", "Sketch1"], true);
}

#[given("`fixtures/cad/workspace-layout-points.opd` is open in the MCAD Software")]
#[given(
    "`fixtures/cad/workspace-layout-points.opd` is open in the MCAD Software with multiple work points and other features"
)]
#[given("a part with multiple work points and other features is open in the MCAD Software")]
#[given("a populated part is open in the MCAD Software")]
fn open_points(world: &mut BddWorld) {
    ops::open_fixture_live(world, POINTS);
}

#[given("a part document is open in the MCAD Software")]
fn open_part(world: &mut BddWorld) {
    ops::ensure_live_part(world);
}

#[given("the 3D Model ribbon is active")]
#[given("the 3D Model ribbon tab is active")]
fn model_tab_is_active(world: &mut BddWorld) {
    click(world, "tab", "3D Model");
    let tab = await_control(world, "tab", "3D Model");
    assert!(tab.checked, "expected the tab in front, got {tab:?}");
}

#[given("Sketch1 is being edited")]
fn edit_sketch(world: &mut BddWorld) {
    tree::choose_in_menu(world, "Sketch1", "Edit Sketch");
    let _ = await_control(world, "button", "Finish Sketch");
}

#[then("the sketch remains displayed in the viewport")]
#[then("the sketch remains visible in the viewport")]
#[then("the sketch viewport remains visible")]
fn sketch_is_shown(world: &mut BddWorld) {
    let _ = await_control(world, "button", "Finish Sketch");
    view_colors::expect_drawn(world);
}

#[then("the sketch entries and sketch viewport remain visible")]
fn sketch_rows_stay(world: &mut BddWorld) {
    tree::expect_rows(world, &["Sketch1"], true);
    sketch_is_shown(world);
}

#[then("the model browser tree and sketch viewport remain visible")]
#[then("the browser tree and sketch viewport remain visible")]
fn tree_and_sketch_stay(world: &mut BddWorld) {
    tree::expect_rows(world, &["Origin", "Features"], true);
    sketch_is_shown(world);
}

#[given("the model browser shows its Sketch1 child")]
fn sketch_row_is_listed(world: &mut BddWorld) {
    tree::expect_rows(world, &["Extrusion1", "Sketch1"], true);
}

#[then("the Sketch1 child is shown beneath Extrusion1")]
fn sketch_row_is_below(world: &mut BddWorld) {
    sketch_row_is_listed(world);
    let top = |name| tree::row(world, name).bounds.expect("a row on the screen")[1];
    let [feature, sketch] = ["Extrusion1", "Sketch1"].map(top);
    assert!(
        sketch > feature,
        "expected Sketch1 below {feature}, got {sketch}"
    );
}

#[when("the user collapses the Extrusion1 branch")]
#[when("the user expands the Extrusion1 branch")]
fn fold_extrusion(world: &mut BddWorld) {
    tree::click_arrow(world, "Extrusion1");
}

#[then("the Sketch1 child is hidden from the browser")]
fn sketch_row_is_hidden(world: &mut BddWorld) {
    tree::expect_rows(world, &["Extrusion1"], true);
    tree::expect_rows(world, &["Sketch1"], false);
}

#[then("the solid remains displayed in the viewport")]
#[then("the solid remains visible in the viewport")]
#[then("the model remains displayed in the viewport")]
#[then("the part remains visible in the viewport")]
fn solid_is_shown(world: &mut BddWorld) {
    expect::solid_visible(world);
    view_colors::expect_drawn(world);
}

#[given("Show Extended Names is unchecked in browser Display Preferences")]
fn long_names_are_off(world: &mut BddWorld) {
    tree::open_preferences(world);
    expect_mark(world, LONG_NAMES, false);
    tree::close_menus(world);
}

#[when("the user selects Show Extended Names")]
#[when("the user selects Show Extended Names again")]
fn switch_long_names(world: &mut BddWorld) {
    tree::choose_preference(world, LONG_NAMES);
}

#[then("Show Extended Names is checked")]
fn long_names_are_on(world: &mut BddWorld) {
    expect_mark(world, LONG_NAMES, true);
}

#[given("the extrusion is displayed with its short feature name")]
#[then("the extrusion is displayed with its short feature name")]
fn name_is_short(world: &mut BddWorld) {
    eventually("short name", || {
        let name = tree::row(world, "Extrusion").name;
        let message = || format!("expected only the name, got {name:?}");
        (!name.contains('(')).then_some(()).ok_or_else(message)
    });
}

#[then("the extrusion's browser label includes its new-solid operation and 20 mm depth")]
fn name_is_long(world: &mut BddWorld) {
    eventually("extended name", || {
        let name = tree::row(world, "Extrusion").name;
        let is_long = ["New Solid", "20 mm"].iter().all(|it| name.contains(it));
        let message = || format!("expected New Solid and 20 mm, got {name:?}");
        is_long.then_some(()).ok_or_else(message)
    });
}

#[given("its extrusion feature is visible in the model browser")]
fn extrusion_is_listed(world: &mut BddWorld) {
    tree::expect_rows(world, &["Extrusion"], true);
}

#[given("the extrusion branch is collapsed in the model browser")]
fn extrusion_starts_folded(world: &mut BddWorld) {
    tree::set_open(world, ["Extrusion", "Sketch"], false);
}

#[given("the extrusion branch is expanded in the model browser")]
fn extrusion_starts_open(world: &mut BddWorld) {
    tree::set_open(world, ["Extrusion", "Sketch"], true);
}

#[when("the user right-clicks the extrusion and chooses Expand All Children")]
fn expand_extrusion(world: &mut BddWorld) {
    tree::choose_in_menu(world, "Extrusion", "Expand All Children");
}

#[when("the user right-clicks the extrusion and chooses Collapse All Children")]
fn collapse_extrusion(world: &mut BddWorld) {
    tree::choose_in_menu(world, "Extrusion", "Collapse All Children");
}

#[then("the extrusion branch displays its sketch child")]
#[then("the extrusion branch still displays its direct sketch child")]
fn extrusion_shows_sketch(world: &mut BddWorld) {
    tree::expect_rows(world, &["Extrusion", "Sketch"], true);
}

#[then("the menu offers Edit Sketch, Edit Feature and Show Dimensions")]
fn menu_edits(world: &mut BddWorld) {
    tree::expect_menu(world, &["Edit Sketch", "Edit Feature", "Show Dimensions"]);
}

#[then("it offers Copy, Delete, Measure and Properties")]
fn menu_changes(world: &mut BddWorld) {
    tree::expect_menu(world, &["Copy", "Delete", "Measure", "Properties"]);
}

#[then("it offers Expand All Children and Collapse All Children")]
fn menu_folds(world: &mut BddWorld) {
    tree::expect_menu(world, &["Expand All Children", "Collapse All Children"]);
}

#[when("the user right-clicks the sketch child in the browser")]
fn menu_of_sketch(world: &mut BddWorld) {
    tree::open_menu(world, "Sketch");
}

#[then("the menu offers Edit Sketch, Redefine, Share Sketch and Properties")]
fn sketch_menu_edits(world: &mut BddWorld) {
    let rows = ["Edit Sketch", "Redefine", "Share Sketch", "Properties"];
    tree::expect_menu(world, &rows);
}

#[then("it offers Measure, Visibility and Export Sketch As")]
fn sketch_menu_shows(world: &mut BddWorld) {
    tree::expect_menu(world, &["Measure", "Visibility", "Export Sketch As"]);
}

#[then("the sketch geometry and dimensions are highlighted over the solid")]
fn sketch_is_colored(world: &mut BddWorld) {
    view_colors::expect_edges(world, true);
    expect::solid_visible(world);
}

#[then("the sketch row, geometry and dimensions remain highlighted")]
fn sketch_stays_chosen(world: &mut BddWorld) {
    tree::expect_chosen(world, "Sketch", true);
    view_colors::expect_edges(world, true);
}

#[then("the sketch row is no longer highlighted")]
fn sketch_is_free(world: &mut BddWorld) {
    tree::expect_chosen(world, "Sketch", false);
}

#[given("Auto-Resize is enabled for the YZ Plane in the captured session")]
fn plane_follows_model(world: &mut BddWorld) {
    expect_auto_resize(world, "YZ Plane");
}

#[given("Auto-Resize is enabled for the Y Axis in the captured session")]
fn axis_follows_model(world: &mut BddWorld) {
    expect_auto_resize(world, "Y Axis");
}

fn expect_auto_resize(world: &mut BddWorld, row: &str) {
    tree::open_menu(world, row);
    expect_mark(world, "Auto-Resize", true);
    tree::close_menus(world);
    click_free_space(world);
}

#[then("the menu offers New Sketch, Measure, Visibility and Auto-Resize")]
fn plane_menu(world: &mut BddWorld) {
    let rows = ["New Sketch", "Measure", "Visibility", "Auto-Resize"];
    tree::expect_menu(world, &rows);
}

#[then("the menu offers Copy, Measure, Visibility and Auto-Resize")]
fn axis_menu(world: &mut BddWorld) {
    tree::expect_menu(world, &["Copy", "Measure", "Visibility", "Auto-Resize"]);
}

#[then("the menu offers Copy, Measure, Create Note, Visibility and Relationships")]
fn point_menu(world: &mut BddWorld) {
    let rows = [
        "Copy",
        "Measure",
        "Create Note",
        "Visibility",
        "Relationships",
    ];
    tree::expect_menu(world, &rows);
}

#[then("the axis row retains a focus outline")]
fn axis_has_outline(world: &mut BddWorld) {
    view_colors::expect_outline(world, "Y Axis");
}

#[then("the Center Point row retains a focus outline")]
fn point_has_outline(world: &mut BddWorld) {
    view_colors::expect_outline(world, tree::POINT);
}
