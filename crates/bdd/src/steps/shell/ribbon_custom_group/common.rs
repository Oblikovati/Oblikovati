// SPDX-License-Identifier: GPL-2.0-only
//! Ribbon customization helpers delegating shared operations to [`crate::steps::shell::shared`].

pub(crate) use crate::steps::shell::shared::{
    assert_a11y_active, assert_a11y_contains, assert_ribbon_populated, assert_table_in_a11y,
    click_control, ensure_live_part, open_fixture_live as open_fixture, right_click_control,
    tap_live_key,
};
use crate::world::BddWorld;
use cucumber::gherkin::Step;
use oblikovati_api::wire::ExecuteCommandArgs;

pub(crate) fn open_customization_panel(world: &mut BddWorld) {
    ensure_live_part(world);
    world
        .client()
        .expect("wire client")
        .commands()
        .execute(&ExecuteCommandArgs {
            id: "Shell.RibbonCustomization".into(),
        })
        .expect("commands.execute Shell.RibbonCustomization should succeed");
}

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

pub(crate) fn click_table_items(world: &mut BddWorld, step: &Step) {
    let table = step.table.as_ref().expect("expected step data table");
    for row in &table.rows {
        if let Some(first) = row.first().map(|s| s.trim()).filter(|s| !s.is_empty()) {
            click_control(world, first);
        }
    }
}
