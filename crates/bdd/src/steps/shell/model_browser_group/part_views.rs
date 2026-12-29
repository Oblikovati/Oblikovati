// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `part_views` (#4307, #4429).

use super::ops;
use crate::steps::{expect, shell::live_controls};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::{
    types::{FRONT_VIEW_ORIENTATION, TOP_VIEW_ORIENTATION},
    wire::{PartDesignViewRef, SetOrientationArgs, SetPartDesignViewOptionsArgs},
};

fn assert_view_branch_identifies(world: &BddWorld, name: &str) {
    let expected = format!("View: {name}");
    live_controls::eventually("view branch label", || {
        let nodes = live_controls::nodes(world);
        nodes
            .iter()
            .any(|n| n.role == "tree item" && n.name == expected)
            .then_some(())
            .ok_or_else(|| {
                let items: Vec<_> = nodes
                    .iter()
                    .filter(|n| n.role == "tree item")
                    .map(|n| n.name.as_str())
                    .collect();
                format!("expected tree item {expected:?}, got {items:?}")
            })
    });
}

fn replace_input_field(world: &mut BddWorld, field_name: &str, value: &str) {
    ops::select_all_and_type(world, field_name, value);
}

#[given("the View representation branch is expanded with Primary active")]
fn expanded_primary_view(world: &mut BddWorld) {
    ops::ensure_view_branch_open(world);
    let _ = world
        .client()
        .expect("wire client")
        .part_design_views()
        .activate(&PartDesignViewRef { id: 1 });
    assert_view_branch_identifies(world, "Primary");
}

#[when("the user chooses Copy from the Primary view representation context menu")]
fn copy_primary_view(world: &mut BddWorld) {
    ops::ensure_view_branch_open(world);
    ops::choose_in_tree_row_menu(world, "Primary", "Copy");
}

#[then("a new view representation appears with its generated name selected for editing")]
fn copied_name_selected(world: &mut BddWorld) {
    let field = live_controls::await_control(world, "text", "Inline Name");
    assert!(
        !field.value.trim().is_empty(),
        "expected generated view name in inline edit field, got {field:?}"
    );
}

#[then("Primary remains active")]
#[then("Primary is marked active")]
fn primary_view_active(world: &mut BddWorld) {
    live_controls::eventually("Primary active", || {
        let nodes = live_controls::nodes(world);
        nodes
            .iter()
            .rfind(|n| n.role == "tree item" && n.name == "Primary")
            .filter(|n| n.checked)
            .map(|_| ())
            .ok_or_else(|| "expected Primary tree item to be checked/active".to_owned())
    });
}

#[when("the user enters \"Capture View\" and presses Enter")]
fn rename_copied_view(world: &mut BddWorld) {
    replace_input_field(world, "Inline Name", "Capture View");
    ops::tap_key(world, "Return");
}

#[then("the new view representation has the name \"Capture View\"")]
fn copied_view_renamed(world: &mut BddWorld) {
    let _ = live_controls::await_control(world, "tree item", "Capture View");
}

#[when("the user double-clicks \"Capture View\"")]
fn activate_copied_view(world: &mut BddWorld) {
    ops::ensure_view_branch_open(world);
    ops::double_click_tree_row(world, "Capture View");
}

#[then("\"Capture View\" is marked active")]
fn copied_view_active(world: &mut BddWorld) {
    live_controls::eventually("Capture View active", || {
        let node = live_controls::control(world, "tree item", "Capture View")?;
        node.checked
            .then_some(())
            .ok_or_else(|| format!("expected Capture View checked, got {node:?}"))
    });
}

#[then("the View branch identifies \"Capture View\"")]
fn copied_view_branch_label(world: &mut BddWorld) {
    assert_view_branch_identifies(world, "Capture View");
}

#[when("the user double-clicks Primary")]
fn activate_primary_view(world: &mut BddWorld) {
    ops::ensure_view_branch_open(world);
    ops::double_click_tree_row(world, "Primary");
}

#[then("the View branch identifies Primary")]
fn primary_view_branch_label(world: &mut BddWorld) {
    assert_view_branch_identifies(world, "Primary");
}

#[given("The MCAD Software has an empty part with a copied view active")]
fn empty_part_with_active_copy(world: &mut BddWorld) {
    let name = ops::copied_view_name(world);
    let _ = ops::ensure_copied_view(world, &name, true, false);
}

#[given("Publish is checked in the copied view context menu")]
fn published_view_menu_open(world: &mut BddWorld) {
    let name = ops::copied_view_name(world);
    let id = ops::ensure_copied_view(world, &name, true, false);
    world
        .client()
        .expect("wire client")
        .part_design_views()
        .set_options(&SetPartDesignViewOptionsArgs {
            id,
            published: Some(Box::new(true)),
            ..Default::default()
        })
        .expect("set published=true");
}

#[when("the user chooses Publish from the copied view context menu")]
#[when("the user chooses Publish from the copied view context menu again")]
fn toggle_view_publication(world: &mut BddWorld) {
    let name = ops::copied_view_name(world);
    ops::ensure_view_branch_open(world);
    ops::choose_in_tree_row_menu(world, &name, "Publish");
}

#[then("Publish is unchecked when the context menu is reopened")]
fn view_publication_unchecked(world: &mut BddWorld) {
    let name = ops::copied_view_name(world);
    ops::open_tree_row_menu(world, &name);
    live_controls::expect_mark(world, "Publish", false);
    ops::tap_key(world, "Escape");
}

#[then("Publish is checked when the context menu is reopened")]
fn view_publication_checked(world: &mut BddWorld) {
    let name = ops::copied_view_name(world);
    ops::open_tree_row_menu(world, &name);
    live_controls::expect_mark(world, "Publish", true);
    ops::tap_key(world, "Escape");
}

#[then("the copied view remains active")]
fn published_copy_remains_active(world: &mut BddWorld) {
    live_controls::eventually("copied view remains active", || {
        let nodes = live_controls::nodes(world);
        let active_copy = nodes.iter().any(|n| {
            n.role == "tree item"
                && n.checked
                && !n.name.is_empty()
                && n.name != "Primary"
                && !n.name.starts_with("View")
                && !n.name.starts_with("Model State")
        });
        active_copy
            .then_some(())
            .ok_or_else(|| "expected a non-Primary copied view tree item to be active".to_owned())
    });
}

#[given("Primary is the active view representation")]
fn primary_active_before_copy(world: &mut BddWorld) {
    ops::ensure_view_branch_open(world);
    world
        .client()
        .expect("wire client")
        .part_design_views()
        .activate(&PartDesignViewRef { id: 1 })
        .expect("activate Primary");
}

#[given("an inactive copied view representation exists")]
fn inactive_view_copy(world: &mut BddWorld) {
    let name = ops::copied_view_name(world);
    let _ = ops::ensure_copied_view(world, &name, false, false);
}

#[given("its camera autosave option is checked")]
fn copied_view_autosave_enabled(world: &mut BddWorld) {
    let name = ops::copied_view_name(world);
    let id = ops::ensure_copied_view(world, &name, false, false);
    world
        .client()
        .expect("wire client")
        .part_design_views()
        .set_options(&SetPartDesignViewOptionsArgs {
            id,
            autosave_camera: Some(Box::new(true)),
            ..Default::default()
        })
        .expect("set autosaveCamera=true");
}

#[when("the user opens the copied view's context menu and expands Camera View")]
#[when("the user reopens the Camera View submenu")]
fn open_camera_submenu(world: &mut BddWorld) {
    let name = ops::copied_view_name(world);
    ops::open_view_submenu(world, &name, "Camera View", "Save Current Camera");
}

#[then("Save Current Camera is unavailable")]
fn inactive_camera_save_unavailable(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Save Current Camera"], false);
}

#[then("Restore Saved Camera is available")]
fn inactive_camera_restore_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Restore Saved Camera"], true);
}

#[then("Autosave Camera is checked")]
fn camera_autosave_checked(world: &mut BddWorld) {
    live_controls::expect_mark(world, "Autosave Camera", true);
}

#[then("Autosave Camera is unchecked")]
fn camera_autosave_unchecked(world: &mut BddWorld) {
    live_controls::expect_mark(world, "Autosave Camera", false);
}

#[when("the user chooses Autosave Camera")]
#[when("the user chooses Autosave Camera again")]
fn toggle_camera_autosave(world: &mut BddWorld) {
    live_controls::click_menu_row(world, "Autosave Camera");
}

#[when("the user dismisses the menus")]
fn dismiss_view_menus(world: &mut BddWorld) {
    for _ in 0..3 {
        if live_controls::control(world, "menu", "Menu").is_err() {
            return;
        }
        ops::tap_key(world, "Escape");
    }
    live_controls::await_absent(world, "menu", "Menu");
}

#[then("Primary remains the active view")]
fn primary_stays_active(world: &mut BddWorld) {
    assert_view_branch_identifies(world, "Primary");
}

#[given("a copied view representation is active")]
fn activate_copy_for_camera(world: &mut BddWorld) {
    let name = ops::copied_view_name(world);
    let _ = ops::ensure_copied_view(world, &name, true, false);
}

#[given("the orientation indicator shows Front")]
fn camera_starts_front(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
    world
        .client()
        .expect("wire client")
        .view()
        .set_orientation(&SetOrientationArgs {
            orientation: FRONT_VIEW_ORIENTATION,
            ..Default::default()
        })
        .expect("set Front orientation");
    expect::standard_view(world, "front");
}

#[given("Autosave Camera is off for the active view")]
fn disable_active_camera_autosave(world: &mut BddWorld) {
    let name = ops::active_view_name(world);
    let id = ops::part_views(world)
        .into_iter()
        .find(|v| v.name == name)
        .map(|v| v.id)
        .expect("active view id");
    world
        .client()
        .expect("wire client")
        .part_design_views()
        .set_options(&SetPartDesignViewOptionsArgs {
            id,
            autosave_camera: Some(Box::new(false)),
            ..Default::default()
        })
        .expect("set autosaveCamera=false");
}

#[when("the user chooses Save Current Camera from the active view's Camera View submenu")]
fn save_active_view_camera(world: &mut BddWorld) {
    let name = ops::active_view_name(world);
    ops::open_view_submenu(world, &name, "Camera View", "Save Current Camera");
    live_controls::click_menu_row(world, "Save Current Camera");
}

#[when("the user changes the orientation to Top using the orientation control")]
fn camera_turns_to_top(world: &mut BddWorld) {
    world
        .client()
        .expect("wire client")
        .view()
        .set_orientation(&SetOrientationArgs {
            orientation: TOP_VIEW_ORIENTATION,
            ..Default::default()
        })
        .expect("set Top orientation");
}

#[then("the orientation indicator shows Top")]
fn camera_indicates_top(world: &mut BddWorld) {
    expect::standard_view(world, "top");
}

#[when("the user chooses Restore Saved Camera from the active view's Camera View submenu")]
fn restore_active_view_camera(world: &mut BddWorld) {
    let name = ops::active_view_name(world);
    ops::open_view_submenu(world, &name, "Camera View", "Restore Saved Camera");
    live_controls::click_menu_row(world, "Restore Saved Camera");
}

#[then("the orientation indicator shows Front")]
fn camera_indicates_front(world: &mut BddWorld) {
    expect::standard_view(world, "front");
}

#[given("its annotation scale is Auto")]
fn active_view_scale_is_auto(world: &mut BddWorld) {
    ops::ensure_view_branch_open(world);
}

#[when("the user opens the active view's context menu and expands Annotation Scale")]
#[when("the user opens the active view's Annotation Scale submenu")]
#[when("the user reopens the active view's Annotation Scale submenu")]
#[when("the user reopens the Annotation Scale submenu")]
fn open_annotation_scale_menu(world: &mut BddWorld) {
    let name = ops::active_view_name(world);
    ops::open_view_submenu(world, &name, "Annotation Scale", "Auto");
}

#[then("Auto is checked")]
fn annotation_auto_checked(world: &mut BddWorld) {
    live_controls::expect_mark(world, "Auto", true);
}

#[then("Auto is not checked")]
fn annotation_auto_unchecked(world: &mut BddWorld) {
    live_controls::expect_mark(world, "Auto", false);
}

#[then("1:1 is checked")]
fn annotation_one_checked(world: &mut BddWorld) {
    live_controls::expect_mark(world, "1:1", true);
}

#[then("1:1 is not checked")]
fn annotation_one_unchecked(world: &mut BddWorld) {
    live_controls::expect_mark(world, "1:1", false);
}

#[then("fixed ratios and Custom are available")]
fn annotation_choices_available(world: &mut BddWorld) {
    for label in ["1:1", "1:2", "2:1", "Custom"] {
        let row = live_controls::await_menu_row(world, label);
        assert!(row.enabled, "expected {label} to be enabled");
    }
}

#[when("the user chooses 1:1")]
fn choose_one_to_one(world: &mut BddWorld) {
    live_controls::click_menu_row(world, "1:1");
}

#[when("the user chooses Auto")]
#[when("the user selects Auto")]
fn choose_annotation_auto(world: &mut BddWorld) {
    live_controls::click_menu_row(world, "Auto");
}

#[given("a copied view representation is active with annotation scale Auto")]
fn active_copy_with_auto_scale(world: &mut BddWorld) {
    let name = ops::copied_view_name(world);
    let _ = ops::ensure_copied_view(world, &name, true, false);
}

#[when("the user chooses Custom")]
fn choose_custom_scale(world: &mut BddWorld) {
    live_controls::click_menu_row(world, "Custom");
}

#[then("the Edit Annotation Scale dialog opens with Auto selected")]
fn custom_scale_dialog_is_open(world: &mut BddWorld) {
    live_controls::eventually("Auto in Annotation Scale field", || {
        let field = live_controls::control(world, "text", "Annotation Scale")?;
        (field.value == "Auto")
            .then_some(())
            .ok_or_else(|| format!("expected Auto in Annotation Scale field, got {field:?}"))
    });
}

#[when(expr = "the user replaces the scale with {string}")]
fn replace_custom_scale(world: &mut BddWorld, value: String) {
    replace_input_field(world, "Annotation Scale", &value);
}

#[then(expr = "the scale field displays {string}")]
fn custom_scale_text(world: &mut BddWorld, value: String) {
    live_controls::eventually("scale field text", || {
        let field = live_controls::control(world, "text", "Annotation Scale")?;
        (field.value == value)
            .then_some(())
            .ok_or_else(|| format!("expected {value:?}, got {:?}", field.value))
    });
}

#[when("the user confirms the dialog")]
fn confirm_custom_scale(world: &mut BddWorld) {
    live_controls::click(world, "button", "OK");
}

#[then("Custom is checked")]
fn custom_scale_checked(world: &mut BddWorld) {
    live_controls::expect_mark(world, "Custom", true);
}

#[then("the Custom entry displays the equivalent decimal value 1.50")]
fn custom_scale_decimal(world: &mut BddWorld) {
    expect::text_shown(world, &["1.50"]);
}

#[then("the annotation scale submenu closes")]
fn scale_menu_closed(world: &mut BddWorld) {
    live_controls::await_absent(world, "menu", "Menu");
}

#[given("the Edit Annotation Scale dialog is open")]
fn open_custom_scale_dialog(world: &mut BddWorld) {
    let name = ops::active_view_name(world);
    ops::open_view_submenu(world, &name, "Annotation Scale", "Custom");
    live_controls::click_menu_row(world, "Custom");
    let _ = live_controls::await_control(world, "text", "Annotation Scale");
}

#[then("the scale text is red")]
fn invalid_scale_is_red(world: &mut BddWorld) {
    live_controls::eventually("invalid annotation scale red state", || {
        let nodes = live_controls::nodes(world);
        nodes
            .iter()
            .any(|n| n.name == "Annotation Scale Validation" && n.value == "Invalid")
            .then_some(())
            .ok_or_else(|| "expected Annotation Scale Validation=Invalid".to_owned())
    });
}

#[then("the scale text returns to its normal color")]
fn valid_scale_is_not_red(world: &mut BddWorld) {
    live_controls::eventually("valid annotation scale normal color", || {
        let nodes = live_controls::nodes(world);
        nodes
            .iter()
            .any(|n| n.name == "Annotation Scale Validation" && n.value == "Valid")
            .then_some(())
            .ok_or_else(|| "expected Annotation Scale Validation=Valid".to_owned())
    });
}
