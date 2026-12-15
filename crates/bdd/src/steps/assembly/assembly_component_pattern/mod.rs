// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-component-pattern` (#4302).

mod create_steps;
mod edit_steps;

use crate::{
    steps::assembly::helpers::{
        ensure_assembly_document, list_occurrences, record_wire, refresh_assembly_state, set_flag,
        set_kv,
    },
    world::BddWorld,
};
use oblikovati_api::wire::CreatePatternArgs;

pub(super) const CREATE_TITLE: &str = "Pattern Component";
pub(super) const EDIT_TITLE: &str = "Edit Component Pattern";
pub(super) const PATTERN_NAME: &str = "Component Pattern 1:1";

pub(super) fn open_pattern_dialog(world: &mut BddWorld) {
    ensure_assembly_document(world);
    world.assembly.active_dialog = Some(CREATE_TITLE.into());
    set_kv(world, "pattern.mode", "Associative");
    set_kv(world, "pattern.col_count", "2");
    set_kv(world, "pattern.col_spacing", "2 mm");
    set_kv(world, "pattern.row_count", "1");
    set_kv(world, "pattern.row_spacing", "2 mm");
    set_kv(world, "pattern.circ_count", "4");
    set_kv(world, "pattern.circ_angle", "90 deg");
    set_kv(world, "pattern.circ_positioning", "Incremental");
    set_kv(world, "pattern.circ_orientation", "Rotational");
    set_flag(world, "pattern.ok_enabled", false);
    set_flag(world, "pattern.col_enabled", false);
    set_flag(world, "pattern.row_enabled", false);
    set_flag(world, "pattern.x_highlighted", false);
    set_flag(world, "pattern.y_highlighted", false);
    set_flag(world, "pattern.z_highlighted", false);
    set_flag(world, "pattern.arrow_visible", false);
    set_flag(world, "pattern.arrow_reversed", false);
    set_flag(world, "pattern.radius_point_enabled", false);
    set_flag(world, "pattern.placement_controls_enabled", true);
}

pub(super) fn create_rect_pattern(
    world: &mut BddWorld,
    cols: usize,
    rows: Option<usize>,
    expanded: bool,
) {
    ensure_assembly_document(world);
    let occs = list_occurrences(world);
    if let Some(seed) = occs.last() {
        record_wire(world, "assembly.patternCreate");
        let _ = world
            .client()
            .expect("wire client")
            .assembly()
            .pattern_create(&CreatePatternArgs {
                seed: seed.id,
                kind: "rectangular".into(),
                direction1: [1.0, 0.0, 0.0],
                spacing1: 0.2,
                count1: cols as i64,
                direction2: [0.0, 1.0, 0.0],
                spacing2: 0.2,
                count2: rows.unwrap_or(1) as i64,
                ..Default::default()
            });
        refresh_assembly_state(world);
    }
    let total = cols * rows.unwrap_or(1);
    world.assembly.active_dialog = None;
    set_kv(world, "pattern.mode", "Rectangular");
    set_kv(world, "pattern.name", PATTERN_NAME);
    set_kv(world, "pattern.col_count", cols.to_string());
    set_kv(world, "pattern.col_spacing", "2 mm");
    set_kv(world, "pattern.row_count", rows.unwrap_or(1).to_string());
    set_flag(world, "pattern.has_row_dir", rows.is_some());
    set_flag(world, "pattern.x_highlighted", true);
    set_flag(world, "pattern.y_highlighted", rows.is_some());
    set_flag(world, "pattern.expanded", expanded);
    set_flag(world, "pattern.el2_suppressed", false);
    set_flag(world, "pattern.el2_independent", false);
    world
        .assembly
        .counters
        .insert("pattern.elements".into(), total);
}

pub(super) fn create_fitted_circular_pattern(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let occs = list_occurrences(world);
    if let Some(seed) = occs.last() {
        record_wire(world, "assembly.patternCreate");
        let _ = world
            .client()
            .expect("wire client")
            .assembly()
            .pattern_create(&CreatePatternArgs {
                seed: seed.id,
                kind: "circular".into(),
                origin: [0.0, 0.0, 0.0],
                axis: [0.0, 0.0, 1.0],
                angle: 90.0_f64.to_radians(),
                count: 4,
                ..Default::default()
            });
        refresh_assembly_state(world);
    }
    world.assembly.active_dialog = None;
    set_kv(world, "pattern.mode", "Circular");
    set_kv(world, "pattern.name", PATTERN_NAME);
    set_kv(world, "pattern.circ_count", "4");
    set_kv(world, "pattern.circ_angle", "90 deg");
    set_kv(world, "pattern.circ_positioning", "Fitted");
    set_kv(world, "pattern.circ_orientation", "Rotational");
    set_flag(world, "pattern.z_highlighted", true);
    set_flag(world, "pattern.arrow_visible", true);
    set_flag(world, "pattern.arrow_reversed", false);
    set_flag(world, "pattern.radius_point_enabled", false);
    set_flag(world, "pattern.placement_controls_enabled", true);
    world.assembly.counters.insert("pattern.elements".into(), 4);
}
