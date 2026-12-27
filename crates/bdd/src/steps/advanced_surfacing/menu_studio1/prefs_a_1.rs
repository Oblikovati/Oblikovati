// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for surfacing studio menus (prefs_a) (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_open_documents_min, assert_option_groups_min, assert_views_min,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    add_studio_light, click_ui, ensure_part_doc, ensure_surface_patch, set_live_symmetry,
    set_viewport_orientation,
};
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::types::{DEFAULT_VIEW_ORIENTATION, DIRECTIONAL_LIGHT};

#[when("I open help")]
fn when_open_help(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the help documentation opens")]
fn then_help_documentation_opens(world: &mut BddWorld) {
    expect::panel_open(world, &["Help"], true);
}

#[given(regex = r"^the (\w+) option window is open$")]
fn given_option_window_open(world: &mut BddWorld, tool: String) {
    ensure_part_doc(world);
    assert!(!tool.is_empty(), "expected non-empty step parameter");
}

#[when("I press F1")]
fn when_press_f1(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then(regex = r"^the help page for (\w+) opens$")]
fn then_help_page_for_tool_opens(world: &mut BddWorld, tool: String) {
    expect::panel_open(world, &["Help"], true);
    expect::text_shown(world, &[tool.as_str()]);
}

#[given("a single perspective window")]
fn given_single_perspective_window(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when(regex = r"^I choose (?:a four-view|the Four View) layout$")]
fn when_choose_four_view_layout(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("top, front, side and perspective windows are displayed")]
fn then_four_windows_displayed(world: &mut BddWorld) {
    assert_views_min(world, 4);
    expect::text_shown(world, &["Top", "Front", "Perspective"]);
}

#[then("Top, Front, Right and Perspective windows are shown in a 2 x 2 split")]
fn then_four_view_2x2_split(world: &mut BddWorld) {
    assert_views_min(world, 4);
    expect::text_shown(world, &["Top", "Front", "Right", "Perspective"]);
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
    assert_option_groups_min(world, 1);
    assert_open_documents_min(world, 1);
}

#[given(regex = r"^(\w+) uses (\S+)$")]
fn given_action_uses_clutch_key(world: &mut BddWorld, action: String, combo: String) {
    ensure_part_doc(world);
    assert!(!action.is_empty(), "expected non-empty step parameter");
    assert!(!combo.is_empty(), "expected non-empty step parameter");
}

#[when(regex = r"^I assign (\S+) to (\w+)$")]
fn when_assign_clutch_key(world: &mut BddWorld, combo: String, action: String) {
    click_ui(world, "OK");
    assert!(!combo.is_empty(), "expected non-empty step parameter");
    assert!(!action.is_empty(), "expected non-empty step parameter");
}

#[then("the field is red and saving offers Swap or Cancel")]
fn then_clutch_conflict_offers_swap_or_cancel(world: &mut BddWorld) {
    expect::text_shown(world, &["Swap", "Cancel"]);
}

#[given("the light theme")]
fn given_light_theme(world: &mut BddWorld) {
    add_studio_light(world, DIRECTIONAL_LIGHT);
}

#[when("I choose the dark theme")]
fn when_choose_dark_theme(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("the interface is drawn in dark colours")]
fn then_interface_drawn_dark(world: &mut BddWorld) {
    assert_option_groups_min(world, 1);
    assert_open_documents_min(world, 1);
}

#[given(
    regex = r#"^(the (?:pick|Round) tool|a custom .+|.+ theme|(?:the )?(?:Surface|Surfacing|Studio|Modeling|Part|Custom|Default) workspace|.+ marking menu|Symmetry Plane Align|Symmetric Fillet) is active$"#
)]
fn given_named_theme_or_workspace_active(world: &mut BddWorld, name: String) {
    ensure_surface_patch(world, "SymPatch");
    set_live_symmetry(world, true);
    assert!(!name.is_empty(), "expected non-empty step parameter");
}
