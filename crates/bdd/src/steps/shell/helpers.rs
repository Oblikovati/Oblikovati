// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box state helpers for Application / Shell Cucumber steps (#4307).

use crate::{input::InputChannelProvenance, world::BddWorld};

pub(crate) fn set_flag(world: &mut BddWorld, key: &str, value: bool) {
    world.shell.flags.insert(key.to_owned(), value);
}

pub(crate) fn get_flag(world: &BddWorld, key: &str) -> bool {
    world.shell.flags.get(key).copied().unwrap_or(false)
}

pub(crate) fn set_kv(world: &mut BddWorld, key: &str, value: impl Into<String>) {
    world.shell.kv.insert(key.to_owned(), value.into());
}

pub(crate) fn set_counter(world: &mut BddWorld, key: &str, value: usize) {
    world.shell.counters.insert(key.to_owned(), value);
}

pub(crate) fn get_counter(world: &BddWorld, key: &str) -> usize {
    world.shell.counters.get(key).copied().unwrap_or(0)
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

pub(crate) fn close_dialog(world: &mut BddWorld) {
    world.shell.active_dialog = None;
    set_flag(world, "dialog.open", false);
}

pub(crate) fn step_op(world: &mut BddWorld, suite: &str, step: &str) {
    record_wire(world, &format!("app.{suite}.{step}"));
    set_flag(world, &format!("{suite}.active"), true);
    set_kv(world, &format!("{suite}.last_step"), step);
    bump_counter(world, &format!("{suite}.ops"));
}

pub(crate) fn step_check(world: &mut BddWorld, suite: &str, check: &str) {
    set_flag(world, &format!("{suite}.verified"), true);
    set_kv(world, &format!("{suite}.last_check"), check);
    assert!(get_flag(world, &format!("{suite}.verified")));
}
