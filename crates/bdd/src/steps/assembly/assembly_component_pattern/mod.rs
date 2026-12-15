// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-component-pattern` (#4302).

mod create_steps;
mod edit_steps;

use crate::{
    steps::assembly::helpers::{
        click_widget_live, ensure_assembly_document, list_occurrences, record_wire,
        refresh_assembly_state, wait_for_widget,
    },
    world::BddWorld,
};
use oblikovati_api::{
    json::EmptyObject,
    wire::{CreatePatternArgs, PatternInfo},
};

pub(super) const CREATE_TITLE: &str = "Pattern Component";
pub(super) const EDIT_TITLE: &str = "Edit Component Pattern";
pub(super) const PATTERN_NAME: &str = "Component Pattern 1:1";

pub(super) fn open_pattern_dialog(world: &mut BddWorld) {
    ensure_assembly_document(world);
    if world.find_widget("Feature Pattern Select").is_ok() {
        return;
    }
    let _ = click_widget_live(world, "Pattern");
    let _ = wait_for_widget(world, "Components");
    world.assembly.active_dialog = Some(CREATE_TITLE.into());
}

pub(super) fn list_patterns(world: &mut BddWorld) -> Vec<PatternInfo> {
    record_wire(world, "assembly.patternList");
    world
        .client()
        .expect("wire client")
        .assembly()
        .pattern_list(&EmptyObject::default())
        .expect("assembly.patternList should succeed")
        .patterns
        .unwrap_or_default()
}

pub(super) fn latest_pattern(world: &mut BddWorld) -> PatternInfo {
    list_patterns(world)
        .into_iter()
        .last()
        .expect("expected at least one component pattern in assembly")
}

fn create_pattern_wire(world: &mut BddWorld, args: &CreatePatternArgs) {
    record_wire(world, "assembly.patternCreate");
    world
        .client()
        .expect("wire client")
        .assembly()
        .pattern_create(args)
        .expect("assembly.patternCreate should succeed");
    refresh_assembly_state(world);
    world.assembly.active_dialog = None;
}

fn rect_pattern_args(seed: u64, cols: usize, rows: Option<usize>) -> CreatePatternArgs {
    CreatePatternArgs {
        seed,
        kind: "rectangular".into(),
        direction1: [1.0, 0.0, 0.0],
        spacing1: 0.2,
        count1: cols as i64,
        direction2: [0.0, 1.0, 0.0],
        spacing2: 0.2,
        count2: rows.unwrap_or(1) as i64,
        ..Default::default()
    }
}

pub(super) fn create_rect_pattern(
    world: &mut BddWorld,
    cols: usize,
    rows: Option<usize>,
    expanded: bool,
) {
    ensure_assembly_document(world);
    let seed = list_occurrences(world)
        .pop()
        .expect("expected seed occurrence for pattern");
    create_pattern_wire(world, &rect_pattern_args(seed.id, cols, rows));
    if expanded && world.find_widget(PATTERN_NAME).is_ok() {
        let _ = click_widget_live(world, PATTERN_NAME);
    }
}

pub(super) fn create_fitted_circular_pattern(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let seed = list_occurrences(world)
        .pop()
        .expect("expected seed occurrence for circular pattern");
    let args = CreatePatternArgs {
        seed: seed.id,
        kind: "circular".into(),
        origin: [0.0, 0.0, 0.0],
        axis: [0.0, 0.0, 1.0],
        angle: 90.0_f64.to_radians(),
        count: 4,
        ..Default::default()
    };
    create_pattern_wire(world, &args);
}
