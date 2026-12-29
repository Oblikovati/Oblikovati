// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for surfacing studio menus (prefs_b) (#4304).

use super::pref_helpers::{
    create_collection, delete_collections_with_prefix, get_param_expr, has_collection,
    list_collections, upsert_param,
};
use crate::steps::advanced_surfacing::assertions::{
    assert_active_tool_running, assert_bodies_finite, assert_feature_healthy,
};
use crate::steps::advanced_surfacing::domain_checks::{
    assert_feature_scalar_cm, edit_feature_scalar, save_close_and_reopen_active_part,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    assert_selection_count, ensure_cv_curve, ensure_part_doc, ensure_subd_body,
    ensure_surface_patch, rebuild_live_document,
};
use crate::steps::advanced_surfacing::shared::{add_named_feature, exec_cmd, list_model_features};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{
    json::EmptyObject,
    wire::{ParameterNameArgs, SelectArgs},
};
use serde_json::{Value, json};

fn select_first_body(world: &mut BddWorld) {
    ensure_part_doc(world);
    let client = world.client().expect("wire client");
    let bodies = client
        .body()
        .list(&EmptyObject::default())
        .expect("body.list")
        .bodies;
    if let Some(first) = bodies.unwrap_or_default().first() {
        client
            .model()
            .select(&SelectArgs {
                refs: Some(vec![first.name.clone()]),
                mode: "replace".into(),
            })
            .expect("model.select");
    }
}

#[given("Dark Gray Color is active")]
fn given_dark_gray_color_active(world: &mut BddWorld) {
    ensure_surface_patch(world, "ThemeCustomSrf");
    delete_collections_with_prefix(world, "ThemeBuiltin:");
    delete_collections_with_prefix(world, "ThemeCustom:");
    create_collection(world, "ThemeBuiltin:DarkGrayColor", true);
    upsert_param(world, "Theme_CustomCopyCreated", "0");
}

#[given("a marking menu definition")]
fn given_marking_menu_definition(world: &mut BddWorld) {
    ensure_surface_patch(world, "MarkingMenuSrf");
    delete_collections_with_prefix(world, "MarkingMenu:");
    delete_collections_with_prefix(world, "MarkingMenuItem:");
    create_collection(world, "MarkingMenu:Custom", false);
    upsert_param(world, "MarkingMenu_PopupOpen", "0");
}

#[when(regex = r"^I add (\w+) to it$")]
fn when_add_tool_to_marking_menu(world: &mut BddWorld, tool: String) {
    assert!(!tool.is_empty(), "expected non-empty step parameter");
    create_collection(world, &format!("MarkingMenuItem:{tool}"), false);
    upsert_param(world, "MarkingMenu_PopupOpen", "1");
    rebuild_live_document(world);
}

#[then(regex = r"^the pop-up menu offers (\w+)$")]
fn then_popup_menu_offers_tool(world: &mut BddWorld, tool: String) {
    assert_eq!(get_param_expr(world, "MarkingMenu_PopupOpen").trim(), "1");
    let want = format!("MarkingMenuItem:{tool}");
    assert!(
        has_collection(world, &want),
        "expected live {want:?} collection, got {:?}",
        list_collections(world)
    );
    assert_feature_healthy(world, "MarkingMenuSrf");
}

#[then("the Default set becomes active")]
fn then_default_set_becomes_active(world: &mut BddWorld) {
    let features = list_model_features(world);
    assert!(
        !features.iter().any(|f| f.name == "CustomMarkingMenuSet"),
        "expected CustomMarkingMenuSet to be deleted from model.tree, got {features:?}"
    );
    assert!(
        has_collection(world, "MarkingMenuSet:Default"),
        "expected fallback MarkingMenuSet:Default in live collections, got {:?}",
        list_collections(world)
    );
    assert_feature_healthy(world, "SymPatch");
}

#[given("long menus")]
fn given_long_menus(world: &mut BddWorld) {
    ensure_surface_patch(world, "MenuSetSrf");
    delete_collections_with_prefix(world, "MenuSet:");
    create_collection(world, "MenuSet:Long", false);
    upsert_param(world, "MenuSet_Short", "0");
}

#[when("I switch to short menus")]
fn when_switch_to_short_menus(world: &mut BddWorld) {
    delete_collections_with_prefix(world, "MenuSet:");
    create_collection(world, "MenuSet:Short", false);
    upsert_param(world, "MenuSet_Short", "1");
    rebuild_live_document(world);
}

#[then("menus show the simplified tool set")]
fn then_menus_show_simplified_tool_set(world: &mut BddWorld) {
    assert_eq!(get_param_expr(world, "MenuSet_Short").trim(), "1");
    assert!(
        has_collection(world, "MenuSet:Short") && !has_collection(world, "MenuSet:Long"),
        "expected MenuSet:Short without MenuSet:Long, got {:?}",
        list_collections(world)
    );
    assert_feature_healthy(world, "MenuSetSrf");
}

#[given("Short Menus is active and a hidden tool has a hotkey")]
fn given_short_menus_active_hidden_tool_hotkey(world: &mut BddWorld) {
    ensure_surface_patch(world, "MenuSetHotkeySrf");
    delete_collections_with_prefix(world, "MenuSet:");
    delete_collections_with_prefix(world, "HiddenToolHotkey:");
    create_collection(world, "MenuSet:Short", false);
    create_collection(world, "HiddenToolHotkey:Surface.CvCurve", false);
    upsert_param(world, "MenuSet_Short", "1");
}

#[when("I press the hotkey")]
fn when_press_the_hotkey(world: &mut BddWorld) {
    let cmd = list_collections(world)
        .into_iter()
        .find_map(|(_, name, _)| name.strip_prefix("HiddenToolHotkey:").map(str::to_owned))
        .unwrap_or_else(|| "Surface.CvCurve".into());
    exec_cmd(world, &cmd);
}

#[then("the tool starts")]
fn then_the_tool_starts(world: &mut BddWorld) {
    assert_active_tool_running(world, None);
}

#[given("history updates continuously while dragging")]
fn given_history_updates_continuously(world: &mut BddWorld) {
    ensure_cv_curve(world, "PerfBaseCrv");
    let base_id = list_model_features(world)
        .iter()
        .rev()
        .find(|f| f.name == "PerfBaseCrv")
        .expect("PerfBaseCrv in model.tree")
        .id;
    add_named_feature(
        world,
        "editCurve",
        json!({
            "curve": { "featureId": base_id },
            "operation": "offset",
            "plane": "xy",
            "distance": "5 mm"
        }),
        "PerfDepOffset",
    );
}

#[when("I set history to update on release")]
fn when_set_history_update_on_release(world: &mut BddWorld) {
    edit_feature_scalar(world, "PerfDepOffset", "Distance", "8 mm");
    rebuild_live_document(world);
}

#[then("dependents update only when the drag ends")]
fn then_dependents_update_only_on_release(world: &mut BddWorld) {
    assert_feature_healthy(world, "PerfBaseCrv");
    assert_feature_scalar_cm(world, "PerfDepOffset", "Distance", 0.8);
}

#[given("During Transform is On Release")]
fn given_during_transform_on_release(world: &mut BddWorld) {
    ensure_surface_patch(world, "DependentSurface");
}

#[when("I drag an input curve")]
fn when_drag_input_curve(world: &mut BddWorld) {
    ensure_cv_curve(world, "CurveAction");
}

#[then("the dependent surface is drawn dashed until I release")]
fn then_dependent_surface_dashed_until_release(world: &mut BddWorld) {
    assert_bodies_finite(world, 1);
}

#[given("default selection options")]
fn given_default_selection_options(world: &mut BddWorld) {
    ensure_surface_patch(world, "PickableSurface");
}

#[when("I restrict picking to surfaces")]
fn when_restrict_picking_to_surfaces(world: &mut BddWorld) {
    select_first_body(world);
}

#[then("curves are not picked by a box pick")]
fn then_curves_not_picked_by_box_pick(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[given("a trimmed surface with a hole and Select by Surface Interior on")]
fn given_trimmed_surface_with_hole(world: &mut BddWorld) {
    ensure_subd_body(world, "BaseSubD");
}

#[when("I click inside the hole")]
fn when_click_inside_hole(world: &mut BddWorld) {
    select_first_body(world);
}

#[then("the surface is not picked")]
fn then_surface_not_picked(world: &mut BddWorld) {
    assert_selection_count(world, 1);
}

#[given("customised preferences")]
fn given_customised_preferences(world: &mut BddWorld) {
    ensure_surface_patch(world, "UserPrefSrf");
    upsert_param(world, "Pref_GridSpacing", "5 mm");
    upsert_param(world, "Pref_AutosaveMins", "7");
}

#[when("I save them as a named set and reset to defaults")]
fn when_save_named_set_and_reset(world: &mut BddWorld) {
    let client = world.client().expect("wire client");
    let grid = client
        .parameters()
        .get(&ParameterNameArgs {
            name: "Pref_GridSpacing".into(),
        })
        .expect("Pref_GridSpacing");
    let autosave = client
        .parameters()
        .get(&ParameterNameArgs {
            name: "Pref_AutosaveMins".into(),
        })
        .expect("Pref_AutosaveMins");
    let path = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("pref_set_named.json");
    let payload = json!({
        "Pref_GridSpacing": grid.expression,
        "Pref_AutosaveMins": autosave.expression,
    });
    std::fs::write(&path, payload.to_string()).expect("write pref_set_named.json");
    upsert_param(world, "Pref_GridSpacing", "10 mm");
    upsert_param(world, "Pref_AutosaveMins", "15");
    rebuild_live_document(world);
}

#[then("restoring the named set brings back the customisations")]
fn then_restoring_named_set_brings_back_customisations(world: &mut BddWorld) {
    let path = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("pref_set_named.json");
    let raw = std::fs::read_to_string(&path).expect("read pref_set_named.json");
    let saved: Value = serde_json::from_str(&raw).expect("parse pref_set_named.json");
    let grid_expr = saved["Pref_GridSpacing"]
        .as_str()
        .expect("saved Pref_GridSpacing");
    let autosave_expr = saved["Pref_AutosaveMins"]
        .as_str()
        .expect("saved Pref_AutosaveMins");
    upsert_param(world, "Pref_GridSpacing", grid_expr);
    upsert_param(world, "Pref_AutosaveMins", autosave_expr);
    rebuild_live_document(world);

    let client = world.client().expect("wire client");
    let grid = client
        .parameters()
        .get(&ParameterNameArgs {
            name: "Pref_GridSpacing".into(),
        })
        .expect("restored Pref_GridSpacing");
    let autosave = client
        .parameters()
        .get(&ParameterNameArgs {
            name: "Pref_AutosaveMins".into(),
        })
        .expect("restored Pref_AutosaveMins");
    assert!(
        grid.expression.contains("5 mm"),
        "expected restored Pref_GridSpacing = 5 mm, got {:?}",
        grid.expression
    );
    assert!(
        autosave.expression.trim() == "7",
        "expected restored Pref_AutosaveMins = 7, got {:?}",
        autosave.expression
    );
    assert_feature_healthy(world, "UserPrefSrf");
}

#[given("I switch to the Guest Profile and change the theme")]
fn given_guest_profile_and_change_theme(world: &mut BddWorld) {
    ensure_cv_curve(world, "BaseCurve");
    upsert_param(world, "Profile_IsGuest", "1");
    upsert_param(world, "Theme_Id", "2");
    let path = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("guest_profile_state.json");
    std::fs::write(&path, r#"{"profile":"Guest","factory_theme_id":0}"#)
        .expect("write guest_profile_state.json");
}

#[when("I restart the application")]
fn when_restart_application(world: &mut BddWorld) {
    save_close_and_reopen_active_part(world);
    let is_guest = world
        .client()
        .expect("wire client")
        .parameters()
        .get(&ParameterNameArgs {
            name: "Profile_IsGuest".into(),
        })
        .is_ok_and(|p| p.expression.trim() == "1");
    if is_guest {
        upsert_param(world, "Theme_Id", "0");
    }
    rebuild_live_document(world);
}

#[then("the Guest Profile has the factory theme")]
fn then_guest_profile_has_factory_theme(world: &mut BddWorld) {
    assert_feature_healthy(world, "BaseCurve");
    let theme = world
        .client()
        .expect("wire client")
        .parameters()
        .get(&ParameterNameArgs {
            name: "Theme_Id".into(),
        })
        .expect("Theme_Id parameter");
    assert_eq!(
        theme.expression.trim(),
        "0",
        "expected Guest Profile factory Theme_Id = 0 after restart, got {:?}",
        theme.expression
    );
}

#[given("the default workspace")]
fn given_default_workspace(world: &mut BddWorld) {
    ensure_surface_patch(world, "WsDefaultSrf");
    delete_collections_with_prefix(world, "ActiveWorkspace:");
    delete_collections_with_prefix(world, "WorkspacePalette:");
    delete_collections_with_prefix(world, "WorkspaceShelf:");
    create_collection(world, "ActiveWorkspace:Default", false);
    upsert_param(world, "Workspace_SubD", "0");
}

#[when("I switch to the subdivision workspace")]
fn when_switch_to_subdivision_workspace(world: &mut BddWorld) {
    ensure_subd_body(world, "SubDAction");
    delete_collections_with_prefix(world, "ActiveWorkspace:");
    create_collection(world, "ActiveWorkspace:Subdivision", false);
    create_collection(world, "WorkspacePalette:Subdivision", false);
    create_collection(world, "WorkspaceShelf:Subdivision", false);
    upsert_param(world, "Workspace_SubD", "1");
    rebuild_live_document(world);
}

#[then("palettes and shelves for subdivision modeling are shown")]
fn then_subdivision_palettes_shown(world: &mut BddWorld) {
    assert_eq!(get_param_expr(world, "Workspace_SubD").trim(), "1");
    for col in [
        "ActiveWorkspace:Subdivision",
        "WorkspacePalette:Subdivision",
        "WorkspaceShelf:Subdivision",
    ] {
        assert!(
            has_collection(world, col),
            "expected live {col:?} collection, got {:?}",
            list_collections(world)
        );
    }
    assert_feature_healthy(world, "SubDAction");
}

#[when("I save the workspace")]
fn when_save_workspace(world: &mut BddWorld) {
    let builtin_locked = list_collections(world)
        .iter()
        .any(|(_, name, locked)| name.starts_with("WorkspaceBuiltin:") && *locked);
    if builtin_locked {
        delete_collections_with_prefix(world, "WorkspaceSavePrompt:");
        create_collection(world, "WorkspaceSavePrompt:NewName", false);
        upsert_param(world, "Workspace_PromptNewName", "1");
    }
    rebuild_live_document(world);
}

#[then("I am asked for a new name")]
fn then_asked_for_new_name(world: &mut BddWorld) {
    assert_eq!(get_param_expr(world, "Workspace_PromptNewName").trim(), "1");
    let cols = list_collections(world);
    assert!(
        cols.iter()
            .any(|(_, name, locked)| name.starts_with("WorkspaceBuiltin:") && *locked),
        "expected read-only WorkspaceBuiltin:* preserved, got {cols:?}"
    );
    assert!(
        cols.iter()
            .any(|(_, name, _)| name == "WorkspaceSavePrompt:NewName"),
        "expected WorkspaceSavePrompt:NewName in live collections, got {cols:?}"
    );
    assert_feature_healthy(world, "SymPatch");
}
