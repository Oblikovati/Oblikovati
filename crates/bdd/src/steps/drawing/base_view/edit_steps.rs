// SPDX-License-Identifier: GPL-2.0-only
//! The change of a placed base view: its style, its scale, and its orientation.

use super::{assert_child_row, base, child, edit_base, model_path};
use crate::{
    steps::{
        drawing::{
            frame_probe::assert_filled,
            helpers::click_dialog_button_live,
            panel_fields::{choose_option, enter_text},
            view_ui::{
                PREVIEW, VIEW_PANEL, cancel_view_panel, click_button_of, confirm_view_panel,
                place_base_view, start_base_view_of, view_on_screen, wait_for_marks,
            },
        },
        expect,
    },
    wait::wait_for,
    world::BddWorld,
};
use cucumber::{given, then, when};
use std::time::Duration;

const FAR_SCALE: &str = "1:100";
/// The change from 1:100 to 1:4.
const GROWTH: f64 = 25.0;
const PREVIEW_TIME: Duration = Duration::from_secs(4);

#[given(
    "the user places a Front base view and an aligned projected view below it, then confirms both"
)]
fn place_base_and_projected(world: &mut BddWorld) {
    place_base_view(world, "1:1", true);
}

#[given("a base view with a projected child is placed on a sheet")]
#[given("a front base view has a projected child")]
fn verify_base_with_projected_child(world: &mut BddWorld) {
    assert_eq!(base(world).orientation, "front");
    assert_eq!(child(world).base_view, base(world).name);
}

#[when("I double-click the base view")]
fn double_click_base_view(world: &mut BddWorld) {
    edit_base(world);
}

#[then("the Drawing View form reopens with its source, identifier and scale")]
fn verify_form_reopened(world: &mut BddWorld) {
    let base = base(world);
    expect::panel_open(world, &[VIEW_PANEL], true);
    expect::field_value(world, "File", &model_path(world));
    expect::field_value(world, "View Identifier", &base.name);
    expect::field_value(world, "Scale", "1:1");
}

#[then("the source file control is disabled")]
fn verify_source_file_disabled(world: &mut BddWorld) {
    expect::field_enabled(world, "File", false);
}

#[when("I select the shaded view style and confirm")]
fn select_shaded_style_and_confirm(world: &mut BddWorld) {
    choose_option(world, "Style", "Shaded");
    confirm_view_panel(world);
}

#[then("the base and projected views are displayed shaded")]
fn verify_views_shaded(world: &mut BddWorld) {
    for view in [base(world), child(world)] {
        let place = view_on_screen(world, &view.name);
        assert_filled(world, &view.name, place);
    }
}

#[given(
    "the user sets scale to 1:100, places a Front base view and an aligned projected view below it, and confirms both"
)]
fn place_both_at_1_100(world: &mut BddWorld) {
    place_base_view(world, FAR_SCALE, true);
}

#[given(
    "the user starts Base View, selects that model, sets scale to 1:100, and places a Front base view and an aligned projected view"
)]
fn start_and_place_both_at_1_100(world: &mut BddWorld) {
    let model = model_path(world);
    start_base_view_of(world, &model);
    place_base_view(world, FAR_SCALE, true);
}

#[given("a base view at scale 1 to 100 has a projected child")]
fn verify_base_at_1_100(world: &mut BddWorld) {
    assert_far_scale(world);
    assert_eq!(child(world).base_view, base(world).name);
}

fn assert_far_scale(world: &BddWorld) {
    // tol:test — the scale comes from a division of decimal numbers.
    let scale = base(world).scale;
    assert!((scale - 0.01).abs() < 1e-9, "scale {scale}: expected 0.01");
}

#[when("I edit the base view and select scale 1 to 4")]
fn edit_base_view_select_1_4(world: &mut BddWorld) {
    edit_base(world);
    enter_text(world, "Scale", "1:4");
}

#[then("the base view preview becomes larger")]
fn verify_preview_larger(world: &mut BddWorld) {
    // The drawing keeps the small view until OK.
    let small = f64::from(view_on_screen(world, &base(world).name)[2].max(1));
    let mut width = 0.0;
    let grown = wait_for(PREVIEW_TIME, || {
        width = f64::from(wait_for_marks(world, PREVIEW, 1)[0][2]);
        (width > 0.5 * GROWTH * small).then_some(())
    });
    assert!(
        grown.is_some(),
        "width {width}: expected near {GROWTH} x {small}"
    );
}

#[then("the template title-block scale displays 1 to 4")]
fn verify_title_block_1_4(world: &mut BddWorld) {
    expect::text_shown(world, &["Scale 1:4 Sheet"]);
}

#[when("I cancel the edit")]
fn cancel_edit(world: &mut BddWorld) {
    if !crate::steps::assembly::shared_dialog::active_document_is_drawing(world) {
        if world.find_widget("Cancel").is_ok() {
            click_dialog_button_live(world, "Cancel");
        } else {
            world.tap_key("Escape").expect("cancel active edit");
        }
        return;
    }
    cancel_view_panel(world);
}

#[then("the base view returns to its previous size")]
fn verify_base_returns_to_previous_size(world: &mut BddWorld) {
    wait_for_marks(world, PREVIEW, 0);
    assert_far_scale(world);
}

#[then("the title-block scale returns to 1 to 100")]
fn verify_title_block_1_100(world: &mut BddWorld) {
    expect::text_shown(world, &["Scale 1:100 Sheet"]);
}

#[then("the projected child remains attached to the base view")]
fn verify_projected_remains_attached(world: &mut BddWorld) {
    assert_child_row(world);
}

#[when("I edit the base view and select Top on the orientation control")]
fn edit_base_view_select_top(world: &mut BddWorld) {
    edit_base(world);
    wait_for_marks(world, PREVIEW, 1);
    choose_option(world, "Orientation", "Top");
}

#[then("the base view preview changes to the top projection")]
fn verify_preview_top_projection(world: &mut BddWorld) {
    let front = view_on_screen(world, &base(world).name);
    let changed = wait_for(PREVIEW_TIME, || {
        let top = wait_for_marks(world, PREVIEW, 1)[0];
        (top[2..] != front[2..]).then_some(top)
    });
    assert!(
        changed.is_some(),
        "preview: expected a size other than {front:?}"
    );
    assert_eq!(base(world).orientation, "front", "no change before OK");
}

#[when("I confirm the edit")]
fn confirm_edit(world: &mut BddWorld) {
    click_dialog_button_live(world, "OK");
}

#[then("a warning identifies the projected child as a dependent view to update")]
fn verify_dependent_warning(world: &mut BddWorld) {
    expect::panel_open(world, &["Dependent Views"], true);
    expect::text_shown(world, &[&child(world).name]);
    assert_eq!(base(world).orientation, "front", "the software waits");
}

#[when("I acknowledge the warning")]
fn acknowledge_dependent_warning(world: &mut BddWorld) {
    // The assembly area shares this step text; Cucumber binds one function (#4302).
    if !crate::steps::assembly::shared_dialog::active_document_is_drawing(world) {
        return crate::steps::assembly::shared_dialog::acknowledge_assembly_notice(world);
    }
    click_button_of(world, "Dependent Views", "OK");
    expect::panel_open(world, &["Dependent Views", VIEW_PANEL], false);
}

#[then("the base view and its projected child are updated")]
fn verify_reoriented_base_and_child(world: &mut BddWorld) {
    let (base, child) = (base(world), child(world));
    assert_eq!(base.orientation, "top");
    // Below a top view is a side of the model, not its top and not its bottom.
    let side = child.orientation.as_str();
    assert!(["front", "back"].contains(&side), "child: {side:?}");
}
