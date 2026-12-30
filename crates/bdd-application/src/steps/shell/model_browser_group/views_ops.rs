// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `views_ops` (#4307, #4429).

use super::ops;
use crate::steps::{expect, shell::browser_tree::tree, shell::live_controls, shell::verify};
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::wire::SetPartDesignViewOptionsArgs;

fn assert_view_branch_identifies(world: &BddWorld, name: &str) {
    let expected = format!("View: {name}");
    live_controls::eventually("view branch label", || {
        let nodes = live_controls::nodes(world);
        nodes
            .iter()
            .any(|n| n.role == "tree item" && n.name == expected)
            .then_some(())
            .ok_or_else(|| format!("expected tree item {expected:?}"))
    });
}

fn assert_view_lock_annotation(world: &BddWorld, expected_locked: bool) {
    live_controls::eventually("view lock indicator", || {
        let nodes = live_controls::nodes(world);
        let ui_locked = nodes.iter().any(|n| n.name.ends_with(" (Locked)"));
        let api_locked = ops::part_views(world)
            .iter()
            .any(|v| !v.built_in && v.locked);
        (ui_locked == expected_locked && api_locked == expected_locked)
            .then_some(())
            .ok_or_else(|| {
                format!(
                    "expected view lock indicator={expected_locked}, ui={ui_locked} api={api_locked}"
                )
            })
    });
}

fn assert_copied_view_active(world: &BddWorld) {
    live_controls::eventually("copied view active", || {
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
            .ok_or_else(|| "expected copied view tree item to be active".to_owned())
    });
}

fn assert_yz_plane_visibility(world: &mut BddWorld, expected_visible: bool) {
    tree::set_open(world, ["Origin", "YZ Plane"], true);
    tree::open_menu(world, "YZ Plane");
    live_controls::expect_mark(world, "Visibility", expected_visible);
    ops::tap_key(world, "Escape");
    live_controls::await_absent(world, "menu", "Menu");
}

#[given("the user copies the Primary view representation as BrowserView and activates BrowserView")]
#[given("the user copies Primary as BrowserView and activates the copied view")]
fn copy_browser_view(world: &mut BddWorld) {
    let _ = ops::ensure_copied_view(world, "BrowserView", true, false);
}

#[given("the user copies the Primary view representation as BrowserView and leaves Primary active")]
fn copy_inactive_browser_view(world: &mut BddWorld) {
    let _ = ops::ensure_copied_view(world, "BrowserView", false, false);
}

#[given("the user copies Primary as Capture View and activates the copied view")]
fn copy_capture_view(world: &mut BddWorld) {
    let _ = ops::ensure_copied_view(world, "Capture View", true, false);
}

#[given("the user copies Primary as BrowserView, activates it and enables its Lock option")]
fn lock_browser_view(world: &mut BddWorld) {
    let _ = ops::ensure_copied_view(world, "BrowserView", true, true);
}

#[given("an unlocked copied view representation exists in the expanded View branch")]
fn inactive_unlocked_copy(world: &mut BddWorld) {
    let name = ops::copied_view_name(world);
    let _ = ops::ensure_copied_view(world, &name, false, false);
}

#[when("the user opens the copied view representation's context menu")]
#[when("the user reopens the copied view representation's context menu")]
fn copied_view_menu(world: &mut BddWorld) {
    let name = ops::copied_view_name(world);
    ops::ensure_view_branch_open(world);
    ops::open_tree_row_menu(world, &name);
}

/// "Its" is the copied view when the scenario made one, else the row that the browser marks as
/// chosen, because the first menu of a row chooses it.
#[when("the user reopens its context menu")]
fn menu_of_same_row(world: &mut BddWorld) {
    if ops::part_views(world).iter().any(|view| !view.built_in) {
        return copied_view_menu(world);
    }
    let name = tree::chosen_row(world).name;
    ops::open_tree_row_menu(world, &name);
}

#[then("Lock is checked")]
fn lock_menu_checked(world: &mut BddWorld) {
    live_controls::expect_mark(world, "Lock", true);
}

#[then("Publish is checked")]
fn publish_menu_checked(world: &mut BddWorld) {
    live_controls::expect_mark(world, "Publish", true);
}

#[then("activates and Copy are available")]
fn activate_and_copy_available(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Activate", "Copy"], true);
}

#[then("Edit View is unavailable")]
fn edit_view_unavailable(world: &mut BddWorld) {
    expect::widget_enabled(world, &["Edit View"], false);
}

#[when("the user chooses Lock")]
fn choose_lock(world: &mut BddWorld) {
    live_controls::click_menu_row(world, "Lock");
}

#[then("a lock symbol appears beside the copied view representation")]
fn inactive_copy_is_locked(world: &mut BddWorld) {
    assert_view_lock_annotation(world, true);
}

#[then("the lock symbol disappears from the copied view representation")]
fn inactive_copy_is_unlocked(world: &mut BddWorld) {
    assert_view_lock_annotation(world, false);
}

#[given("The MCAD Software has an empty part with an unlocked copied view active")]
fn unlocked_copy_with_oblique_camera(world: &mut BddWorld) {
    let name = ops::copied_view_name(world);
    let _ = ops::ensure_copied_view(world, &name, true, false);
}

#[given("The MCAD Software has an empty part with a locked copied view active")]
fn locked_copy_with_oblique_camera(world: &mut BddWorld) {
    let name = ops::copied_view_name(world);
    let _ = ops::ensure_copied_view(world, &name, true, true);
}

#[given("the Primary view is locked")]
fn primary_locked_fixture(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
    world
        .client()
        .expect("wire client")
        .part_design_views()
        .set_options(&SetPartDesignViewOptionsArgs {
            id: 1,
            locked: Some(Box::new(true)),
            ..Default::default()
        })
        .expect("lock Primary view");
}

#[given("the YZ origin plane is hidden")]
fn yz_plane_initially_hidden(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
    tree::set_open(world, ["Origin", "YZ Plane"], true);
    tree::open_menu(world, "YZ Plane");
    if live_controls::menu_row(world, "Visibility").is_ok_and(|r| r.checked) {
        live_controls::click_menu_row(world, "Visibility");
    } else {
        ops::tap_key(world, "Escape");
        live_controls::await_absent(world, "menu", "Menu");
    }
}

#[when("the user chooses Lock from the active view context menu")]
#[when("the user chooses Lock from the active view context menu again")]
fn choose_view_lock(world: &mut BddWorld) {
    let name = ops::active_view_name(world);
    ops::ensure_view_branch_open(world);
    ops::choose_in_tree_row_menu(world, &name, "Lock");
}

#[then("the active view displays a lock indicator")]
#[then("the active view still displays a lock indicator")]
fn active_view_lock_visible(world: &mut BddWorld) {
    assert_view_lock_annotation(world, true);
}

#[then("the active view no longer displays a lock indicator")]
fn active_view_lock_absent(world: &mut BddWorld) {
    assert_view_lock_annotation(world, false);
}

#[when("the user chooses Visibility from the YZ origin plane context menu")]
#[when("the user chooses Visibility from the YZ origin plane context menu again")]
fn toggle_yz_plane(world: &mut BddWorld) {
    tree::set_open(world, ["Origin", "YZ Plane"], true);
    tree::choose_in_menu(world, "YZ Plane", "Visibility");
}

#[then("the YZ origin plane is visible")]
#[then("the YZ origin plane remains visible")]
fn yz_plane_visible(world: &mut BddWorld) {
    assert_yz_plane_visibility(world, true);
}

#[then("the YZ origin plane is hidden")]
#[then("the YZ origin plane remains hidden")]
fn yz_plane_hidden(world: &mut BddWorld) {
    assert_yz_plane_visibility(world, false);
}

#[then("Visibility is checked in the plane context menu")]
fn yz_visibility_checked(world: &mut BddWorld) {
    assert_yz_plane_visibility(world, true);
}

#[given("an active copied view is named \"Capture View\"")]
fn active_copy_named_capture(world: &mut BddWorld) {
    let _ = ops::ensure_copied_view(world, "Capture View", true, false);
}

#[given("a sibling view is named \"Front\"")]
fn sibling_front(world: &mut BddWorld) {
    ops::ensure_view_branch_open(world);
    let _ = live_controls::await_control(world, "tree item", "Front");
}

#[when("the user selects the copied view and presses F2")]
fn start_view_rename(world: &mut BddWorld) {
    let name = ops::copied_view_name(world);
    ops::ensure_view_branch_open(world);
    ops::click_tree_row(world, &name);
    ops::tap_key(world, "F2");
    let _ = live_controls::await_control(world, "text", "Inline Name");
}

#[when(expr = "the user replaces its name with {string} and presses Enter")]
#[when(expr = "the user replaces it with {string} and presses Enter")]
fn replace_view_name_and_accept(world: &mut BddWorld, name: String) {
    ops::select_all_and_type(world, "Inline Name", &name);
    ops::tap_key(world, "Return");
}

#[when("the user replaces its name with \"Temporary View\"")]
fn replace_view_name_without_accept(world: &mut BddWorld) {
    ops::select_all_and_type(world, "Inline Name", "Temporary View");
}

#[when("the user clears its selected name and presses Enter")]
fn clear_view_name(world: &mut BddWorld) {
    ops::select_all_and_type(world, "Inline Name", "");
    ops::tap_key(world, "Return");
}

#[then("a message says the new name is already used")]
fn duplicate_name_message(world: &mut BddWorld) {
    expect::text_shown(world, &["already used"]);
}

#[then("the message offers Edit and cancels")]
fn duplicate_name_actions(world: &mut BddWorld) {
    let _ = live_controls::await_control(world, "button", "Edit");
    let _ = live_controls::await_control(world, "button", "Cancel");
}

#[when("the user chooses Edit on the duplicate-name message")]
fn edit_duplicate_name(world: &mut BddWorld) {
    live_controls::click(world, "button", "Edit");
}

#[then("the inline name field contains \"Front\"")]
fn duplicate_name_remains_editable(world: &mut BddWorld) {
    live_controls::eventually("inline name retains Front", || {
        let field = live_controls::control(world, "text", "Inline Name")?;
        (field.value == "Front")
            .then_some(())
            .ok_or_else(|| format!("expected Front, got {:?}", field.value))
    });
}

#[then("the active view is named \"Capture View\"")]
#[then("the active view remains named \"Capture View\"")]
fn capture_name_remains(world: &mut BddWorld) {
    let _ = live_controls::await_control(world, "tree item", "Capture View");
}

#[then("the copied view is named \"Review View\"")]
fn review_name_applied(world: &mut BddWorld) {
    let _ = live_controls::await_control(world, "tree item", "Review View");
}

#[then("the View branch identifies \"Capture View\" as active")]
fn capture_branch_active(world: &mut BddWorld) {
    assert_view_branch_identifies(world, "Capture View");
}

#[then("the View branch identifies \"Review View\" as active")]
fn review_branch_active(world: &mut BddWorld) {
    assert_view_branch_identifies(world, "Review View");
}

#[then("the View branch identifies \"front\" as active")]
fn lowercase_branch_active(world: &mut BddWorld) {
    assert_view_branch_identifies(world, "front");
}

#[then("inline editing closes")]
fn view_inline_closed(world: &mut BddWorld) {
    live_controls::await_absent(world, "text", "Inline Name");
}

#[then("no message is displayed")]
fn no_duplicate_name_message(world: &mut BddWorld) {
    live_controls::await_absent(world, "button", "Edit");
    ops::assert_no_modal_prompt(world, "no_duplicate_name_message");
}

#[then("both \"Front\" and \"front\" appear as sibling views")]
fn case_distinct_views(world: &mut BddWorld) {
    let _ = live_controls::await_control(world, "tree item", "Front");
    let _ = live_controls::await_control(world, "tree item", "front");
}

#[then("the \"front\" view is checked")]
fn lowercase_view_checked(world: &mut BddWorld) {
    live_controls::eventually("front view checked", || {
        let node = live_controls::control(world, "tree item", "front")?;
        node.checked
            .then_some(())
            .ok_or_else(|| format!("expected front view checked, got {node:?}"))
    });
}

#[given("The MCAD Software has a part containing one visible solid body")]
#[given("The MCAD Software has a part containing one solid body")]
fn visible_prism(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
    expect::solid_count(world, 1);
}

#[given("an unlocked copied view is active")]
#[given("a copied view is active")]
fn unlocked_copy_active(world: &mut BddWorld) {
    let name = ops::copied_view_name(world);
    let _ = ops::ensure_copied_view(world, &name, true, false);
}

#[given("the solid body is visible in the Primary view")]
fn primary_saved_visible(world: &mut BddWorld) {
    ops::assert_solid_visible(world, "primary_saved_visible");
}

#[when("the user chooses Lock from the copied view context menu")]
fn lock_copy(world: &mut BddWorld) {
    let name = ops::copied_view_name(world);
    ops::ensure_view_branch_open(world);
    ops::choose_in_tree_row_menu(world, &name, "Lock");
}

#[when("the user chooses All Hidden from the copied view context menu")]
#[when("the user chooses All Hidden from the active view context menu")]
fn hide_copy_bodies(world: &mut BddWorld) {
    let name = ops::active_view_name(world);
    ops::ensure_view_branch_open(world);
    ops::choose_in_tree_row_menu(world, &name, "All Hidden");
}

#[then("the solid body is hidden in the viewport")]
#[then("the solid body is not displayed in the viewport")]
fn prism_hidden(world: &mut BddWorld) {
    ops::assert_solid_hidden(world, "prism_hidden");
}

#[then("the copied view displays a lock indicator")]
fn copied_view_is_locked(world: &mut BddWorld) {
    assert_view_lock_annotation(world, true);
}

#[when("the user activates the Primary view")]
fn activate_primary_view(world: &mut BddWorld) {
    ops::ensure_view_branch_open(world);
    ops::double_click_tree_row(world, "Primary");
}

#[when("the user activates the locked copied view")]
#[when("the user activates the copied view again")]
fn activate_copied_view(world: &mut BddWorld) {
    let name = ops::copied_view_name(world);
    ops::ensure_view_branch_open(world);
    ops::double_click_tree_row(world, &name);
}

#[then("the copied view displays its active and locked indicators")]
fn active_copy_is_locked(world: &mut BddWorld) {
    assert_copied_view_active(world);
    assert_view_lock_annotation(world, true);
}

#[then("the copied view is active")]
fn copy_is_active(world: &mut BddWorld) {
    assert_copied_view_active(world);
}

#[then("the solid body is visible")]
fn visible_prism_after_switch(world: &mut BddWorld) {
    ops::assert_solid_visible(world, "visible_prism_after_switch");
}

#[given("the solid body is visible")]
fn initial_solid_visible(world: &mut BddWorld) {
    ops::assert_solid_visible(world, "initial_solid_visible");
}

#[when("the user chooses All Visible from the active view context menu")]
fn show_copy_bodies(world: &mut BddWorld) {
    let name = ops::active_view_name(world);
    ops::ensure_view_branch_open(world);
    ops::choose_in_tree_row_menu(world, &name, "All Visible");
}

#[then("the solid body is displayed in the viewport")]
fn solid_displayed(world: &mut BddWorld) {
    expect::solid_count(world, 1);
    ops::assert_solid_visible(world, "solid_displayed");
}

#[then("the solid body and its extrusion remain in the model browser")]
fn solid_and_feature_still_exist(world: &mut BddWorld) {
    verify::model_tree_counts(world, 1, 1);
}
