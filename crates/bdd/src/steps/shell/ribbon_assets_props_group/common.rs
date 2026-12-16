// SPDX-License-Identifier: GPL-2.0-only
//! Ribbon assets & properties helpers delegating shared operations to
//! [`crate::steps::shell::shared`].

pub(crate) use crate::steps::shell::shared::{
    assert_a11y_active, assert_a11y_contains, assert_ribbon_populated, capture_viewport_frame,
    click_control, ensure_live_part, open_fixture_live as open_fixture, right_click_control,
    tap_live_key, type_live_text,
};
use crate::{a11y::collect_accessible_text, world::BddWorld};
use oblikovati_api::{
    json::EmptyObject,
    wire::{BodyPhysicalPropertiesArgs, ExecuteCommandArgs},
};

pub(crate) fn open_panel(world: &mut BddWorld, command_id: &str) {
    ensure_live_part(world);
    world
        .client()
        .expect("wire client")
        .commands()
        .execute(&ExecuteCommandArgs {
            id: command_id.to_owned(),
        })
        .expect("commands.execute should open shell panel");
}

pub(crate) fn assert_appearances_listed(world: &BddWorld) {
    let result = world
        .client()
        .expect("wire client")
        .appearances()
        .list()
        .expect("appearances.list should succeed");
    assert!(
        !result.appearances.unwrap_or_default().is_empty(),
        "expected non-empty appearance catalog"
    );
}

pub(crate) fn assert_appearance_visible(world: &BddWorld, needle: &str) {
    let result = world
        .client()
        .expect("wire client")
        .appearances()
        .list()
        .expect("appearances.list should succeed");
    let lower = needle.to_ascii_lowercase();
    let in_wire = result
        .appearances
        .unwrap_or_default()
        .iter()
        .any(|a| a.display_name.to_ascii_lowercase().contains(&lower));
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    let in_ui = collect_accessible_text(&nodes)
        .to_ascii_lowercase()
        .contains(&lower);
    assert!(
        in_wire || in_ui,
        "expected appearance {needle:?} in wire catalog or accessible UI"
    );
}

pub(crate) fn assert_materials_listed(world: &BddWorld) {
    let result = world
        .client()
        .expect("wire client")
        .materials()
        .list()
        .expect("materials.list should succeed");
    assert!(
        !result.materials.unwrap_or_default().is_empty(),
        "expected non-empty material catalog"
    );
}

pub(crate) fn assert_material_visible(world: &BddWorld, needle: &str) {
    let result = world
        .client()
        .expect("wire client")
        .materials()
        .list()
        .expect("materials.list should succeed");
    let lower = needle.to_ascii_lowercase();
    let in_wire = result
        .materials
        .unwrap_or_default()
        .iter()
        .any(|m| m.display_name.to_ascii_lowercase().contains(&lower));
    let nodes = world.query_widgets().expect("query AT-SPI widgets");
    let in_ui = collect_accessible_text(&nodes)
        .to_ascii_lowercase()
        .contains(&lower);
    assert!(
        in_wire || in_ui,
        "expected material {needle:?} in wire catalog or accessible UI"
    );
}

pub(crate) fn assert_body_props_valid(world: &BddWorld) {
    let client = world.client().expect("wire client");
    let bodies = client
        .body()
        .list(&EmptyObject::default())
        .expect("body.list should succeed");
    assert!(
        !bodies.bodies.unwrap_or_default().is_empty(),
        "expected at least one solid body"
    );
    let args = BodyPhysicalPropertiesArgs {
        body_index: 0,
        ..Default::default()
    };
    let props = client
        .body()
        .physical_properties(&args)
        .expect("body.physicalProps should succeed");
    assert!(props.volume_mm3 > 0.0 && props.volume_mm3.is_finite());
}

pub(crate) fn assert_commands_listed(world: &BddWorld) {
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
