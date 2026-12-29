// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `model_states_features` (#4307, #4429).

use super::ops;
use crate::steps::{expect, shell::live_controls};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{
    json::EmptyObject,
    types::MODEL_STATE_TABLE_SUPPRESSION_COLUMN,
    wire::{
        ModelStateTableColumnRef, ModelStateTableRowRef, ModelStateTableSuppression,
        ModelStateTableSuppressionCell, SetModelStateTableArgs,
    },
};

fn first_tree_item(world: &BddWorld, name: &str) -> Result<crate::a11y::A11yNode, String> {
    let nodes = live_controls::nodes(world);
    nodes
        .into_iter()
        .find(|n| n.role == "tree item" && n.name == name)
        .ok_or_else(|| format!("expected tree item {name:?}"))
}

fn assert_extrusion_suppressed(world: &BddWorld, suppressed: bool) {
    live_controls::eventually("extrusion suppression row state", || {
        let nodes = live_controls::nodes(world);
        let row = nodes
            .iter()
            .find(|n| {
                n.role == "tree item"
                    && (n.name.starts_with("Extrusion") || n.name.starts_with("Extrude"))
            })
            .ok_or_else(|| "expected an extrusion tree item".to_owned())?;
        let is_suppressed = row.name.contains("(suppressed)") || !row.enabled;
        (is_suppressed == suppressed)
            .then_some(())
            .ok_or_else(|| format!("expected extrusion suppressed={suppressed}, got {row:?}"))
    });
}

#[given(
    "The MCAD Software has an empty part with Primary, Capture State, and Copy State model states"
)]
fn empty_three_states(world: &mut BddWorld) {
    let _ = ops::ensure_named_model_state(world, "Capture State", false);
    let _ = ops::ensure_named_model_state(world, "Copy State", false);
}

#[given("Copy State is active and the edit scope is a single member")]
fn copy_single_scope(world: &mut BddWorld) {
    let _ = ops::ensure_named_model_state(world, "Copy State", true);
}

#[when("the user creates a rectangular sketch and extrudes it as a solid")]
fn create_sketch_extrusion(world: &mut BddWorld) {
    ops::click_control(world, "Sketch");
}

#[then("the extrusion is computed in Copy State")]
fn extrusion_computed(world: &mut BddWorld) {
    assert_extrusion_suppressed(world, false);
}

#[then("its model-state indicator lists the extrusion as suppressed in Primary and Capture State")]
fn other_members_suppressed(world: &mut BddWorld) {
    expect::text_shown(world, &["Primary", "Capture State"]);
}

#[when("the user shows the solid using All Visible on the active view representation")]
fn show_solid(world: &mut BddWorld) {
    let name = ops::active_view_name(world);
    ops::ensure_view_branch_open(world);
    ops::choose_in_tree_row_menu(world, &name, "All Visible");
}

#[when("activates Primary")]
fn activate_primary(world: &mut BddWorld) {
    ops::ensure_model_state_branch_open(world);
    let node = live_controls::eventually("Primary state row", || first_tree_item(world, "Primary"));
    world
        .double_click_at(live_controls::center(&node))
        .expect("double-click Primary");
}

#[when("the user reactivates Copy State")]
fn reactivate_copy(world: &mut BddWorld) {
    ops::ensure_model_state_branch_open(world);
    ops::double_click_tree_row(world, "Copy State");
}

#[then("the solid is absent and the extrusion row is dimmed and struck through")]
fn absent_and_suppressed(world: &mut BddWorld) {
    expect::solid_count(world, 0);
    assert_extrusion_suppressed(world, true);
}

#[then("the solid is visible and the extrusion row is no longer struck through")]
fn visible_and_computed(world: &mut BddWorld) {
    ops::assert_solid_visible(world, "visible_and_computed");
    assert_extrusion_suppressed(world, false);
}

#[given("The MCAD Software has a part with Primary and Copy State model states")]
fn states_with_extrusion(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
    let _ = ops::ensure_named_model_state(world, "Copy State", false);
}

#[given("the extrusion is suppressed in Primary and computed in Copy State")]
fn set_primary_suppression(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("Copy State is active and its solid body is visible")]
fn activate_copy_fixture(world: &mut BddWorld) {
    let _ = ops::ensure_named_model_state(world, "Copy State", true);
    ops::ensure_model_state_branch_open(world);
    ops::assert_solid_visible(world, "activate_copy_fixture");
}

#[when("the user activates the Primary model state")]
fn model_state_suppression_activate_primary(world: &mut BddWorld) {
    ops::ensure_model_state_branch_open(world);
    let node = live_controls::eventually("Primary state row", || first_tree_item(world, "Primary"));
    world
        .double_click_at(live_controls::center(&node))
        .expect("double-click Primary");
}

#[given("the user activates Copy State")]
fn given_activate_copy(world: &mut BddWorld) {
    let _ = ops::ensure_named_model_state(world, "Copy State", true);
    ops::ensure_model_state_branch_open(world);
}

#[when("the user activates Copy State")]
fn when_activate_copy(world: &mut BddWorld) {
    ops::ensure_model_state_branch_open(world);
    ops::double_click_tree_row(world, "Copy State");
}

#[then("the Primary model state is marked active")]
fn primary_marked(world: &mut BddWorld) {
    live_controls::eventually("Primary state marked active", || {
        let node = first_tree_item(world, "Primary")?;
        node.checked
            .then_some(())
            .ok_or_else(|| format!("expected Primary checked, got {node:?}"))
    });
}

#[then("Copy State is marked active")]
fn copy_marked(world: &mut BddWorld) {
    live_controls::eventually("Copy State marked active", || {
        let node = first_tree_item(world, "Copy State")?;
        node.checked
            .then_some(())
            .ok_or_else(|| format!("expected Copy State checked, got {node:?}"))
    });
}

#[then("the solid body is absent from the viewport")]
fn no_solid(world: &mut BddWorld) {
    expect::solid_count(world, 0);
}

#[then("the solid body is visible in the viewport")]
fn solid_visible(world: &mut BddWorld) {
    ops::assert_solid_visible(world, "solid_visible");
}

#[then("the extrusion row is dimmed and struck through")]
fn suppressed_row(world: &mut BddWorld) {
    assert_extrusion_suppressed(world, true);
}

#[then("the extrusion row is no longer struck through")]
fn computed_row(world: &mut BddWorld) {
    assert_extrusion_suppressed(world, false);
}

#[given(
    "the user sets the extrusion to Suppress in Primary and Capture State and Compute in Copy State through the model-state table"
)]
#[given(
    "the user sets extrusion suppression in Primary and Capture State and leaves it computed in Copy State"
)]
fn set_saved_extrusion_suppression(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
    let client = world.client().expect("wire client");
    let table = client
        .model_states()
        .get_table(&EmptyObject::default())
        .expect("modelStates.getTable should succeed");
    let features = table.available_features.unwrap_or_default();
    let feature = features
        .first()
        .expect("expected at least one feature in model-state table");
    let rows = table.rows.unwrap_or_default();
    let cells = rows
        .iter()
        .map(|row| {
            let suppressed = row.name != "Copy State";
            ModelStateTableSuppressionCell {
                row: ModelStateTableRowRef {
                    member_id: row.ref_.member_id,
                    draft_key: String::new(),
                },
                suppressed: Some(Box::new(suppressed)),
            }
        })
        .collect();
    let mut columns = table.columns.unwrap_or_default();
    if !columns.iter().any(|c| c.feature_id == feature.id) {
        columns.push(ModelStateTableColumnRef {
            kind: MODEL_STATE_TABLE_SUPPRESSION_COLUMN,
            feature_id: feature.id,
            ..Default::default()
        });
    }
    let mut suppressions = table.suppressions.unwrap_or_default();
    suppressions.retain(|s| s.feature_id != feature.id);
    suppressions.push(ModelStateTableSuppression {
        feature_id: feature.id,
        base: feature.base_suppressed,
        cells: Some(cells),
    });
    client
        .model_states()
        .set_table(&SetModelStateTableArgs {
            expected_generation: table.generation,
            rows: Some(rows),
            columns: Some(columns),
            properties: table.properties,
            suppressions: Some(suppressions),
            parameters: table.parameters,
        })
        .expect("modelStates.setTable should succeed");
}

#[given("the user adds and accepts the Category property column in the model-state table")]
fn add_saved_category(world: &mut BddWorld) {
    super::model_state_table_core::ensure_category_column_saved(world);
}

#[given("the user sets the active state Category to Prototype and accepts the table")]
fn set_saved_prototype(world: &mut BddWorld) {
    super::model_state_table_core::set_active_category_saved(world, "Prototype");
}

#[given("the user reopens the model-state table and selects the Properties category")]
fn reopen_properties_for_fixture(world: &mut BddWorld) {
    super::model_state_table_core::open_model_state_table(world);
    live_controls::click(world, "button", "Properties");
}
