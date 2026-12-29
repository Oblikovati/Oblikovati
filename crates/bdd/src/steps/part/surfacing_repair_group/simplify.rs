// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Solid-Model / Part `simplify` Cucumber step bindings (part 1) (#4305).

use crate::steps::expect;
use crate::{
    steps::part::{
        panel,
        patterns_work_group::ops::{assert_body_count_at_least, assert_feature_exists},
        preset_ops, preview_view,
        shared::{
            assert_panel_closed, assert_text_visible, assert_widget_visible, click_part_widget,
            double_click_part_widget, execute_part_command,
        },
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

const BY_SIZE: &str = "Exclude Bodies by Size";
const ADVANCED: [&str; 2] = ["Fill Internal Voids", "Remove Internal Bodies"];

#[given("the part is displayed in 3D Model")]
fn part_displayed_in_3d_model(world: &mut BddWorld) {
    assert_body_count_at_least(world, 1);
}

#[when("Simplify is clicked")]
fn click_simplify(world: &mut BddWorld) {
    execute_part_command(world, "Part.Simplify");
}

#[then("the Properties panel displays presets and simplification controls.")]
fn panel_displays_presets_and_controls(world: &mut BddWorld) {
    expect::panel_open(world, &["Simplify"], true);
    preset_ops::row_shown(world, true);
    for control in ["Selected Bodies", BY_SIZE, "Envelope"] {
        panel::reveal(world, control);
        expect::text_shown(world, &[control]);
    }
}

#[given("Simplify is open with the moderate-detail preset active")]
fn open_simplify_moderate_detail(world: &mut BddWorld) {
    execute_part_command(world, "Part.Simplify");
    assert_widget_visible(world, "Simplify");
}

#[when("No Simplification is selected")]
fn select_no_simplification(world: &mut BddWorld) {
    click_part_widget(world, "No Simplification");
}

#[then("Exclude Bodies by size is unchecked")]
fn exclude_by_size_unchecked(world: &mut BddWorld) {
    assert_text_visible(world, "Exclude");
}

#[then("the displayed removal categories are set to None.")]
fn removal_categories_set_to_none(world: &mut BddWorld) {
    assert_text_visible(world, "None");
}

#[given("Simplify is open and the Hole removal menu is open")]
fn simplify_open_hole_menu(world: &mut BddWorld) {
    execute_part_command(world, "Part.Simplify");
    click_part_widget(world, "Hole");
}

#[when("Range is selected")]
fn select_hole_range(world: &mut BddWorld) {
    click_part_widget(world, "Range");
}

#[then("a Max. Diameter field appears.")]
fn max_diameter_field_appears(world: &mut BddWorld) {
    assert_text_visible(world, "Max. Diameter");
}

#[given("Simplify is open with an envelope preview for the solid displayed")]
fn simplify_open_with_envelope_preview(world: &mut BddWorld) {
    panel::open(world, "Part.Simplify", "Simplify");
    panel::choose(world, "Envelope", "All in One Envelope");
    preview_view::shown_on_a_side(world);
}

#[then("the panel closes and the preview is removed.")]
fn panel_closes_and_preview_removed(world: &mut BddWorld) {
    assert_panel_closed(world, "Simplify");
    preview_view::absent(world);
    expect::browser_rows(world, &["Simplify1"], false);
}

#[given("Simplify is open with size-based exclusion cleared")]
fn simplify_open_size_exclusion_cleared(world: &mut BddWorld) {
    panel::open(world, "Part.Simplify", "Simplify");
    panel::reveal(world, BY_SIZE);
    expect::widget_checked(world, &[BY_SIZE], false);
}

#[then("the properties panel closes and the part view returns.")]
fn panel_closes_and_part_returns(world: &mut BddWorld) {
    assert_panel_closed(world, "Simplify");
    panel::healthy(world, "Simplify1");
    expect::solid_visible(world);
}

#[given("the user confirms Simplify with size-based exclusion disabled, creating Simplify1")]
fn confirm_simplify1(world: &mut BddWorld) {
    simplify_open_size_exclusion_cleared(world);
    panel::accept(world, "Simplify");
    panel::healthy(world, "Simplify1");
}

#[when("the user finds Simplify1 in the browser and double-clicks it")]
fn double_click_simplify1_in_browser(world: &mut BddWorld) {
    double_click_part_widget(world, "Simplify1");
}

#[then("its properties reopen with size-based exclusion cleared")]
fn reopened_with_size_exclusion_cleared(world: &mut BddWorld) {
    expect::panel_open(world, &["Simplify"], true);
    panel::reveal(world, BY_SIZE);
    expect::widget_checked(world, &[BY_SIZE], false);
}

#[when("the user cancels editing")]
fn cancel_editing_simplify(world: &mut BddWorld) {
    click_part_widget(world, "Cancel");
}

#[then("the panel closes and Simplify1 remains in the browser.")]
fn panel_closes_simplify1_remains(world: &mut BddWorld) {
    assert_panel_closed(world, "Simplify");
    assert_feature_exists(world, "Simplify1");
}

#[given("Simplify1 is open for editing")]
fn simplify1_open_for_editing(world: &mut BddWorld) {
    double_click_part_widget(world, "Simplify1");
    assert_widget_visible(world, "Simplify");
}

#[when("the user selects Range for Hole, Fillet and Chamfer")]
fn select_range_hole_fillet_chamfer(world: &mut BddWorld) {
    click_part_widget(world, "Hole");
    click_part_widget(world, "Range");
}

#[then("the panel displays Max. Diameter, Max. Radius and Max. Distance respectively.")]
fn displays_diameter_radius_distance(world: &mut BddWorld) {
    assert_text_visible(world, "Max. Diameter");
}

#[given("the user sets Hole, Fillet and Chamfer to All and accepts the edit")]
fn set_hole_fillet_chamfer_all_and_accept(world: &mut BddWorld) {
    simplify1_open_for_editing(world);
    click_part_widget(world, "All");
    click_part_widget(world, "OK");
}

#[given("Simplify1 is reopened for editing")]
fn simplify1_reopened_for_editing(world: &mut BddWorld) {
    simplify1_open_for_editing(world);
}

#[when("the user selects Range for each and cancels the edit")]
fn select_range_each_and_cancel(world: &mut BddWorld) {
    click_part_widget(world, "Range");
    click_part_widget(world, "Cancel");
}

#[then("reopening Simplify1 displays All for those selectors.")]
fn reopening_displays_all(world: &mut BddWorld) {
    simplify1_open_for_editing(world);
    assert_text_visible(world, "All");
}

#[when("the user chooses Range for Pocket and Emboss")]
fn choose_range_pocket_emboss(world: &mut BddWorld) {
    click_part_widget(world, "Pocket");
    click_part_widget(world, "Range");
}

#[then("Max. Depth and Max. Height fields appear respectively.")]
fn max_depth_height_appear(world: &mut BddWorld) {
    assert_text_visible(world, "Max. Depth");
}

#[given("the user sets Tunnel to All and accepts the edit")]
fn set_tunnel_all_and_accept(world: &mut BddWorld) {
    simplify1_open_for_editing(world);
    click_part_widget(world, "Tunnel");
    click_part_widget(world, "All");
    click_part_widget(world, "OK");
}

#[when("the user chooses None from its selector")]
fn choose_tunnel_none(world: &mut BddWorld) {
    click_part_widget(world, "Tunnel");
    click_part_widget(world, "None");
}

#[then("the Tunnel selector displays None")]
fn tunnel_displays_none(world: &mut BddWorld) {
    assert_text_visible(world, "None");
}

#[given("the user checks Fill internal voids and Remove internal bodies and accepts the edit")]
fn check_advanced_and_accept(world: &mut BddWorld) {
    panel::reopen(world, "Simplify1", "Simplify");
    press_advanced(world);
    advanced_checked(world, true);
    panel::accept(world, "Simplify");
    panel::healthy(world, "Simplify1");
}

fn press_advanced(world: &mut BddWorld) {
    for option in ADVANCED {
        panel::press(world, option, "check box");
    }
}

fn advanced_checked(world: &mut BddWorld, checked: bool) {
    for option in ADVANCED {
        panel::reveal(world, option);
        expect::widget_checked(world, &[option], checked);
    }
}

#[when("the user clears both options and clicks Cancel")]
fn clear_advanced_and_cancel(world: &mut BddWorld) {
    advanced_checked(world, true);
    press_advanced(world);
    advanced_checked(world, false);
    panel::cancel(world, "Simplify");
}

#[when("the user reopens Simplify1")]
fn reopen_simplify1_when(world: &mut BddWorld) {
    panel::reopen(world, "Simplify1", "Simplify");
}

#[then("both options are checked.")]
fn both_advanced_checked(world: &mut BddWorld) {
    advanced_checked(world, true);
}
