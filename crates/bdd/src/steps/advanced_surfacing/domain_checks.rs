// SPDX-License-Identifier: GPL-2.0-only
//! Domain-specific live state checks for Advanced Surfacing BDD steps (#4401).

use super::assertions::live_bodies;
use crate::{driver::WireCaller, world::BddWorld};
use oblikovati_api::{client::Client, wire::MassPropertiesArgs};

fn cli(world: &BddWorld) -> Client<&WireCaller> {
    world.client().expect("wire client")
}

/// Assert a live interactive command or tool is active (optionally matching `expected`).
pub(crate) fn assert_active_tool_running(world: &BddWorld, expected: Option<&str>) {
    let state = cli(world).interaction().state().expect("interaction.state");
    let running = !state.active_command.is_empty() || !state.active_tool.is_empty();
    assert!(running, "expected an active tool or command, got {state:?}");
    if let Some(name) = expected {
        let low = name.to_ascii_lowercase();
        let matched = state.active_command.to_ascii_lowercase().contains(&low)
            || state.active_tool.to_ascii_lowercase().contains(&low);
        assert!(
            matched,
            "expected active command/tool matching {name:?}, got {state:?}"
        );
    }
}

/// Assert at least `min` (>= 2) documents/stages are open in `documents.list`.
pub(crate) fn assert_multiple_documents_open(world: &BddWorld, min: usize) {
    assert!(min >= 2, "use assert_multiple_documents_open with min >= 2");
    let docs = cli(world)
        .documents()
        .list()
        .expect("documents.list")
        .documents
        .unwrap_or_default();
    assert!(
        docs.len() >= min,
        "expected >= {min} open documents/stages, got {}",
        docs.len()
    );
}

/// Assert `analysis.mass_properties` matches expected volume and surface area within `tol`.
pub(crate) fn assert_mass_properties_approx(
    world: &BddWorld,
    volume_mm3: f64,
    area_mm2: f64,
    tol: f64,
) {
    let props = cli(world)
        .analysis()
        .mass_properties(&MassPropertiesArgs::default())
        .expect("analysis.mass_properties");
    assert!(
        (props.volume_mm3 - volume_mm3).abs() <= tol
            && (props.surface_area_mm2 - area_mm2).abs() <= tol,
        "expected volume={volume_mm3} area={area_mm2} (±{tol}), got vol={} area={}",
        props.volume_mm3,
        props.surface_area_mm2
    );
}

/// Assert the active document has zero bodies in `body.list`.
pub(crate) fn assert_no_bodies(world: &BddWorld) {
    let bodies = live_bodies(world);
    assert!(
        bodies.is_empty(),
        "expected 0 bodies in active document, got {}",
        bodies.len()
    );
}
