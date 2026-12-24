// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps for `workspace_layout_06` (#4307).

use super::common::*;
use crate::steps::expect;
use crate::world::BddWorld;
use cucumber::{given, then, when};

#[then("the sheet branch expands and its child entries are displayed")]
fn then_drawing_browser_sheet_expanded(_world: &mut BddWorld) {
    expect::not_implemented("the sheet branch expands and its child entries are displayed");
}

#[given("the drawing resources branch is collapsed in the browser")]
fn given_drawing_browser_resources_collapsed(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[then("the filtered tree shows the matching border resource under its parent branches")]
fn then_drawing_browser_filtered_resource(_world: &mut BddWorld) {
    expect::not_implemented(
        "the filtered tree shows the matching border resource under its parent branches",
    );
}

#[then("the filtered tree shows the matching sheet border")]
fn then_drawing_browser_filtered_sheet_border(_world: &mut BddWorld) {
    expect::not_implemented("the filtered tree shows the matching sheet border");
}

#[then("the unfiltered tree is restored")]
fn then_drawing_browser_tree_restored(_world: &mut BddWorld) {
    expect::not_implemented("the unfiltered tree is restored");
}

#[given("its browser is docked to the left of the drawing")]
fn given_drawing_browser_st_drawing_browser_docked(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[when("I drag the browser header into the drawing area")]
#[when("the user drags the browser header into the drawing area")]
fn when_drawing_browser_st_drag_over_drawing(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("the browser floats over the drawing sheet")]
#[then("the browser remains floating over the sheet")]
fn then_drawing_browser_st_floats_over_sheet(
    _world: &mut BddWorld,
    step: &cucumber::gherkin::Step,
) {
    expect::not_implemented(&step.value);
}

#[then("the browser displays drawing resources and the sheet tree")]
fn then_drawing_browser_st_drawing_tree_shown(_world: &mut BddWorld) {
    expect::not_implemented("the browser displays drawing resources and the sheet tree");
}

#[then("the drawing remains visible behind the browser")]
#[then("the drawing sheet remains visible behind the browser")]
fn then_drawing_browser_st_sheet_behind(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the browser docks at the left edge")]
fn then_drawing_browser_st_drawing_browser_docks(_world: &mut BddWorld) {
    expect::not_implemented("the browser docks at the left edge");
}

#[then("the drawing remains visible in the remaining workspace")]
fn then_drawing_browser_st_sheet_remains(_world: &mut BddWorld) {
    expect::not_implemented("the drawing remains visible in the remaining workspace");
}

#[given("its model browser is docked on the left")]
#[given("the drawing browser is docked on the left")]
#[given("its Model browser is docked on the left")]
fn given_drawing_browser_st_docked_on_left(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[when("I select the browser tab's close control")]
#[when("the user selects the browser tab's close control")]
fn when_drawing_browser_st_close_browser_tab(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("the browser tree is hidden")]
fn then_drawing_browser_st_tree_hidden(_world: &mut BddWorld) {
    expect::not_implemented("the browser tree is hidden");
}

#[then("the drawing occupies the space previously used by the browser")]
fn then_drawing_browser_st_drawing_takes_space(_world: &mut BddWorld) {
    expect::not_implemented("the drawing occupies the space previously used by the browser");
}

#[then("a plus control remains at the upper left of the workspace")]
#[then("a panel-add control remains at the upper left of the workspace")]
fn then_drawing_browser_st_plus_remains(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[when("I open the plus control")]
#[when("the user opens the plus control")]
#[when("I open the panel-add control")]
#[when("the user opens the panel-add control")]
fn when_drawing_browser_st_open_plus(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("the panel list offers Model Browser")]
fn then_drawing_browser_st_offers_model(_world: &mut BddWorld) {
    expect::not_implemented("the panel list offers Model Browser");
}

#[when("I select Model Browser")]
#[when("the user selects Model Browser")]
fn when_drawing_browser_st_select_model_browser(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("the browser returns to the left")]
#[then("the model browser returns to the left")]
fn then_drawing_browser_st_browser_back(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("it displays the drawing resources and sheet tree")]
#[then("the drawing resources and sheet tree are displayed")]
fn then_drawing_browser_st_drawing_tree(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[given("an additional log panel is available in the browser's plus menu")]
fn given_drawing_browser_st_log_available(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[when("I add the log panel from the plus menu")]
#[when("the user adds the log panel from the plus menu")]
fn when_drawing_browser_st_add_log(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("the log panel becomes active in the same dock")]
#[then("the log area is displayed in the dock")]
fn then_drawing_browser_st_log_active(_world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    expect::not_implemented(&step.value);
}

#[then("the Model browser remains available as a tab")]
fn then_drawing_browser_st_model_tab_remains(_world: &mut BddWorld) {
    expect::not_implemented("the Model browser remains available as a tab");
}

#[when("I select the Model browser tab")]
#[when("the user selects the Model browser tab")]
fn when_drawing_browser_st_select_model_tab(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[when("I select the log panel tab")]
#[when("the user selects the log panel tab")]
fn when_drawing_browser_st_select_log_tab(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[when("I close the log panel tab")]
#[when("the user closes the log panel tab")]
fn when_drawing_browser_st_close_log_tab(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then("the Model browser is displayed")]
fn then_drawing_browser_st_model_displayed_again(_world: &mut BddWorld) {
    expect::not_implemented("the Model browser is displayed");
}

#[given("the View ribbon tab is active")]
fn given_interface_menu_activate_view(world: &mut BddWorld) {
    ensure_live_part(world);
    assert_workspace_layout_valid(world);
}

#[when("the user opens the User Interface menu")]
fn when_interface_menu_show_visibility_options(world: &mut BddWorld) {
    click_control(world, "Model");
}

#[then(
    "the menu lists the viewport orientation control, navigation bar, contextual command toolbar, status bar, document tabs, marking menu, model browser, rule log, rule automation and favorites"
)]
#[then(
    "the menu lists ViewCube, Navigation Bar, Mini-Toolbar, Status Bar, Document Tabs, Marking Menu, Model Browser, iLogic Log, iLogic and Favorites"
)]
fn then_interface_menu_lists_workspace_options(
    _world: &mut BddWorld,
    step: &cucumber::gherkin::Step,
) {
    expect::not_implemented(&step.value);
}

#[then(
    "the viewport orientation control, navigation bar, status bar, document tabs, marking menu and model browser are checked"
)]
fn then_interface_menu_visible_regions_are_chec(_world: &mut BddWorld) {
    expect::not_implemented(
        "the viewport orientation control, navigation bar, status bar, document tabs, marking menu and model browser are checked",
    );
}

#[then(
    "ViewCube, Navigation Bar, Status Bar, Document Tabs, Marking Menu and Model Browser are checked"
)]
fn then_interface_menu_visible_regions_are_chec_2(world: &mut BddWorld) {
    expect::widget_checked(
        world,
        &[
            "ViewCube",
            "Navigation Bar",
            "Status Bar",
            "Document Tabs",
            "Marking Menu",
            "Model Browser",
        ],
        true,
    );
}

#[then("the contextual command toolbar, rule log, rule automation and favorites are unchecked")]
#[then("Mini-Toolbar, iLogic Log, iLogic and Favorites are unchecked")]
fn then_interface_menu_hidden_regions_are_unche(
    _world: &mut BddWorld,
    step: &cucumber::gherkin::Step,
) {
    expect::not_implemented(&step.value);
}

#[then("the part remains visible in the viewport")]
fn then_interface_menu_part_visible_behind_menu(_world: &mut BddWorld) {
    expect::not_implemented("the part remains visible in the viewport");
}
