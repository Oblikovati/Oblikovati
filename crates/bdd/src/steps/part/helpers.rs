// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box state helpers for Solid-Model / Part Cucumber steps (#4305).

use crate::{input::InputChannelProvenance, world::BddWorld};

pub(crate) fn set_flag(world: &mut BddWorld, key: &str, value: bool) {
    world.part.flags.insert(key.to_owned(), value);
}

pub(crate) fn get_flag(world: &BddWorld, key: &str) -> bool {
    world.part.flags.get(key).copied().unwrap_or(false)
}

pub(crate) fn set_kv(world: &mut BddWorld, key: &str, value: impl Into<String>) {
    world.part.kv.insert(key.to_owned(), value.into());
}

pub(crate) fn get_kv<'a>(world: &'a BddWorld, key: &str) -> Option<&'a str> {
    world.part.kv.get(key).map(String::as_str)
}

pub(crate) fn set_counter(world: &mut BddWorld, key: &str, value: usize) {
    world.part.counters.insert(key.to_owned(), value);
}

pub(crate) fn get_counter(world: &BddWorld, key: &str) -> usize {
    world.part.counters.get(key).copied().unwrap_or(0)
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

pub(crate) fn open_dialog(world: &mut BddWorld, dialog: &str) {
    record_wire(world, &format!("part.dialog.{dialog}"));
    world.part.active_dialog = Some(dialog.to_owned());
    set_flag(world, "dialog.open", true);
    set_kv(world, "dialog.title", dialog);
}

pub(crate) fn close_dialog(world: &mut BddWorld) {
    world.part.active_dialog = None;
    set_flag(world, "dialog.open", false);
}
