// SPDX-License-Identifier: GPL-2.0-only
//! Ribbon customization helpers delegating shared operations to [`crate::steps::shell::shared`].

pub(crate) use crate::steps::shell::shared::{
    assert_ribbon_populated, click_control, ensure_live_part, open_fixture_live as open_fixture,
    right_click_control, tap_live_key,
};
use crate::world::BddWorld;

pub(crate) fn assert_commands_available(world: &BddWorld) {
    let cmds = world
        .client()
        .expect("wire client")
        .commands()
        .list()
        .expect("commands.list should succeed");
    assert!(
        !cmds.commands.unwrap_or_default().is_empty(),
        "expected non-empty command catalog"
    );
}
