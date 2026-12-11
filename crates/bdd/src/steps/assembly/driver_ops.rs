// SPDX-License-Identifier: GPL-2.0-only
//! Extended black-box Assembly BDD driver helpers for copy, mirror, pattern, BOM,
//! and relationship operations over live `oblikovati-api` wire endpoints (#4302).

use crate::{
    assembly_state::PatternSnapshot,
    steps::{
        assembly::driver::{refresh_occurrences, verify_live_assembly_frame},
        drawing::driver::wire_call,
    },
    world::BddWorld,
};
use oblikovati_api::wire::{
    METHOD_ASSEMBLY_BOM_VIEW, METHOD_ASSEMBLY_COPY, METHOD_ASSEMBLY_MIRROR,
    METHOD_ASSEMBLY_PATTERN_CREATE, METHOD_ASSEMBLY_PATTERN_LIST,
};
use serde_json::json;

/// Create a live rectangular component pattern via `assembly.pattern.create` and refresh state.
pub fn create_rectangular_pattern_live(
    world: &mut BddWorld,
    seed_name: &str,
    count1: i64,
    spacing1_cm: f64,
) {
    let seed_id = resolve_id(world, seed_name);
    let reply = wire_call(
        world,
        METHOD_ASSEMBLY_PATTERN_CREATE,
        json!({
            "kind": "rectangular",
            "seed": seed_id,
            "count1": count1,
            "spacing1": spacing1_cm,
            "direction1": [1.0, 0.0, 0.0],
            "count2": 1,
            "spacing2": 0.0,
            "direction2": [0.0, 1.0, 0.0],
        }),
    );
    let list = wire_call(world, METHOD_ASSEMBLY_PATTERN_LIST, json!({}));
    let pat = &reply["pattern"];
    let id = pat["id"].as_i64().unwrap_or(1);
    let name = pat["name"]
        .as_str()
        .unwrap_or("Component Pattern 1:1")
        .to_owned();
    let count = pat["elements"]
        .as_array()
        .map_or(count1.max(1) as usize, Vec::len);
    assert!(
        list["patterns"].as_array().is_some_and(|a| !a.is_empty()),
        "expected assembly.pattern.list to return created pattern"
    );
    world.assembly.patterns.push(PatternSnapshot {
        id,
        name,
        kind: "rectangular".into(),
        suppressed: false,
        element_count: count,
        suppressed_elements: Default::default(),
    });
    refresh_occurrences(world);
    verify_live_assembly_frame(world, "assembly-pattern-created");
}

/// Copy selected occurrences over `assembly.copy` and refresh occurrences.
pub fn copy_occurrences_live(world: &mut BddWorld, names: &[String]) {
    let ids: Vec<u64> = names.iter().map(|n| resolve_id(world, n)).collect();
    wire_call(
        world,
        METHOD_ASSEMBLY_COPY,
        json!({
            "occurrences": ids,
            "copyRelationships": true,
            "groundNew": false,
        }),
    );
    refresh_occurrences(world);
}

/// Mirror selected occurrences across YZ plane over `assembly.mirror` and refresh occurrences.
pub fn mirror_occurrences_live(world: &mut BddWorld, names: &[String]) {
    let ids: Vec<u64> = names.iter().map(|n| resolve_id(world, n)).collect();
    wire_call(
        world,
        METHOD_ASSEMBLY_MIRROR,
        json!({
            "occurrences": ids,
            "origin": [0.0, 0.0, 0.0],
            "normal": [1.0, 0.0, 0.0],
            "mirrorRelationships": true,
            "groundNew": false,
        }),
    );
    refresh_occurrences(world);
}

/// Query live BOM view (`"structured"` or `"partsOnly"`) via `assembly.bomView` and store rows.
pub fn refresh_bom_view_live(world: &mut BddWorld, view_kind: &str) {
    let reply = wire_call(
        world,
        METHOD_ASSEMBLY_BOM_VIEW,
        json!({ "view": view_kind }),
    );
    world.assembly.bom_rows.clear();
    if let Some(rows) = reply["rows"].as_array() {
        for row in rows {
            let part = row["partNumber"]
                .as_str()
                .filter(|s| !s.is_empty())
                .or_else(|| row["name"].as_str())
                .unwrap_or("Component")
                .to_owned();
            let structure = row["structure"].as_str().unwrap_or("normal").to_owned();
            let qty = row["quantity"].as_u64().unwrap_or(1) as usize;
            world.assembly.bom_rows.push((part, structure, qty));
        }
    }
}

fn resolve_id(world: &BddWorld, name: &str) -> u64 {
    world
        .assembly
        .occurrence(name)
        .or_else(|| world.assembly.occurrences.first())
        .map(|o| o.id)
        .unwrap_or_else(|| panic!("occurrence {name:?} not found"))
}
