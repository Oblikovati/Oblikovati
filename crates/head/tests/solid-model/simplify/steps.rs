// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Part Simplify presets, range fields, advanced options, and size/mode controls (#3918).
mod setup;
mod steps_envelopes;

use super::super::*;
use cucumber::{given, then, when};
use oblikovati_model::feature::simplify::{
    SimplifyBodyMode, SimplifyEnvelopeMode, SimplifyPreset, SimplifyRemovalMode,
};
use setup::{
    SIMPLIFY_WINDOW, assert_removal_modes, click_simplify_control,
    create_simplify1_without_size_exclusion, current_preview_request, double_click_simplify1,
    enter_field_under_label, open_simplify_ribbon, select_combo_under_label, set_advanced_option,
    set_exclude_by_size, simplify_panel_text, simplify_preview_ready,
};

#[given("the part is displayed in 3D Model")]
fn part_displayed_in_3d_model(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().authoring,
        oblikovati_gui::GuiAuthoringContext::Part
    );
}

#[when("Simplify is clicked")]
fn click_simplify(world: &mut ApplicationWorld) {
    open_simplify_ribbon(world);
}

#[then("the Properties panel displays presets and simplification controls.")]
fn panel_displays_presets_and_controls(world: &mut ApplicationWorld) {
    let text = simplify_panel_text(world);
    assert!(text.contains("Preset"), "expected Preset in {text}");
    assert!(
        text.contains("ExcludeBodiesbysize"),
        "expected Exclude Bodies by size in {text}"
    );
    assert!(
        text.contains("ReplacewithEnvelopes"),
        "expected Replace with Envelopes in {text}"
    );
    assert!(
        text.contains("RemoveFeatures"),
        "expected Remove Features in {text}"
    );
}

#[given("Simplify is open with the moderate-detail preset active")]
fn open_simplify_moderate_detail(world: &mut ApplicationWorld) {
    open_simplify_ribbon(world);
    assert_eq!(
        current_preview_request(world).preset,
        SimplifyPreset::ModerateDetail
    );
}

#[when("No Simplification is selected")]
fn select_no_simplification(world: &mut ApplicationWorld) {
    select_combo_under_label(world, "Preset", "No Simplification");
}

#[then("Exclude Bodies by size is unchecked")]
fn exclude_by_size_unchecked(world: &mut ApplicationWorld) {
    assert!(!current_preview_request(world).exclude_by_size);
}

#[then("the displayed removal categories are set to None.")]
fn removal_categories_set_to_none(world: &mut ApplicationWorld) {
    let req = current_preview_request(world);
    assert_eq!(req.remove_holes.mode, SimplifyRemovalMode::None);
    assert_eq!(req.remove_fillets.mode, SimplifyRemovalMode::None);
    assert_eq!(req.remove_chamfers.mode, SimplifyRemovalMode::None);
    assert_eq!(req.remove_pockets.mode, SimplifyRemovalMode::None);
    assert_eq!(req.remove_embosses.mode, SimplifyRemovalMode::None);
    assert_eq!(req.remove_tunnels, SimplifyRemovalMode::None);
}

#[given("Simplify is open and the Hole removal menu is open")]
fn simplify_open_hole_menu(world: &mut ApplicationWorld) {
    open_simplify_ribbon(world);
}

#[when("Range is selected")]
fn select_hole_range(world: &mut ApplicationWorld) {
    select_combo_under_label(world, "Hole", "Range");
}

#[then("a Max. Diameter field appears.")]
fn max_diameter_field_appears(world: &mut ApplicationWorld) {
    let text = simplify_panel_text(world);
    assert!(
        text.contains("Max.Diameter"),
        "expected Max. Diameter in {text}"
    );
}

#[given("Simplify is open with an envelope preview for the solid displayed")]
fn simplify_open_with_envelope_preview(world: &mut ApplicationWorld) {
    open_simplify_ribbon(world);
    set_exclude_by_size(world, false);
    click_simplify_control(world, "All");
    assert_eq!(
        current_preview_request(world).envelope_mode,
        SimplifyEnvelopeMode::AllInOne
    );
    assert!(simplify_preview_ready(world));
    assert!(world.state().extrude_preview_active);
}

#[then("the panel closes and the preview is removed.")]
fn panel_closes_and_preview_removed(world: &mut ApplicationWorld) {
    assert!(super::super::diagnostics::window_geometry(SIMPLIFY_WINDOW).is_none());
    assert!(!world.state().extrude_preview_active);
}

#[given("Simplify is open with size-based exclusion cleared")]
fn simplify_open_size_exclusion_cleared(world: &mut ApplicationWorld) {
    open_simplify_ribbon(world);
    set_exclude_by_size(world, false);
}

#[then("the properties panel closes and the part view returns.")]
fn panel_closes_and_part_returns(world: &mut ApplicationWorld) {
    assert!(super::super::diagnostics::window_geometry(SIMPLIFY_WINDOW).is_none());
    assert!(!world.state().extrude_preview_active);
    assert_eq!(
        world.state().authoring,
        oblikovati_gui::GuiAuthoringContext::Part
    );
}

#[given("the user confirms Simplify with size-based exclusion disabled, creating Simplify1")]
fn confirm_simplify1(world: &mut ApplicationWorld) {
    create_simplify1_without_size_exclusion(world);
}

#[when("the user finds Simplify1 in the browser and double-clicks it")]
fn double_click_simplify1_in_browser(world: &mut ApplicationWorld) {
    double_click_simplify1(world);
}

#[then("its properties reopen with size-based exclusion cleared")]
fn reopened_with_size_exclusion_cleared(world: &mut ApplicationWorld) {
    assert!(super::super::diagnostics::window_geometry(SIMPLIFY_WINDOW).is_some());
    assert!(!current_preview_request(world).exclude_by_size);
}

#[when("the user cancels editing")]
fn cancel_editing_simplify(world: &mut ApplicationWorld) {
    click_simplify_control(world, "Cancel");
}

#[then("the panel closes and Simplify1 remains in the browser.")]
fn panel_closes_simplify1_remains(world: &mut ApplicationWorld) {
    assert!(super::super::diagnostics::window_geometry(SIMPLIFY_WINDOW).is_none());
    let browser = world.state().browser.expect("expected Model browser");
    assert!(browser.features.iter().any(|f| f.name == "Simplify1"));
}

#[given("Simplify1 is open for editing")]
fn simplify1_open_for_editing(world: &mut ApplicationWorld) {
    double_click_simplify1(world);
}

#[when("the user selects Range for Hole, Fillet and Chamfer")]
fn select_range_hole_fillet_chamfer(world: &mut ApplicationWorld) {
    select_combo_under_label(world, "Hole", "Range");
    select_combo_under_label(world, "Fillet", "Range");
    select_combo_under_label(world, "Chamfer", "Range");
}

#[then("the panel displays Max. Diameter, Max. Radius and Max. Distance respectively.")]
fn displays_diameter_radius_distance(world: &mut ApplicationWorld) {
    let text = simplify_panel_text(world);
    assert!(
        text.contains("Max.Diameter"),
        "missing Max. Diameter: {text}"
    );
    assert!(text.contains("Max.Radius"), "missing Max. Radius: {text}");
    assert!(
        text.contains("Max.Distance"),
        "missing Max. Distance: {text}"
    );
}

#[given("the user sets Hole, Fillet and Chamfer to All and accepts the edit")]
fn set_hole_fillet_chamfer_all_and_accept(world: &mut ApplicationWorld) {
    double_click_simplify1(world);
    select_combo_under_label(world, "Hole", "All");
    select_combo_under_label(world, "Fillet", "All");
    select_combo_under_label(world, "Chamfer", "All");
    click_simplify_control(world, "OK");
}

#[given("Simplify1 is reopened for editing")]
fn simplify1_reopened_for_editing(world: &mut ApplicationWorld) {
    double_click_simplify1(world);
}

#[when("the user selects Range for each and cancels the edit")]
fn select_range_each_and_cancel(world: &mut ApplicationWorld) {
    select_combo_under_label(world, "Hole", "Range");
    select_combo_under_label(world, "Fillet", "Range");
    select_combo_under_label(world, "Chamfer", "Range");
    click_simplify_control(world, "Cancel");
}

#[then("reopening Simplify1 displays All for those selectors.")]
fn reopening_displays_all(world: &mut ApplicationWorld) {
    double_click_simplify1(world);
    assert_removal_modes(
        world,
        SimplifyRemovalMode::All,
        SimplifyRemovalMode::All,
        SimplifyRemovalMode::All,
    );
}

#[when("the user chooses Range for Pocket and Emboss")]
fn choose_range_pocket_emboss(world: &mut ApplicationWorld) {
    select_combo_under_label(world, "Pocket", "Range");
    select_combo_under_label(world, "Emboss", "Range");
}

#[then("Max. Depth and Max. Height fields appear respectively.")]
fn max_depth_height_appear(world: &mut ApplicationWorld) {
    let text = simplify_panel_text(world);
    assert!(text.contains("Max.Depth"), "missing Max. Depth: {text}");
    assert!(text.contains("Max.Height"), "missing Max. Height: {text}");
}

#[given("the user sets Tunnel to All and accepts the edit")]
fn set_tunnel_all_and_accept(world: &mut ApplicationWorld) {
    double_click_simplify1(world);
    select_combo_under_label(world, "Tunnel", "All");
    click_simplify_control(world, "OK");
}

#[when("the user chooses None from its selector")]
fn choose_tunnel_none(world: &mut ApplicationWorld) {
    select_combo_under_label(world, "Tunnel", "None");
}

#[then("the Tunnel selector displays None")]
fn tunnel_displays_none(world: &mut ApplicationWorld) {
    assert_eq!(
        current_preview_request(world).remove_tunnels,
        SimplifyRemovalMode::None
    );
}

#[then("the user can cancel the edit.")]
fn user_can_cancel_edit(world: &mut ApplicationWorld) {
    click_simplify_control(world, "Cancel");
    assert!(super::super::diagnostics::window_geometry(SIMPLIFY_WINDOW).is_none());
}

#[given("the user checks Fill internal voids and Remove internal bodies and accepts the edit")]
fn check_advanced_and_accept(world: &mut ApplicationWorld) {
    double_click_simplify1(world);
    set_advanced_option(world, "Fill internal voids", true);
    set_advanced_option(world, "Remove internal bodies", true);
    click_simplify_control(world, "OK");
}

#[when("the user clears both options and clicks Cancel")]
fn clear_advanced_and_cancel(world: &mut ApplicationWorld) {
    set_advanced_option(world, "Fill internal voids", false);
    set_advanced_option(world, "Remove internal bodies", false);
    click_simplify_control(world, "Cancel");
}

#[when("the user reopens Simplify1")]
fn reopen_simplify1_when(world: &mut ApplicationWorld) {
    double_click_simplify1(world);
}

#[then("both options are checked.")]
fn both_advanced_checked(world: &mut ApplicationWorld) {
    let req = current_preview_request(world);
    assert!(req.fill_internal_voids);
    assert!(req.remove_internal_bodies);
}

#[given("the user reopens Simplify1 for editing")]
fn reopen_simplify1_given(world: &mut ApplicationWorld) {
    double_click_simplify1(world);
}

#[when("the user enables Exclude Bodies by size and enters 1000 mm as Max. Diagonal")]
fn enable_size_exclusion_1000mm(world: &mut ApplicationWorld) {
    set_exclude_by_size(world, true);
    enter_field_under_label(world, "Max. Diagonal", "1000 mm");
}

#[then("Exclude displays 7 / 8 Bodies")]
fn exclude_displays_7_of_8(world: &mut ApplicationWorld) {
    let text = simplify_panel_text(world);
    assert!(
        text.contains("7/8Bodies"),
        "expected 7 / 8 Bodies in {text}"
    );
}

#[when("the user replaces the value with 1 mm")]
fn replace_max_diagonal_1mm(world: &mut ApplicationWorld) {
    enter_field_under_label(world, "Max. Diagonal", "1 mm");
}

#[then("Exclude displays 1 / 8 Bodies.")]
fn exclude_displays_1_of_8(world: &mut ApplicationWorld) {
    let text = simplify_panel_text(world);
    assert!(
        text.contains("1/8Bodies"),
        "expected 1 / 8 Bodies in {text}"
    );
}

#[given("the user reopens Simplify1 for editing with Exclude showing Select Bodies")]
fn reopen_simplify1_exclude_select_bodies(world: &mut ApplicationWorld) {
    double_click_simplify1(world);
    let text = simplify_panel_text(world);
    assert!(
        text.contains("SelectBodies"),
        "expected Select Bodies in {text}"
    );
}

#[when("the user clicks the icon beside the selector")]
fn click_mode_icon_first(world: &mut ApplicationWorld) {
    let before = current_preview_request(world).body_mode;
    for _ in 0..3 {
        click_simplify_control(world, "<->");
        if current_preview_request(world).body_mode != before {
            return;
        }
    }
}

#[then("the selector changes to Include and displays 8 / 8 Bodies")]
fn selector_changes_to_include_8_of_8(world: &mut ApplicationWorld) {
    assert_eq!(
        current_preview_request(world).body_mode,
        SimplifyBodyMode::Include
    );
    let text = simplify_panel_text(world);
    assert!(text.contains("Include"), "expected Include in {text}");
    assert!(
        text.contains("8/8Bodies"),
        "expected 8 / 8 Bodies in {text}"
    );
}

#[when("the user clicks the icon again")]
fn click_mode_icon_again(world: &mut ApplicationWorld) {
    click_simplify_control(world, "<->");
}

#[then("the selector returns to Exclude and displays Select Bodies.")]
fn selector_returns_to_exclude_select_bodies(world: &mut ApplicationWorld) {
    assert_eq!(
        current_preview_request(world).body_mode,
        SimplifyBodyMode::Exclude
    );
    let text = simplify_panel_text(world);
    assert!(text.contains("Exclude"), "expected Exclude in {text}");
    assert!(
        text.contains("SelectBodies"),
        "expected Select Bodies in {text}"
    );
}
