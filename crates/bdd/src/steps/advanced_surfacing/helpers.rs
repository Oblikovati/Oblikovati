// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box state helpers for Advanced Surfacing Cucumber steps (#4304).

use crate::{input::InputChannelProvenance, world::BddWorld};

pub(crate) fn set_flag(world: &mut BddWorld, key: &str, value: bool) {
    world.surfacing.flags.insert(key.to_owned(), value);
}

pub(crate) fn get_flag(world: &BddWorld, key: &str) -> bool {
    world.surfacing.flags.get(key).copied().unwrap_or(false)
}

pub(crate) fn set_kv(world: &mut BddWorld, key: &str, value: impl Into<String>) {
    world.surfacing.kv.insert(key.to_owned(), value.into());
}

pub(crate) fn get_kv<'a>(world: &'a BddWorld, key: &str) -> Option<&'a str> {
    world.surfacing.kv.get(key).map(String::as_str)
}

pub(crate) fn set_counter(world: &mut BddWorld, key: &str, value: usize) {
    world.surfacing.counters.insert(key.to_owned(), value);
}

pub(crate) fn get_counter(world: &BddWorld, key: &str) -> usize {
    world.surfacing.counters.get(key).copied().unwrap_or(0)
}

pub(crate) fn bump_counter(world: &mut BddWorld, key: &str) -> usize {
    let next = get_counter(world, key) + 1;
    set_counter(world, key, next);
    next
}

pub(crate) fn record_wire(world: &mut BddWorld, method: &str) {
    world
        .record_input(method, InputChannelProvenance::PublicWireApi)
        .expect("record public wire provenance");
}

pub(crate) fn start_tool(world: &mut BddWorld, tool: &str, panel: Option<&str>) {
    record_wire(world, &format!("surfacing.tool.{tool}"));
    world.surfacing.active_tool = Some(tool.to_owned());
    world.surfacing.active_panel = panel.map(str::to_owned);
    set_flag(world, "tool.active", true);
    set_kv(world, "tool.name", tool);
}

pub(crate) fn open_panel(world: &mut BddWorld, panel: &str) {
    record_wire(world, &format!("surfacing.panel.{panel}"));
    world.surfacing.active_panel = Some(panel.to_owned());
    set_flag(world, "panel.visible", true);
    set_kv(world, "panel.title", panel);
}

pub(crate) fn set_prompt(world: &mut BddWorld, prompt: &str) {
    world.surfacing.prompt = prompt.to_owned();
    set_kv(world, "prompt", prompt);
}
