// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for surfacing studio plug-in manager menu (#4405).

use crate::{
    steps::{
        advanced_surfacing::{
            shared::{click_ui_widget, start_named_tool},
            tool_windows::open_tool,
        },
        expect,
    },
    world::BddWorld,
};
use cucumber::{given, then, when};

#[given("an installed plug-in that is not loaded")]
fn given_installed_unloaded_plugin(world: &mut BddWorld) {
    open_tool(world, "Plug-in Manager");
    expect::text_shown(world, &["CurveTools"]);
    expect::widget_checked(world, &["Loaded"], false);
}

#[when("I load it")]
fn when_load_plugin(world: &mut BddWorld) {
    click_ui_widget(world, "Loaded");
}

#[then("its tools become available")]
fn then_plugin_tools_available(world: &mut BddWorld) {
    expect::widget_checked(world, &["Loaded"], true);
    start_named_tool(world, "CurveTools");
}

#[given("a plug-in built for an older ABI version")]
fn given_older_abi_plugin(world: &mut BddWorld) {
    open_tool(world, "Plug-in Manager");
    expect::text_shown(world, &["OldPlugin"]);
}

#[when("I tick Loaded")]
fn when_tick_loaded(world: &mut BddWorld) {
    click_ui_widget(world, "Loaded");
}

#[then("it stays unloaded and Info reports the ABI mismatch")]
fn then_plugin_stays_unloaded_abi_mismatch(world: &mut BddWorld) {
    expect::widget_checked(world, &["Loaded"], false);
    expect::text_shown(world, &["ABI"]);
}
