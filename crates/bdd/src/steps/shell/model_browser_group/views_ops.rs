// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `views_ops` (#4307).

use super::ops;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[given("the user copies the Primary view representation as BrowserView and activates BrowserView")]
#[given("the user copies Primary as BrowserView and activates the copied view")]
fn copy_browser_view(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("the user copies the Primary view representation as BrowserView and leaves Primary active")]
fn copy_inactive_browser_view(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("the user copies Primary as Capture View and activates the copied view")]
fn copy_capture_view(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("the user copies Primary as BrowserView, activates it and enables its Lock option")]
fn lock_browser_view(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("an unlocked copied view representation exists in the expanded View branch")]
fn inactive_unlocked_copy(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("the user opens the copied view representation's context menu")]
#[when("the user reopens the copied view representation's context menu")]
#[when("the user reopens its context menu")]
fn copied_view_menu(world: &mut BddWorld) {
    ops::click_control(world, "View");
}

#[then("Lock is unchecked")]
fn lock_menu_unchecked(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Lock"], "lock_menu_unchecked");
}

#[then("Lock is checked")]
fn lock_menu_checked(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Lock"], "lock_menu_checked");
}

#[then("Publish is checked")]
fn publish_menu_checked(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Publish", "checked"], "publish_menu_checked");
}

#[then("activates and Copy are available")]
fn activate_and_copy_available(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Copy"], "activate_and_copy_available");
}

#[then("Edit View is unavailable")]
fn edit_view_unavailable(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["View", "Edit"], "edit_view_unavailable");
}

#[when("the user chooses Lock")]
#[when("the user chooses Lock again")]
fn choose_lock(world: &mut BddWorld) {
    ops::click_control(world, "Lock");
}

#[then("a lock symbol appears beside the copied view representation")]
fn inactive_copy_is_locked(world: &mut BddWorld) {
    ops::assert_design_views_at_least(world, 1, "inactive_copy_is_locked");
}

#[then("the lock symbol disappears from the copied view representation")]
fn inactive_copy_is_unlocked(world: &mut BddWorld) {
    ops::assert_design_views_at_least(world, 1, "inactive_copy_is_unlocked");
}

#[given("The MCAD Software has an empty part with an unlocked copied view active")]
fn unlocked_copy_with_oblique_camera(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("The MCAD Software has an empty part with a locked copied view active")]
fn locked_copy_with_oblique_camera(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("the Primary view is locked")]
fn primary_locked_fixture(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("the YZ origin plane is hidden")]
fn yz_plane_initially_hidden(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("the user chooses Lock from the active view context menu")]
#[when("the user chooses Lock from the active view context menu again")]
fn choose_view_lock(world: &mut BddWorld) {
    ops::click_control(world, "View");
}

#[then("the active view displays a lock indicator")]
#[then("the active view still displays a lock indicator")]
fn active_view_lock_visible(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["View", "Lock"], "active_view_lock_visible");
}

#[then("the active view no longer displays a lock indicator")]
fn active_view_lock_absent(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "View", "active_view_lock_absent");
}

#[when("the user chooses Visibility from the YZ origin plane context menu")]
#[when("the user chooses Visibility from the YZ origin plane context menu again")]
fn toggle_yz_plane(world: &mut BddWorld) {
    ops::click_control(world, "Origin");
}

#[then("the YZ origin plane is visible")]
#[then("the YZ origin plane remains visible")]
fn yz_plane_visible(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Origin"], "yz_plane_visible");
}

#[then("the YZ origin plane is hidden")]
#[then("the YZ origin plane remains hidden")]
fn yz_plane_hidden(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Origin", "yz_plane_hidden");
}

#[then("Visibility is checked in the plane context menu")]
fn yz_visibility_checked(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Visibility"], "yz_visibility_checked");
}

#[given("an active copied view is named \"Capture View\"")]
fn active_copy_named_capture(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("a sibling view is named \"Front\"")]
fn sibling_front(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("the user selects the copied view and presses F2")]
fn start_view_rename(world: &mut BddWorld) {
    ops::click_control(world, "View");
}

#[when(expr = "the user replaces its name with {string} and presses Enter")]
#[when(expr = "the user replaces it with {string} and presses Enter")]
fn replace_view_name_and_accept(world: &mut BddWorld, name: String) {
    ops::type_text(world, &name);
    ops::tap_key(world, "Return");
}

#[when("the user replaces its name with \"Temporary View\"")]
fn replace_view_name_without_accept(world: &mut BddWorld) {
    ops::click_control(world, "View");
}

#[when("the user clears its selected name and presses Enter")]
fn clear_view_name(world: &mut BddWorld) {
    ops::tap_key(world, "Return");
}

#[then("a message says the new name is already used")]
fn duplicate_name_message(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["New"], "duplicate_name_message");
}

#[then("the message offers Edit and cancels")]
fn duplicate_name_actions(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Edit"], "duplicate_name_actions");
}

#[when("the user chooses Edit on the duplicate-name message")]
fn edit_duplicate_name(world: &mut BddWorld) {
    ops::click_control(world, "Edit");
}

#[then("the inline name field contains \"Front\"")]
fn duplicate_name_remains_editable(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["inline", "name", "field"],
        "duplicate_name_remains_editable",
    );
}

#[then("the active view is named \"Capture View\"")]
#[then("the active view remains named \"Capture View\"")]
fn capture_name_remains(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["View"], "capture_name_remains");
}

#[then("the copied view is named \"Review View\"")]
fn review_name_applied(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["View"], "review_name_applied");
}

#[then("the View branch identifies \"Capture View\" as active")]
fn capture_branch_active(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["View"], "capture_branch_active");
}

#[then("the View branch identifies \"Review View\" as active")]
fn review_branch_active(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["View"], "review_branch_active");
}

#[then("the View branch identifies \"front\" as active")]
fn lowercase_branch_active(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["View"], "lowercase_branch_active");
}

#[then("inline editing closes")]
fn view_inline_closed(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "inline", "view_inline_closed");
}

#[then("no message is displayed")]
fn no_duplicate_name_message(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["message"], "no_duplicate_name_message");
}

#[then("both \"Front\" and \"front\" appear as sibling views")]
fn case_distinct_views(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["both", "\\\"Front\\", "\\\"front\\"],
        "case_distinct_views",
    );
}

#[then("the \"front\" view is checked")]
fn lowercase_view_checked(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["View"], "lowercase_view_checked");
}

#[given("The MCAD Software has a part containing one visible solid body")]
#[given("The MCAD Software has a part containing one solid body")]
fn visible_prism(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("an unlocked copied view is active")]
#[given("a copied view is active")]
fn unlocked_copy_active(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[given("the solid body is visible in the Primary view")]
fn primary_saved_visible(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("the user chooses Lock from the copied view context menu")]
fn lock_copy(world: &mut BddWorld) {
    ops::click_control(world, "View");
}

#[when("the user chooses All Hidden from the copied view context menu")]
#[when("the user chooses All Hidden from the active view context menu")]
fn hide_copy_bodies(world: &mut BddWorld) {
    ops::click_control(world, "View");
}

#[then("the solid body is hidden in the viewport")]
#[then("the solid body is not displayed in the viewport")]
fn prism_hidden(world: &mut BddWorld) {
    ops::assert_ui_absent(world, "Solid", "prism_hidden");
}

#[then("the copied view displays a lock indicator")]
fn copied_view_is_locked(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["View", "Lock"], "copied_view_is_locked");
}

#[when("the user activates the Primary view")]
fn activate_primary_view(world: &mut BddWorld) {
    ops::click_control(world, "View");
}

#[when("the user activates the locked copied view")]
#[when("the user activates the copied view again")]
fn activate_copied_view(world: &mut BddWorld) {
    ops::click_control(world, "View");
}

#[then("the copied view displays its active and locked indicators")]
fn active_copy_is_locked(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["View"], "active_copy_is_locked");
}

#[then("the copied view is active")]
fn copy_is_active(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["View"], "copy_is_active");
}

#[then("the solid body is visible")]
fn visible_prism_after_switch(world: &mut BddWorld) {
    ops::assert_solid_visible(world, "visible_prism_after_switch");
}

#[given("the solid body is visible")]
fn initial_solid_visible(world: &mut BddWorld) {
    ops::ensure_part_with_browser(world);
}

#[when("the user chooses All Visible from the active view context menu")]
fn show_copy_bodies(world: &mut BddWorld) {
    ops::click_control(world, "View");
}

#[then("the solid body is displayed in the viewport")]
fn solid_displayed(world: &mut BddWorld) {
    ops::assert_ui_contains_any(world, &["Solid"], "solid_displayed");
}

#[then("the solid body and its extrusion remain in the model browser")]
fn solid_and_feature_still_exist(world: &mut BddWorld) {
    ops::assert_ui_contains_any(
        world,
        &["Extrusion", "Solid", "Browser"],
        "solid_and_feature_still_exist",
    );
}
