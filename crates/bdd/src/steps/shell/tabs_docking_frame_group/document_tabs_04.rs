// SPDX-License-Identifier: GPL-2.0-only
//! Document tabs black-box Cucumber steps (part 4 of 10) (#4307).

use crate::steps::shell::helpers::{set_flag, step_check, step_op};
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the part's sketch viewport and model browser are displayed")]
fn then_home_and_previews_part_sketch_and_browser(world: &mut BddWorld) {
    step_check(
        world,
        "document_tabs",
        "then_home_and_previews_part_sketch_and_browser",
    );
}

#[then("the original sketch viewport and model browser are displayed")]
fn then_home_and_previews_part_sketch_and_browser_2(world: &mut BddWorld) {
    step_check(
        world,
        "document_tabs",
        "then_home_and_previews_part_sketch_and_browser_2",
    );
}

#[then("the part window's sketch viewport and model browser are displayed")]
fn then_home_and_previews_part_sketch_and_browser_3(world: &mut BddWorld) {
    step_check(
        world,
        "document_tabs",
        "then_home_and_previews_part_sketch_and_browser_3",
    );
}

#[given("the first part is active and the second has an empty sketch visible")]
fn given_home_and_previews_first_active_second_sketched(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_home_and_previews_first_active_second_sketched",
        true,
    );
}

#[when("I hover over the second part's document tab")]
fn when_home_and_previews_hover_second(world: &mut BddWorld) {
    step_op(
        world,
        "document_tabs",
        "when_home_and_previews_hover_second",
    );
}

#[when("the user hovers over the second part's document tab")]
fn when_home_and_previews_hover_second_2(world: &mut BddWorld) {
    step_op(
        world,
        "document_tabs",
        "when_home_and_previews_hover_second_2",
    );
}

#[then("a thumbnail of the second part's sketch appears above the tab")]
fn then_home_and_previews_thumbnail_second(world: &mut BddWorld) {
    step_check(
        world,
        "document_tabs",
        "then_home_and_previews_thumbnail_second",
    );
}

#[then("a thumbnail of the second part appears above the tab")]
fn then_home_and_previews_thumbnail_second_2(world: &mut BddWorld) {
    step_check(
        world,
        "document_tabs",
        "then_home_and_previews_thumbnail_second_2",
    );
}

#[then("the second part's name appears above the thumbnail")]
fn then_home_and_previews_name_above(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_home_and_previews_name_above");
}

#[then("the first part remains active")]
fn then_home_and_previews_first_active_still(world: &mut BddWorld) {
    step_check(
        world,
        "document_tabs",
        "then_home_and_previews_first_active_still",
    );
}

#[when("I move the pointer away from the tab")]
fn when_home_and_previews_move_away(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_home_and_previews_move_away");
}

#[when("the user moves the pointer away from the tab")]
fn when_home_and_previews_move_away_2(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_home_and_previews_move_away_2");
}

#[then("the thumbnail and its name disappear")]
fn then_home_and_previews_thumbnail_gone(world: &mut BddWorld) {
    step_check(
        world,
        "document_tabs",
        "then_home_and_previews_thumbnail_gone",
    );
}

#[given("the Home workspace is available in the document tab strip")]
fn given_home_and_previews_home_in_strip(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_home_and_previews_home_in_strip",
        true,
    );
}

#[when("I hover over the Home tab")]
fn when_home_and_previews_hover_home(world: &mut BddWorld) {
    step_op(world, "document_tabs", "when_home_and_previews_hover_home");
}

#[when("the user hovers over the Home tab")]
fn when_home_and_previews_hover_home_2(world: &mut BddWorld) {
    step_op(
        world,
        "document_tabs",
        "when_home_and_previews_hover_home_2",
    );
}

#[then("a thumbnail of the Home workspace appears above the tab")]
fn then_home_and_previews_thumbnail_home(world: &mut BddWorld) {
    step_check(
        world,
        "document_tabs",
        "then_home_and_previews_thumbnail_home",
    );
}

#[then("a Home label appears above the thumbnail")]
fn then_home_and_previews_home_label(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_home_and_previews_home_label");
}

#[then("the part remains active in the workspace")]
fn then_home_and_previews_part_active_workspace(world: &mut BddWorld) {
    step_check(
        world,
        "document_tabs",
        "then_home_and_previews_part_active_workspace",
    );
}

#[given("the part is being edited in a sketch")]
fn given_home_and_previews_part_in_edit(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_home_and_previews_part_in_edit",
        true,
    );
}

#[given("a sketch is being edited in the part")]
fn given_home_and_previews_part_in_edit_2(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_home_and_previews_part_in_edit_2",
        true,
    );
}

#[when("I hover over the active part's document tab")]
fn when_home_and_previews_hover_active(world: &mut BddWorld) {
    step_op(
        world,
        "document_tabs",
        "when_home_and_previews_hover_active",
    );
}

#[when("the user hovers over the active part's document tab")]
fn when_home_and_previews_hover_active_2(world: &mut BddWorld) {
    step_op(
        world,
        "document_tabs",
        "when_home_and_previews_hover_active_2",
    );
}

#[then("a thumbnail of its sketch viewport appears above the tab")]
fn then_home_and_previews_thumbnail_active(world: &mut BddWorld) {
    step_check(
        world,
        "document_tabs",
        "then_home_and_previews_thumbnail_active",
    );
}

#[then("the preview label displays the saved file's full path and part name")]
fn then_home_and_previews_preview_path_name(world: &mut BddWorld) {
    step_check(
        world,
        "document_tabs",
        "then_home_and_previews_preview_path_name",
    );
}

#[given("documents are open in the tab strip")]
fn given_home_and_previews_documents_in_strip(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_home_and_previews_documents_in_strip",
        true,
    );
}

#[when("I right-click the Home tab")]
fn when_home_and_previews_right_click_home(world: &mut BddWorld) {
    step_op(
        world,
        "document_tabs",
        "when_home_and_previews_right_click_home",
    );
}

#[when("the user right-clicks the Home tab")]
fn when_home_and_previews_right_click_home_2(world: &mut BddWorld) {
    step_op(
        world,
        "document_tabs",
        "when_home_and_previews_right_click_home_2",
    );
}

#[then("the context menu offers Close Tabs and Close All")]
fn then_home_and_previews_home_menu(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_home_and_previews_home_menu");
}

#[then("its context menu offers Close Tabs and Close All")]
fn then_home_and_previews_home_menu_2(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_home_and_previews_home_menu_2");
}

#[then("the context menu offers separate Close Tabs and Close All items")]
fn then_home_and_previews_home_menu_3(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_home_and_previews_home_menu_3");
}

#[then("its context menu offers separate Close Tabs and Close All items")]
fn then_home_and_previews_home_menu_4(world: &mut BddWorld) {
    step_check(world, "document_tabs", "then_home_and_previews_home_menu_4");
}

#[then("the context menu closes")]
fn then_home_and_previews_home_menu_closed(world: &mut BddWorld) {
    step_check(
        world,
        "document_tabs",
        "then_home_and_previews_home_menu_closed",
    );
}

#[then("the Home workspace remains active")]
fn then_home_and_previews_home_remains(world: &mut BddWorld) {
    step_check(
        world,
        "document_tabs",
        "then_home_and_previews_home_remains",
    );
}

#[then("the open documents remain available in the tab strip")]
fn then_home_and_previews_documents_remain(world: &mut BddWorld) {
    step_check(
        world,
        "document_tabs",
        "then_home_and_previews_documents_remain",
    );
}

#[given("the Home tab is visible but inactive")]
fn given_home_and_previews_home_inactive(world: &mut BddWorld) {
    set_flag(
        world,
        "document_tabs.given_home_and_previews_home_inactive",
        true,
    );
}
