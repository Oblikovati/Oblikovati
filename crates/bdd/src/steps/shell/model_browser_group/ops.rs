// SPDX-License-Identifier: GPL-2.0-only
//! Model browser step helpers delegating shared operations to [`crate::steps::shell::shared`].

pub(super) use crate::steps::shell::shared::{
    assert_no_modal_prompt, assert_ui_absent, assert_ui_contains_any, click_control,
    ensure_app_running, list_documents, open_fixture_doc as open_fixture, right_click_control,
    tap_key, type_live_text as type_text,
};
use crate::steps::shell::{browser_tree::tree, live_controls};
use crate::world::BddWorld;
use oblikovati_api::{
    json::EmptyObject,
    wire::{
        CopyPartDesignViewArgs, CreateModelStateArgs, ModelTreeResult, PartDesignViewInfo,
        PartDesignViewRef, RenamePartDesignViewArgs, RepRef, SearchCommandsArgs,
        SetPartDesignViewOptionsArgs,
    },
};

const BLOCK_FIXTURE: &str = "fixtures/cad/extrusion/extrusion-rect-8mm.opd";

/// A new entry has its generated name in the field, ready for the keyboard. The field shows for one
/// frame before it has the name and the focus.
pub(super) fn expect_name_in_edit(world: &BddWorld) {
    live_controls::eventually("generated name in the inline field", || {
        let field = live_controls::control(world, "text", "Inline Name")?;
        let is_ready = field.focused && !field.value.trim().is_empty();
        let message = || format!("expected the focus and a name, got {field:?}");
        is_ready.then_some(()).ok_or_else(message)
    });
}

pub(super) fn ensure_part_with_browser(world: &mut BddWorld) {
    ensure_app_running(world);
    if list_documents(world).is_empty() {
        open_fixture(world, BLOCK_FIXTURE);
    }
    let tree = model_tree(world);
    assert!(!tree.document.is_empty(), "expected active model tree");
}

pub(super) fn model_tree(world: &BddWorld) -> ModelTreeResult {
    world
        .client()
        .expect("wire client")
        .model()
        .tree()
        .expect("model.tree should succeed")
}

pub(super) fn search_commands(world: &mut BddWorld, query: &str) {
    let res = world
        .client()
        .expect("wire client")
        .ui()
        .search(&SearchCommandsArgs {
            query: query.to_owned(),
        })
        .expect("ui.search should succeed");
    world.shell.last_search_hits = res
        .commands
        .unwrap_or_default()
        .into_iter()
        .map(|entry| entry.display_name)
        .collect();
}

/// The body can come back some frames after the click that shows it.
pub(super) fn assert_solid_visible(world: &BddWorld, context: &str) {
    crate::steps::shell::live_controls::eventually(context, || {
        let client = world.client()?;
        let listed = client.body().list(&EmptyObject::default());
        let bodies = listed.map_err(|cause| cause.to_string())?.bodies;
        let bodies = bodies.unwrap_or_default();
        let message = || format!("expected at least one visible solid body, got {bodies:?}");
        let is_shown = bodies.iter().any(|it| it.visible);
        is_shown.then_some(()).ok_or_else(message)
    });
}

pub(super) fn assert_model_states_at_least(world: &BddWorld, min: usize, context: &str) {
    let states = world
        .client()
        .expect("wire client")
        .model_states()
        .list(&EmptyObject::default())
        .expect("modelStates.list should succeed")
        .model_states
        .unwrap_or_default();
    assert!(
        states.len() >= min,
        "{context}: expected at least {min} model state(s), got {}",
        states.len()
    );
}

pub(super) fn choose_combo(world: &mut BddWorld, combo: &str, item: &str) {
    live_controls::click(world, "list item", combo);
    live_controls::click_menu_row(world, item);
}

pub(super) fn open_find_dialog(world: &mut BddWorld) {
    ensure_part_with_browser(world);
    if live_controls::control(world, "button", "Find Now").is_ok() {
        return;
    }
    tree::open_browser_menu(world);
    live_controls::click_menu_row(world, "Find");
    let _ = live_controls::await_control(world, "button", "Find Now");
}

pub(super) fn add_find_criterion(world: &mut BddWorld, object: &str, prop: &str, value: &str) {
    open_find_dialog(world);
    choose_combo(world, "Find", object);
    choose_combo(world, "Property", prop);
    choose_combo(world, "Value", value);
    live_controls::click(world, "button", "Add to list");
}

pub(super) fn ensure_sketch_row_visible(world: &mut BddWorld) {
    ensure_part_with_browser(world);
    tree::set_open(world, ["Extrusion", "Sketch"], true);
}

pub(super) fn open_sketch_properties(world: &mut BddWorld) {
    ensure_sketch_row_visible(world);
    if live_controls::control(world, "list item", "Line Color").is_ok() {
        return;
    }
    tree::choose_in_menu(world, "Sketch", "Properties");
    let _ = live_controls::await_control(world, "list item", "Line Color");
}

pub(super) fn open_feature_properties(world: &mut BddWorld) {
    ensure_part_with_browser(world);
    if live_controls::control(world, "check box", "Always").is_ok() {
        return;
    }
    tree::choose_in_menu(world, "Extrusion", "Properties");
    let _ = live_controls::await_control(world, "check box", "Always");
}

pub(super) fn ensure_view_branch_open(world: &mut BddWorld) {
    ensure_part_with_browser(world);
    tree::set_open(world, ["View", "Isometric"], true);
}

pub(super) fn ensure_model_state_branch_open(world: &mut BddWorld) {
    ensure_part_with_browser(world);
    tree::set_open(world, ["Model State", "Primary"], true);
}

pub(super) fn part_views(world: &BddWorld) -> Vec<PartDesignViewInfo> {
    world
        .client()
        .expect("wire client")
        .part_design_views()
        .list(&EmptyObject::default())
        .expect("partDesignViews.list should succeed")
        .views
        .unwrap_or_default()
}

pub(super) fn ensure_copied_view(
    world: &mut BddWorld,
    name: &str,
    activate: bool,
    locked: bool,
) -> u64 {
    ensure_part_with_browser(world);
    let existing = part_views(world)
        .into_iter()
        .find(|v| v.name == name)
        .map(|v| v.id);
    let id = if let Some(id) = existing {
        id
    } else {
        let client = world.client().expect("wire client");
        let copied = client
            .part_design_views()
            .copy(&CopyPartDesignViewArgs {
                source_id: 1,
                ..Default::default()
            })
            .expect("partDesignViews.copy should succeed")
            .view
            .id;
        client
            .part_design_views()
            .rename(&RenamePartDesignViewArgs {
                id: copied,
                name: name.to_owned(),
            })
            .expect("partDesignViews.rename should succeed");
        copied
    };
    let client = world.client().expect("wire client");
    if activate {
        client
            .part_design_views()
            .activate(&PartDesignViewRef { id })
            .expect("partDesignViews.activate should succeed");
    }
    if locked {
        client
            .part_design_views()
            .set_options(&SetPartDesignViewOptionsArgs {
                id,
                locked: Some(Box::new(true)),
                ..Default::default()
            })
            .expect("partDesignViews.setOptions lock should succeed");
    }
    ensure_view_branch_open(world);
    let _ = live_controls::await_control(world, "tree item", name);
    id
}

pub(super) fn copied_view_name(world: &BddWorld) -> String {
    let views = part_views(world);
    views
        .iter()
        .find(|v| !v.built_in && v.active)
        .or_else(|| views.iter().find(|v| !v.built_in))
        .map(|v| v.name.clone())
        .unwrap_or_else(|| "BrowserView".to_owned())
}

pub(super) fn active_view_name(world: &BddWorld) -> String {
    part_views(world)
        .into_iter()
        .find(|v| v.active)
        .map(|v| v.name)
        .unwrap_or_else(|| "Primary".to_owned())
}

pub(super) fn double_click_tree_row(world: &mut BddWorld, name: &str) {
    let row = live_controls::still_control(world, "tree item", name);
    let place = live_controls::center(&row);
    world.double_click_at(place).expect("double-click tree row");
}

pub(super) fn click_tree_row(world: &mut BddWorld, name: &str) {
    let row = live_controls::still_control(world, "tree item", name);
    live_controls::click_node(world, &row);
}

pub(super) fn open_tree_row_menu(world: &mut BddWorld, name: &str) {
    let row = live_controls::still_control(world, "tree item", name);
    let place = live_controls::center(&row);
    world.right_click_at(place).expect("right-click tree row");
    let _ = live_controls::await_control(world, "menu", "Menu");
}

pub(super) fn choose_in_tree_row_menu(world: &mut BddWorld, row: &str, choice: &str) {
    open_tree_row_menu(world, row);
    live_controls::click_menu_row(world, choice);
}

pub(super) fn open_view_submenu(
    world: &mut BddWorld,
    view_name: &str,
    submenu: &str,
    first_item: &str,
) {
    ensure_view_branch_open(world);
    open_tree_row_menu(world, view_name);
    live_controls::click_menu_row(world, submenu);
    let _ = live_controls::await_menu_row(world, first_item);
}

pub(super) fn assert_solid_hidden(world: &BddWorld, context: &str) {
    live_controls::eventually(context, || {
        let client = world.client()?;
        let bodies = client
            .body()
            .list(&EmptyObject::default())
            .map_err(|cause| cause.to_string())?
            .bodies
            .unwrap_or_default();
        let any_shown = bodies.iter().any(|it| it.visible);
        (!any_shown)
            .then_some(())
            .ok_or_else(|| format!("expected no visible solid body, got {bodies:?}"))
    });
}

pub(super) fn select_all_and_type(world: &mut BddWorld, field_name: &str, value: &str) {
    let field = live_controls::await_control(world, "text", field_name);
    live_controls::click_node(world, &field);
    let (key_a, _) = crate::ascii_to_keysym('a').expect("keysym for 'a'");
    world
        .key_combo(&[crate::KEYSYM_CONTROL_L], key_a)
        .expect("Ctrl+A select all");
    world.tap_key("BackSpace").expect("clear field");
    if !value.is_empty() {
        type_text(world, value);
    }
    live_controls::eventually("typed field value", || {
        let current = live_controls::control(world, "text", field_name)?;
        (current.value == value)
            .then_some(())
            .ok_or_else(|| format!("expected {field_name:?}={value:?}, got {:?}", current.value))
    });
}

pub(super) fn ensure_named_model_state(world: &mut BddWorld, name: &str, activate: bool) -> u64 {
    ensure_part_with_browser(world);
    let existing = world
        .client()
        .expect("wire client")
        .model_states()
        .list(&EmptyObject::default())
        .expect("modelStates.list should succeed")
        .model_states
        .unwrap_or_default();
    let id = if let Some(found) = existing.into_iter().find(|m| m.name == name) {
        found.id
    } else {
        world
            .client()
            .expect("wire client")
            .model_states()
            .create(&CreateModelStateArgs {
                name: name.to_owned(),
                ..Default::default()
            })
            .expect("modelStates.create should succeed")
            .model_state
            .id
    };
    if activate {
        world
            .client()
            .expect("wire client")
            .model_states()
            .activate(&RepRef { id })
            .expect("modelStates.activate should succeed");
    }
    id
}
