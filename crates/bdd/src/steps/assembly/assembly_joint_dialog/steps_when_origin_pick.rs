// SPDX-License-Identifier: GPL-2.0-only
//! Origin-pick helpers for Place/Edit Joint When steps (#4302), split from `steps_when`.

use crate::{a11y::A11yNode, steps::assembly::helpers::wait_for_widget, world::BddWorld};

pub(super) fn pick_origin_for_occ(world: &mut BddWorld, selector: Option<&str>, occ_idx: usize) {
    let target = occurrence_yz_plane_label(world, occ_idx);
    let mut nodes = browser_nodes_listing(world, &target);
    if let Some(pt) = low_target_origin_collapse_point(&nodes, occ_idx, &target) {
        super::invalidate_a11y_cache();
        world.click_at(pt).expect("collapse assembly Origin");
        std::thread::sleep(std::time::Duration::from_millis(50));
        nodes = world.query_widgets().unwrap_or_default();
    }
    if let Some(sel) = selector {
        let pt = cached_center_or_wait(world, &nodes, sel, "selector center");
        super::invalidate_a11y_cache();
        world.click_at(pt).expect("click origin selector");
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    let pt = cached_center_or_wait(world, &nodes, &target, "target center");
    super::invalidate_a11y_cache();
    world.click_at(pt).expect("click origin target");
}

/// Browser label of the YZ plane of occurrence `occ_idx` (the first one when out of range).
fn occurrence_yz_plane_label(world: &BddWorld, occ_idx: usize) -> String {
    let occs = crate::steps::assembly::helpers::list_occurrences(world);
    let occ = occs
        .get(occ_idx)
        .or_else(|| occs.first())
        .expect("occurrence");
    format!("YZ Plane ({})", occ.name)
}

/// A widget snapshot, expanding the assembly browser first when `target` is not listed.
fn browser_nodes_listing(world: &mut BddWorld, target: &str) -> Vec<A11yNode> {
    let nodes = super::a11y_cache::query_cached(world);
    if crate::a11y::find_widget_by_name(&nodes, target).is_some() {
        return nodes;
    }
    super::expand_assembly_browser(world);
    world.query_widgets().unwrap_or_default()
}

/// The assembly Origin tree row to collapse when the second occurrence's plane sits below
/// y=880 behind the expanded origin planes; None when no collapse is needed.
fn low_target_origin_collapse_point(
    nodes: &[A11yNode],
    occ_idx: usize,
    target: &str,
) -> Option<[i16; 2]> {
    if occ_idx == 0 || crate::a11y::find_widget_by_name(nodes, "XY Plane").is_none() {
        return None;
    }
    let target_low = crate::a11y::find_widget_by_name(nodes, target)
        .and_then(|n| n.center())
        .is_some_and(|[_, y]| y > 880);
    if !target_low {
        return None;
    }
    nodes
        .iter()
        .find(|n| n.name == "Origin" && n.role.contains("tree"))
        .and_then(|n| n.center())
}

/// Centre of `label` from the snapshot, else from a live wait (panics with `center_context`).
pub(super) fn cached_center_or_wait(
    world: &BddWorld,
    nodes: &[A11yNode],
    label: &str,
    center_context: &str,
) -> [i16; 2] {
    crate::a11y::find_widget_by_name(nodes, label)
        .and_then(|n| n.center())
        .unwrap_or_else(|| {
            wait_for_widget(world, label)
                .center()
                .expect(center_context)
        })
}
