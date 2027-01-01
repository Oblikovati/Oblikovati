// SPDX-License-Identifier: GPL-2.0-only
//! Steps for the history of features, the rows of the Model Browser, the tool palette, and
//! referenced files (#4304).

use super::vis_shaders::{SHADER, assign_to_picked};
use crate::steps::{
    advanced_surfacing::{
        audit::{
            body_groups::create_group_of_panels,
            collections::{add_flat_patch, body_box},
            drawn_panels::{click_place, look_down_at},
        },
        domain_checks::create_keypoint_line,
        eval::blackbox::{create_studio_appearance, ensure_part_doc},
        geometry_probe::{SAME_POINT_CM, edge_key, edit_first_scalar, face_key, feature_id},
        nav_pick::view_pick::{assert_drawn_picked, assert_picked_in_turn},
        shared::{
            add_named_feature, click_ui_widget, list_model_features, send_key, start_named_tool,
        },
        tool_windows::open_tool,
        tree_rows::assert_only_chosen,
    },
    expect,
    shell::live_controls::{await_control, click, control, eventually, nodes},
};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use serde_json::json;

const CHAIN: [&str; 3] = ["ChainFirst", "ChainSecond", "ChainThird"];
const UNRELATED: &str = "UnrelatedSurface";
const INPUTS: [&str; 2] = ["CurveA", "CurveB"];
const GROUP: &str = "SurfaceGroup";

/// Add the surface `name` 1 cm from the surface `source`.
fn offset_from(world: &mut BddWorld, source: &str, name: &str) {
    let args = json!({ "surfaceKeys": [face_key(world, source)], "distance": "10 mm" });
    add_named_feature(world, "surfaceOffset", args, name);
}

/// Click the row `name` of the Model Browser.
///
/// # Example
/// `click_row(world, "hood");`
pub(super) fn click_row(world: &mut BddWorld, name: &str) {
    click(world, "tree item", name);
}

#[given("a chain of dependent surfaces")]
fn given_chain_dependent_surfaces(world: &mut BddWorld) {
    add_flat_patch(world, CHAIN[0], [0.0, 10.0], [0.0, 10.0]);
    offset_from(world, CHAIN[0], CHAIN[1]);
    offset_from(world, CHAIN[1], CHAIN[2]);
    add_flat_patch(world, UNRELATED, [15.0, 25.0], [0.0, 10.0]);
}

#[when("I inspect feature dependencies in the Model Browser")]
fn when_open_history_view(world: &mut BddWorld) {
    click_row(world, CHAIN[1]);
}

#[then("the Model Browser highlights parent and child feature dependencies")]
fn then_node_graph_shows_chain(world: &mut BddWorld) {
    let rows = [&CHAIN[..], &[UNRELATED]].concat();
    let rows: Vec<String> = rows.into_iter().map(str::to_owned).collect();
    // A click on a dependency must not select it: a delete would then take it also.
    assert_only_chosen(world, &rows, &CHAIN[1..2]);
    let wanted = [
        format!("Dependent ({})", CHAIN[2]),
        format!("Input ({})", CHAIN[0]),
    ];
    eventually("marks of the dependencies", || {
        let shown = nodes(world).into_iter().map(|node| node.name);
        let mut marks: Vec<String> = shown
            .filter(|name| name.starts_with("Input (") || name.starts_with("Dependent ("))
            .collect();
        marks.sort_unstable();
        let message = || format!("expected the marks {wanted:?}, got {marks:?}");
        (marks == wanted).then_some(()).ok_or_else(message)
    });
}

#[given("history is suspended globally and an input curve is moved")]
fn given_history_suspended_input_moved(world: &mut BddWorld) {
    add_flat_patch(world, CHAIN[0], [0.0, 10.0], [0.0, 10.0]);
    offset_from(world, CHAIN[0], CHAIN[1]);
    offset_from(world, CHAIN[1], CHAIN[2]);
    start_named_tool(world, "Suspend History");
    edit_first_scalar(world, CHAIN[1], "20 mm");
    let read = body_box(world, CHAIN[2])[0][2].abs();
    assert!(
        (read - 2.0).abs() < SAME_POINT_CM,
        "height before the update: {read}"
    );
}

#[when("I resume")]
fn when_resume_history(world: &mut BddWorld) {
    start_named_tool(world, "Resume History");
}

#[then("dependent surfaces update in dependency order")]
fn then_dependent_surfaces_update_in_order(world: &mut BddWorld) {
    for (name, height) in [(CHAIN[1], 2.0), (CHAIN[2], 3.0)] {
        let read = body_box(world, name)[0][2].abs();
        assert!(
            (read - height).abs() < SAME_POINT_CM,
            "{name:?}: expected the height {height} cm, got {read}"
        );
    }
}

#[given("a skin surface built from two curves")]
fn given_skin_from_two_curves(world: &mut BddWorld) {
    create_keypoint_line(world, INPUTS[0], [0.0, 0.0, 0.0], [10.0, 0.0, 0.0]);
    create_keypoint_line(world, INPUTS[1], [0.0, 8.0, 0.0], [10.0, 8.0, 0.0]);
    let sections = INPUTS.map(|name| {
        json!({ "featureId": feature_id(world, name), "referenceKey": edge_key(world, name, 0) })
    });
    let args = json!({ "uCurveRefs": sections });
    add_named_feature(world, "networkSurface", args, "SkinFromCurves");
    look_down_at(world, [5.0, 4.0, 0.0]);
}

#[when("I visualize history for the surface")]
fn when_visualize_history(world: &mut BddWorld) {
    click_place(world, [5.0, 4.0, 0.0]);
    start_named_tool(world, "History Visualizer");
}

#[then("the input curves are highlighted as its inputs")]
fn then_input_curves_highlighted(world: &mut BddWorld) {
    for at in [[5.0, 0.0, 0.0], [5.0, 8.0, 0.0]] {
        assert_drawn_picked(world, at, true);
    }
}

#[given("a surface built from curve A")]
fn given_surface_built_from_curve_a(world: &mut BddWorld) {
    given_skin_from_two_curves(world);
}

#[when("I replace curve A with a curve that makes the build fail")]
fn when_replace_curve_a_fails(world: &mut BddWorld) {
    create_keypoint_line(world, "PointLike", [40.0, 0.0, 0.0], [40.001, 0.0, 0.0]);
    when_visualize_history(world);
    click_ui_widget(world, INPUTS[0]);
    click_ui_widget(world, "Replace");
    click_row(world, "PointLike");
}

#[then("the replacement is rolled back and a message is shown")]
fn then_replacement_rolled_back(world: &mut BddWorld) {
    expect::text_shown(world, &["replace"]);
    let features = list_model_features(world);
    let failed: Vec<_> = features.iter().filter(|f| !f.health.is_empty()).collect();
    assert!(
        failed.is_empty(),
        "expected no failed feature, got {failed:?}"
    );
    then_input_curves_highlighted(world);
}

#[given("a scene with grouped surfaces")]
fn given_scene_grouped_surfaces(world: &mut BddWorld) {
    create_group_of_panels(world, GROUP, &CHAIN);
}

#[when("I open the Model Browser")]
fn when_open_object_lister(world: &mut BddWorld) {
    if control(world, "tree item", CHAIN[0]).is_err() {
        click(world, "tab", "Model");
    }
}

#[then("the hierarchy is listed and selecting an entry picks the object")]
fn then_hierarchy_listed_and_picks(world: &mut BddWorld) {
    expect::browser_rows(world, &[GROUP, CHAIN[0], CHAIN[1], CHAIN[2]], true);
    click_row(world, CHAIN[1]);
    assert_picked_in_turn(world, &CHAIN[1..2]);
}

#[when(regex = r#"^I search "([^"]+)"$"#)]
fn when_wildcard_search(world: &mut BddWorld, pattern: String) {
    click(world, "button", "Find in Model Browser");
    let _ = await_control(world, "text", "Search");
    let typed = world.type_text(&pattern);
    typed.unwrap_or_else(|e| panic!("type {pattern:?}: {e}"));
}

#[then("both rows are highlighted and Next cycles between them")]
fn then_wildcard_rows_cycle(world: &mut BddWorld) {
    let rows = ["hood_L", "hood_R"].map(str::to_owned);
    expect::browser_rows(world, &["hood_L", "hood_R"], true);
    for next in ["hood_L", "hood_R", "hood_L"] {
        send_key(world, "Return");
        assert_only_chosen(world, &rows, &[next]);
    }
    for next in ["hood_R", "hood_L"] {
        click(world, "button", "Next");
        assert_only_chosen(world, &rows, &[next]);
    }
}

#[given("the tool palette is shown")]
fn given_tool_palette_shown(world: &mut BddWorld) {
    ensure_part_doc(world);
    expect::panel_open(world, &["Tool Palette"], true);
}

#[when("I toggle the palette")]
fn when_toggle_palette(world: &mut BddWorld) {
    start_named_tool(world, "Tool Palette");
}

#[then("the palette is hidden and toggling again shows it")]
fn then_palette_hidden_then_shown(world: &mut BddWorld) {
    expect::panel_open(world, &["Tool Palette"], false);
    start_named_tool(world, "Tool Palette");
    expect::panel_open(world, &["Tool Palette"], true);
}

#[when("I hide and show the palette")]
fn when_hide_and_show_palette(world: &mut BddWorld) {
    for _ in 0..2 {
        start_named_tool(world, "Tool Palette");
    }
}

#[then("Round is still active")]
fn then_round_still_active(world: &mut BddWorld) {
    expect::panel_open(world, &["Surface Fillet"], true);
}

#[given("a referenced file that changed on disk")]
fn given_ref_file_changed(world: &mut BddWorld) {
    ensure_part_doc(world);
    open_tool(world, "Reference Manager");
    click_ui_widget(world, "Import");
}

#[when("I reload it in the reference manager")]
fn when_reload_reference(world: &mut BddWorld) {
    open_tool(world, "Reference Manager");
    click_ui_widget(world, "Reload");
}

#[then("the reference displays the updated geometry")]
fn then_ref_displays_updated(world: &mut BddWorld) {
    expect::text_shown(world, &["Up to date"]);
}

#[given("a referenced file with a local shader override")]
fn given_ref_file_with_shader_override(world: &mut BddWorld) {
    given_ref_file_changed(world);
    create_studio_appearance(world, SHADER);
    assign_to_picked(world, SHADER);
}

#[when("the file changes on disk and I click Update All")]
fn when_file_changes_and_update_all(world: &mut BddWorld) {
    open_tool(world, "Reference Manager");
    click_ui_widget(world, "Update All");
}

#[then("the reloaded geometry keeps the shader override")]
fn then_reloaded_keeps_override(world: &mut BddWorld) {
    expect::text_shown(world, &["Up to date"]);
    expect::text_shown(world, &["Local Override"]);
}
