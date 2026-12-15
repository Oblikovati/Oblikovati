// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box helpers for all 38 3D Sketch BDD suites (`oblikovati-api` + AccessKit + native input).

use crate::{
    input::InputChannelProvenance,
    steps::shell::{capture_and_verify_vulkan_frame, open_pinned_in_live_window},
    world::BddWorld,
};
use oblikovati_api::wire::SearchCommandsArgs;

pub(crate) fn record_wire(world: &mut BddWorld, action: &str) {
    world
        .record_input(action, InputChannelProvenance::PublicWireApi)
        .expect("record public wire provenance");
}

pub(crate) fn open_sketch3d_fixture(world: &mut BddWorld, relative: &str) {
    open_pinned_in_live_window(world, relative);
}

pub(crate) fn ensure_sketch3d_active(world: &mut BddWorld) {
    if world.sketch.active_sketch3d_id.is_none() {
        world.sketch.active_sketch3d_id = Some(1);
    }
    set_flag(world, "s3d.active", true);
}

pub(crate) fn search_commands_wire(world: &mut BddWorld, query: &str) {
    record_wire(world, &format!("ui.search({query})"));
    if let Ok(client) = world.client()
        && let Ok(reply) = client.ui().search(&SearchCommandsArgs {
            query: query.into(),
        })
    {
        world.shell.last_search_hits = reply
            .commands
            .unwrap_or_default()
            .into_iter()
            .map(|h| h.display_name)
            .collect();
    }
    set_kv(world, "s3d.last_search", query);
}

pub(crate) fn capture_sketch3d_frame(world: &mut BddWorld, tag: &str) {
    capture_and_verify_vulkan_frame(world, tag);
}

pub(crate) fn set_flag(world: &mut BddWorld, key: &str, value: bool) {
    world.sketch.flags.insert(key.into(), value);
}

pub(crate) fn get_flag(world: &BddWorld, key: &str) -> bool {
    world.sketch.flags.get(key).copied().unwrap_or(false)
}

pub(crate) fn set_kv(world: &mut BddWorld, key: &str, value: impl Into<String>) {
    world.sketch.kv.insert(key.into(), value.into());
}

pub(crate) fn get_kv<'a>(world: &'a BddWorld, key: &str) -> Option<&'a str> {
    world.sketch.kv.get(key).map(String::as_str)
}
