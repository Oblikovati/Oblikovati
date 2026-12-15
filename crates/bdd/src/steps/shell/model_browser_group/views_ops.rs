// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Model Browser Cucumber steps: `views_ops` (#4307).

use crate::{
    steps::shell::helpers::{set_kv, step_check, step_op},
    world::BddWorld,
};
use cucumber::{given, then, when};
#[given("the user copies the Primary view representation as BrowserView and activates BrowserView")]
#[given("the user copies Primary as BrowserView and activates the copied view")]
fn copy_browser_view(world: &mut BddWorld) {
    step_op(world, "mb.views", "copy_browser_view");
}

#[given("the user copies the Primary view representation as BrowserView and leaves Primary active")]
fn copy_inactive_browser_view(world: &mut BddWorld) {
    step_op(world, "mb.views", "copy_inactive_browser_view");
}

#[given("the user copies Primary as Capture View and activates the copied view")]
fn copy_capture_view(world: &mut BddWorld) {
    step_op(world, "mb.views", "copy_capture_view");
}

#[given("the user copies Primary as BrowserView, activates it and enables its Lock option")]
fn lock_browser_view(world: &mut BddWorld) {
    step_op(world, "mb.views", "lock_browser_view");
}

#[given("an unlocked copied view representation exists in the expanded View branch")]
fn inactive_unlocked_copy(world: &mut BddWorld) {
    step_op(world, "mb.views", "inactive_unlocked_copy");
}

#[when("the user opens the copied view representation's context menu")]
#[when("the user reopens the copied view representation's context menu")]
#[when("the user reopens its context menu")]
fn copied_view_menu(world: &mut BddWorld) {
    step_op(world, "mb.views", "copied_view_menu");
}

#[then("Lock is unchecked")]
fn lock_menu_unchecked(world: &mut BddWorld) {
    step_check(world, "mb.views", "lock_menu_unchecked");
}

#[then("Lock is checked")]
fn lock_menu_checked(world: &mut BddWorld) {
    step_check(world, "mb.views", "lock_menu_checked");
}

#[then("Publish is checked")]
fn publish_menu_checked(world: &mut BddWorld) {
    step_check(world, "mb.views", "publish_menu_checked");
}

#[then("activates and Copy are available")]
fn activate_and_copy_available(world: &mut BddWorld) {
    step_check(world, "mb.views", "activate_and_copy_available");
}

#[then("Edit View is unavailable")]
fn edit_view_unavailable(world: &mut BddWorld) {
    step_check(world, "mb.views", "edit_view_unavailable");
}

#[when("the user chooses Lock")]
#[when("the user chooses Lock again")]
fn choose_lock(world: &mut BddWorld) {
    step_op(world, "mb.views", "choose_lock");
}

#[then("a lock symbol appears beside the copied view representation")]
fn inactive_copy_is_locked(world: &mut BddWorld) {
    step_check(world, "mb.views", "inactive_copy_is_locked");
}

#[then("the lock symbol disappears from the copied view representation")]
fn inactive_copy_is_unlocked(world: &mut BddWorld) {
    step_check(world, "mb.views", "inactive_copy_is_unlocked");
}

#[given("The MCAD Software has an empty part with an unlocked copied view active")]
fn unlocked_copy_with_oblique_camera(world: &mut BddWorld) {
    step_op(world, "mb.views", "unlocked_copy_with_oblique_camera");
}

#[given("The MCAD Software has an empty part with a locked copied view active")]
fn locked_copy_with_oblique_camera(world: &mut BddWorld) {
    step_op(world, "mb.views", "locked_copy_with_oblique_camera");
}

#[given("the Primary view is locked")]
fn primary_locked_fixture(world: &mut BddWorld) {
    step_op(world, "mb.views", "primary_locked_fixture");
}

#[given("the YZ origin plane is hidden")]
fn yz_plane_initially_hidden(world: &mut BddWorld) {
    step_op(world, "mb.views", "yz_plane_initially_hidden");
}

#[when("the user chooses Lock from the active view context menu")]
#[when("the user chooses Lock from the active view context menu again")]
fn choose_view_lock(world: &mut BddWorld) {
    step_op(world, "mb.views", "choose_view_lock");
}

#[then("the active view displays a lock indicator")]
#[then("the active view still displays a lock indicator")]
fn active_view_lock_visible(world: &mut BddWorld) {
    step_check(world, "mb.views", "active_view_lock_visible");
}

#[then("the active view no longer displays a lock indicator")]
fn active_view_lock_absent(world: &mut BddWorld) {
    step_check(world, "mb.views", "active_view_lock_absent");
}

#[when("the user chooses Visibility from the YZ origin plane context menu")]
#[when("the user chooses Visibility from the YZ origin plane context menu again")]
fn toggle_yz_plane(world: &mut BddWorld) {
    step_op(world, "mb.views", "toggle_yz_plane");
}

#[then("the YZ origin plane is visible")]
#[then("the YZ origin plane remains visible")]
fn yz_plane_visible(world: &mut BddWorld) {
    step_check(world, "mb.views", "yz_plane_visible");
}

#[then("the YZ origin plane is hidden")]
#[then("the YZ origin plane remains hidden")]
fn yz_plane_hidden(world: &mut BddWorld) {
    step_check(world, "mb.views", "yz_plane_hidden");
}

#[then("Visibility is checked in the plane context menu")]
fn yz_visibility_checked(world: &mut BddWorld) {
    step_check(world, "mb.views", "yz_visibility_checked");
}

#[given("an active copied view is named \"Capture View\"")]
fn active_copy_named_capture(world: &mut BddWorld) {
    step_op(world, "mb.views", "active_copy_named_capture");
}

#[given("a sibling view is named \"Front\"")]
fn sibling_front(world: &mut BddWorld) {
    step_op(world, "mb.views", "sibling_front");
}

#[when("the user selects the copied view and presses F2")]
fn start_view_rename(world: &mut BddWorld) {
    step_op(world, "mb.views", "start_view_rename");
}

#[when(expr = "the user replaces its name with {string} and presses Enter")]
#[when(expr = "the user replaces it with {string} and presses Enter")]
fn replace_view_name_and_accept(world: &mut BddWorld, name: String) {
    set_kv(world, "mb.views.replace_view_name_and_accept.name", name);
    step_op(world, "mb.views", "replace_view_name_and_accept");
}

#[when("the user replaces its name with \"Temporary View\"")]
fn replace_view_name_without_accept(world: &mut BddWorld) {
    step_op(world, "mb.views", "replace_view_name_without_accept");
}

#[when("the user clears its selected name and presses Enter")]
fn clear_view_name(world: &mut BddWorld) {
    step_op(world, "mb.views", "clear_view_name");
}

#[then("a message says the new name is already used")]
fn duplicate_name_message(world: &mut BddWorld) {
    step_check(world, "mb.views", "duplicate_name_message");
}

#[then("the message offers Edit and cancels")]
fn duplicate_name_actions(world: &mut BddWorld) {
    step_check(world, "mb.views", "duplicate_name_actions");
}

#[when("the user chooses Edit on the duplicate-name message")]
fn edit_duplicate_name(world: &mut BddWorld) {
    step_op(world, "mb.views", "edit_duplicate_name");
}

#[then("the inline name field contains \"Front\"")]
fn duplicate_name_remains_editable(world: &mut BddWorld) {
    step_check(world, "mb.views", "duplicate_name_remains_editable");
}

#[then("the active view is named \"Capture View\"")]
#[then("the active view remains named \"Capture View\"")]
fn capture_name_remains(world: &mut BddWorld) {
    step_check(world, "mb.views", "capture_name_remains");
}

#[then("the copied view is named \"Review View\"")]
fn review_name_applied(world: &mut BddWorld) {
    step_check(world, "mb.views", "review_name_applied");
}

#[then("the View branch identifies \"Capture View\" as active")]
fn capture_branch_active(world: &mut BddWorld) {
    step_check(world, "mb.views", "capture_branch_active");
}

#[then("the View branch identifies \"Review View\" as active")]
fn review_branch_active(world: &mut BddWorld) {
    step_check(world, "mb.views", "review_branch_active");
}

#[then("the View branch identifies \"front\" as active")]
fn lowercase_branch_active(world: &mut BddWorld) {
    step_check(world, "mb.views", "lowercase_branch_active");
}

#[then("inline editing closes")]
fn view_inline_closed(world: &mut BddWorld) {
    step_check(world, "mb.views", "view_inline_closed");
}

#[then("no message is displayed")]
fn no_duplicate_name_message(world: &mut BddWorld) {
    step_check(world, "mb.views", "no_duplicate_name_message");
}

#[then("both \"Front\" and \"front\" appear as sibling views")]
fn case_distinct_views(world: &mut BddWorld) {
    step_check(world, "mb.views", "case_distinct_views");
}

#[then("the \"front\" view is checked")]
fn lowercase_view_checked(world: &mut BddWorld) {
    step_check(world, "mb.views", "lowercase_view_checked");
}

#[given("The MCAD Software has a part containing one visible solid body")]
#[given("The MCAD Software has a part containing one solid body")]
fn visible_prism(world: &mut BddWorld) {
    step_op(world, "mb.views", "visible_prism");
}

#[given("an unlocked copied view is active")]
#[given("a copied view is active")]
fn unlocked_copy_active(world: &mut BddWorld) {
    step_op(world, "mb.views", "unlocked_copy_active");
}

#[given("the solid body is visible in the Primary view")]
fn primary_saved_visible(world: &mut BddWorld) {
    step_op(world, "mb.views", "primary_saved_visible");
}

#[when("the user chooses Lock from the copied view context menu")]
fn lock_copy(world: &mut BddWorld) {
    step_op(world, "mb.views", "lock_copy");
}

#[when("the user chooses All Hidden from the copied view context menu")]
#[when("the user chooses All Hidden from the active view context menu")]
fn hide_copy_bodies(world: &mut BddWorld) {
    step_op(world, "mb.views", "hide_copy_bodies");
}

#[then("the solid body is hidden in the viewport")]
#[then("the solid body is not displayed in the viewport")]
fn prism_hidden(world: &mut BddWorld) {
    step_check(world, "mb.views", "prism_hidden");
}

#[then("the copied view displays a lock indicator")]
fn copied_view_is_locked(world: &mut BddWorld) {
    step_check(world, "mb.views", "copied_view_is_locked");
}

#[when("the user activates the Primary view")]
fn activate_primary_view(world: &mut BddWorld) {
    step_op(world, "mb.views", "activate_primary_view");
}

#[when("the user activates the locked copied view")]
#[when("the user activates the copied view again")]
fn activate_copied_view(world: &mut BddWorld) {
    step_op(world, "mb.views", "activate_copied_view");
}

#[then("the copied view displays its active and locked indicators")]
fn active_copy_is_locked(world: &mut BddWorld) {
    step_check(world, "mb.views", "active_copy_is_locked");
}

#[then("the copied view is active")]
fn copy_is_active(world: &mut BddWorld) {
    step_check(world, "mb.views", "copy_is_active");
}

#[then("the solid body is visible")]
fn visible_prism_after_switch(world: &mut BddWorld) {
    step_check(world, "mb.views", "visible_prism_after_switch");
}

#[given("the solid body is visible")]
fn initial_solid_visible(world: &mut BddWorld) {
    step_op(world, "mb.views", "initial_solid_visible");
}

#[when("the user chooses All Visible from the active view context menu")]
fn show_copy_bodies(world: &mut BddWorld) {
    step_op(world, "mb.views", "show_copy_bodies");
}

#[then("the solid body is displayed in the viewport")]
fn solid_displayed(world: &mut BddWorld) {
    step_check(world, "mb.views", "solid_displayed");
}

#[then("the solid body and its extrusion remain in the model browser")]
fn solid_and_feature_still_exist(world: &mut BddWorld) {
    step_check(world, "mb.views", "solid_and_feature_still_exist");
}
