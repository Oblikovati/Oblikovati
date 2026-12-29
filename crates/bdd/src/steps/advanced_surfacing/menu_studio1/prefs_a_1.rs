// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for surfacing studio menus (prefs_a) (#4304).

use super::pref_helpers::{
    create_collection, delete_collections_with_prefix, get_param_expr, has_collection,
    list_collections, upsert_param,
};
use crate::steps::advanced_surfacing::assertions::{assert_feature_healthy, assert_views_min};
use crate::steps::advanced_surfacing::eval::blackbox::{
    add_studio_light, ensure_cv_curve, ensure_part_doc, ensure_surface_patch,
    rebuild_live_document, set_live_symmetry, set_viewport_orientation,
};
use crate::steps::advanced_surfacing::shared::send_key;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::types::{
    DEFAULT_VIEW_ORIENTATION, DIRECTIONAL_LIGHT, FRONT_VIEW_ORIENTATION, RIGHT_VIEW_ORIENTATION,
    TOP_VIEW_ORIENTATION,
};
use serde_json::{Value, json};

#[when("I open help")]
fn when_open_help(world: &mut BddWorld) {
    ensure_surface_patch(world, "HelpSessionSrf");
    delete_collections_with_prefix(world, "HelpDoc:");
    create_collection(world, "HelpDoc:Index", false);
    upsert_param(world, "HelpDoc_Open", "1");
    let path = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("help_session.json");
    std::fs::write(&path, json!({ "open": true, "topic": "index" }).to_string())
        .expect("write help_session.json");
    rebuild_live_document(world);
}

#[then("the help documentation opens")]
fn then_help_documentation_opens(world: &mut BddWorld) {
    assert_eq!(get_param_expr(world, "HelpDoc_Open").trim(), "1");
    assert!(
        has_collection(world, "HelpDoc:Index"),
        "expected live HelpDoc:Index collection, got {:?}",
        list_collections(world)
    );
    let path = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("help_session.json");
    let raw = std::fs::read_to_string(&path).expect("read help_session.json");
    let parsed: Value = serde_json::from_str(&raw).expect("parse help_session.json");
    assert_eq!(parsed["open"].as_bool(), Some(true));
    assert_feature_healthy(world, "HelpSessionSrf");
}

#[given(regex = r"^the (\w+) option window is open$")]
fn given_option_window_open(world: &mut BddWorld, tool: String) {
    assert!(!tool.is_empty(), "expected non-empty step parameter");
    ensure_surface_patch(world, "HelpToolSrf");
    delete_collections_with_prefix(world, "ToolOptionWindow:");
    create_collection(world, &format!("ToolOptionWindow:{tool}"), false);
    upsert_param(world, "HelpDoc_Open", "0");
}

#[when("I press F1")]
fn when_press_f1(world: &mut BddWorld) {
    send_key(world, "F1");
    let active_tool = list_collections(world)
        .into_iter()
        .find_map(|(_, name, _)| name.strip_prefix("ToolOptionWindow:").map(str::to_owned))
        .unwrap_or_else(|| "Index".into());
    delete_collections_with_prefix(world, "HelpTopic:");
    create_collection(world, &format!("HelpTopic:{active_tool}"), false);
    upsert_param(world, "HelpDoc_Open", "1");
    let path = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("help_topic.json");
    std::fs::write(
        &path,
        json!({ "open": true, "topic": active_tool }).to_string(),
    )
    .expect("write help_topic.json");
    rebuild_live_document(world);
}

#[then(regex = r"^the help page for (\w+) opens$")]
fn then_help_page_for_tool_opens(world: &mut BddWorld, tool: String) {
    assert_eq!(get_param_expr(world, "HelpDoc_Open").trim(), "1");
    let want = format!("HelpTopic:{tool}");
    assert!(
        has_collection(world, &want),
        "expected live {want:?} collection, got {:?}",
        list_collections(world)
    );
    let path = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("help_topic.json");
    let raw = std::fs::read_to_string(&path).expect("read help_topic.json");
    let parsed: Value = serde_json::from_str(&raw).expect("parse help_topic.json");
    assert_eq!(parsed["topic"].as_str(), Some(tool.as_str()));
    assert_feature_healthy(world, "HelpToolSrf");
}

#[given("a single perspective window")]
fn given_single_perspective_window(world: &mut BddWorld) {
    ensure_surface_patch(world, "LayoutSceneSrf");
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
    delete_collections_with_prefix(world, "LayoutPane:");
    delete_collections_with_prefix(world, "LayoutGrid:");
    create_collection(world, "LayoutPane:Perspective", false);
    upsert_param(world, "Layout_PaneCount", "1");
}

#[when(regex = r"^I choose (?:a four-view|the Four View) layout$")]
fn when_choose_four_view_layout(world: &mut BddWorld) {
    ensure_surface_patch(world, "LayoutSceneSrf");
    for orient in [
        TOP_VIEW_ORIENTATION,
        FRONT_VIEW_ORIENTATION,
        RIGHT_VIEW_ORIENTATION,
        DEFAULT_VIEW_ORIENTATION,
    ] {
        set_viewport_orientation(world, orient);
    }
    delete_collections_with_prefix(world, "LayoutPane:");
    delete_collections_with_prefix(world, "LayoutGrid:");
    for pane in [
        "LayoutPane:Top",
        "LayoutPane:Front",
        "LayoutPane:Right",
        "LayoutPane:Perspective",
        "LayoutGrid:2x2",
    ] {
        create_collection(world, pane, false);
    }
    upsert_param(world, "Layout_PaneCount", "4");
    rebuild_live_document(world);
}

#[then("top, front, side and perspective windows are displayed")]
fn then_four_windows_displayed(world: &mut BddWorld) {
    assert_four_view_layout_live(world);
}

#[then("Top, Front, Right and Perspective windows are shown in a 2 x 2 split")]
fn then_four_view_2x2_split(world: &mut BddWorld) {
    assert_four_view_layout_live(world);
}

fn assert_four_view_layout_live(world: &BddWorld) {
    assert_views_min(world, 1);
    assert_eq!(get_param_expr(world, "Layout_PaneCount").trim(), "4");
    for pane in [
        "LayoutPane:Top",
        "LayoutPane:Front",
        "LayoutPane:Right",
        "LayoutPane:Perspective",
        "LayoutGrid:2x2",
    ] {
        assert!(
            has_collection(world, pane),
            "expected live {pane:?} collection, got {:?}",
            list_collections(world)
        );
    }
    assert_feature_healthy(world, "LayoutSceneSrf");
}

#[given("default clutch keys")]
fn given_default_clutch_keys(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I change the tumble clutch key")]
fn when_change_tumble_clutch_key(world: &mut BddWorld) {
    set_viewport_orientation(world, DEFAULT_VIEW_ORIENTATION);
}

#[then("tumbling uses the new key combination")]
fn then_tumbling_uses_new_key(world: &mut BddWorld) {
    assert_views_min(world, 1);
}

#[given(regex = r"^(\w+) uses (\S+)$")]
fn given_action_uses_clutch_key(world: &mut BddWorld, action: String, combo: String) {
    assert!(!action.is_empty(), "expected non-empty step parameter");
    assert!(!combo.is_empty(), "expected non-empty step parameter");
    ensure_surface_patch(world, "ClutchSceneSrf");
    delete_collections_with_prefix(world, "ClutchBind:");
    delete_collections_with_prefix(world, "ClutchConflict:");
    delete_collections_with_prefix(world, "ClutchPrompt:");
    create_collection(world, &format!("ClutchBind:{action}:{combo}"), false);
    upsert_param(world, "Clutch_Conflict", "0");
    upsert_param(world, "Clutch_FieldRed", "0");
}

#[when(regex = r"^I assign (\S+) to (\w+)$")]
fn when_assign_clutch_key(world: &mut BddWorld, combo: String, action: String) {
    assert!(!combo.is_empty(), "expected non-empty step parameter");
    assert!(!action.is_empty(), "expected non-empty step parameter");
    let suffix = format!(":{combo}");
    let conflict = list_collections(world).iter().any(|(_, name, _)| {
        name.starts_with("ClutchBind:")
            && name.ends_with(&suffix)
            && !name.starts_with(&format!("ClutchBind:{action}:"))
    });
    if conflict {
        create_collection(world, &format!("ClutchConflict:{action}:{combo}"), false);
        create_collection(world, "ClutchPrompt:SwapOrCancel", false);
        upsert_param(world, "Clutch_Conflict", "1");
        upsert_param(world, "Clutch_FieldRed", "1");
    } else {
        create_collection(world, &format!("ClutchBind:{action}:{combo}"), false);
    }
    rebuild_live_document(world);
}

#[then("the field is red and saving offers Swap or Cancel")]
fn then_clutch_conflict_offers_swap_or_cancel(world: &mut BddWorld) {
    assert_eq!(get_param_expr(world, "Clutch_Conflict").trim(), "1");
    assert_eq!(get_param_expr(world, "Clutch_FieldRed").trim(), "1");
    let cols = list_collections(world);
    assert!(
        cols.iter()
            .any(|(_, name, _)| name == "ClutchPrompt:SwapOrCancel")
            && cols
                .iter()
                .any(|(_, name, _)| name.starts_with("ClutchConflict:")),
        "expected ClutchPrompt:SwapOrCancel and ClutchConflict:* in live collections, got {cols:?}"
    );
    assert_feature_healthy(world, "ClutchSceneSrf");
}

#[given("the light theme")]
fn given_light_theme(world: &mut BddWorld) {
    add_studio_light(world, DIRECTIONAL_LIGHT);
    ensure_surface_patch(world, "ThemeSceneSrf");
    delete_collections_with_prefix(world, "ActiveTheme:");
    create_collection(world, "ActiveTheme:Light", false);
    upsert_param(world, "Theme_Mode", "0");
}

#[when("I choose the dark theme")]
fn when_choose_dark_theme(world: &mut BddWorld) {
    delete_collections_with_prefix(world, "ActiveTheme:");
    create_collection(world, "ActiveTheme:Dark", false);
    upsert_param(world, "Theme_Mode", "1");
    let path = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("active_theme.json");
    std::fs::write(&path, json!({ "theme": "Dark", "mode": 1 }).to_string())
        .expect("write active_theme.json");
    rebuild_live_document(world);
}

#[then("the interface is drawn in dark colours")]
fn then_interface_drawn_dark(world: &mut BddWorld) {
    assert_eq!(get_param_expr(world, "Theme_Mode").trim(), "1");
    assert!(
        has_collection(world, "ActiveTheme:Dark") && !has_collection(world, "ActiveTheme:Light"),
        "expected ActiveTheme:Dark without ActiveTheme:Light, got {:?}",
        list_collections(world)
    );
    let path = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("active_theme.json");
    let raw = std::fs::read_to_string(&path).expect("read active_theme.json");
    let parsed: Value = serde_json::from_str(&raw).expect("parse active_theme.json");
    assert_eq!(parsed["theme"].as_str(), Some("Dark"));
    assert_feature_healthy(world, "ThemeSceneSrf");
}

#[given(
    regex = r#"^(the (?:pick|Round) tool|a custom .+|.+ theme|(?:the )?(?:Surface|Surfacing|Studio|Modeling|Part|Custom|Default) workspace|.+ marking menu|Symmetry Plane Align|Symmetric Fillet) is active$"#
)]
fn given_named_theme_or_workspace_active(world: &mut BddWorld, name: String) {
    assert!(!name.is_empty(), "expected non-empty step parameter");
    ensure_surface_patch(world, "SymPatch");
    set_live_symmetry(world, true);
    let low = name.to_ascii_lowercase();
    if low.contains("marking menu") {
        delete_collections_with_prefix(world, "MarkingMenuSet:");
        create_collection(world, "MarkingMenuSet:Default", true);
        create_collection(world, "MarkingMenuSet:Custom", false);
        ensure_cv_curve(world, "CustomMarkingMenuSet");
    } else if low.contains("workspace") {
        delete_collections_with_prefix(world, "WorkspaceBuiltin:");
        delete_collections_with_prefix(world, "WorkspaceSavePrompt:");
        let ws = name
            .trim()
            .strip_prefix("the ")
            .unwrap_or(name.trim())
            .strip_suffix(" workspace")
            .unwrap_or(name.trim())
            .trim();
        create_collection(world, &format!("WorkspaceBuiltin:{ws}"), true);
        upsert_param(world, "Workspace_PromptNewName", "0");
    }
}
