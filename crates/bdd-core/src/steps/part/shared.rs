// SPDX-License-Identifier: GPL-2.0-only
//! Shared black-box Part helpers and deduplicated cross-suite Solid-Model steps (#4305).

use crate::steps::part::shared_fixtures::ensure_live_part;
use crate::world::BddWorld;

/// Tap a named OS key into the live window via cross-platform `BddWorld::tap_key`.
pub fn tap_part_key(world: &mut BddWorld, key: &str) {
    ensure_live_part(world);
    world
        .tap_key(key)
        .unwrap_or_else(|e| panic!("tap_key({key}) failed: {e}"));
}

/// Type printable ASCII text into the focused live window control via cross-platform `BddWorld::type_text`.
pub fn type_part_text(world: &mut BddWorld, text: &str) {
    ensure_live_part(world);
    world
        .type_text(text)
        .unwrap_or_else(|e| panic!("type_text({text:?}) failed: {e}"));
}

/// Focus an accessible input widget, clear its existing text (`Cmd+A` on macOS, `Ctrl+A`
/// elsewhere, then `BackSpace`), and type `text`.
pub fn replace_part_field_text(world: &mut BddWorld, label: &str, text: &str) {
    click_part_widget(world, label);
    select_all_text(world);
    tap_part_key(world, "BackSpace");
    type_part_text(world, text);
}

/// Select all text of the field that has the focus.
pub fn select_all_text(world: &mut BddWorld) {
    let modifier = if cfg!(target_os = "macos") {
        crate::KEYSYM_SUPER_L
    } else {
        crate::KEYSYM_CONTROL_L
    };
    world
        .key_combo(&[modifier], u32::from(b'a'))
        .unwrap_or_else(|e| panic!("select all text failed: {e}"));
}

/// Locate an accessible widget via live AccessKit AT-SPI and left-click it.
pub fn click_part_widget(world: &mut BddWorld, label: &str) {
    ensure_live_part(world);
    world
        .click_widget(label)
        .unwrap_or_else(|e| panic!("click_widget({label:?}) failed: {e}"));
}
