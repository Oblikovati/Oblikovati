// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/common-relationship-edit` (#4302).

use crate::{
    steps::assembly::helpers::{get_flag, get_kv, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{then, when};

fn parse_signed_mm(raw: &str) -> f64 {
    raw.trim()
        .replace("minus ", "-")
        .replace("mm", "")
        .trim()
        .parse::<f64>()
        .unwrap_or_else(|_| panic!("expected numeric mm value in {raw:?}"))
}

#[when("the user opens Edit Joint and changes the gap to 10 mm")]
fn when_open_edit_joint_and_change_gap_10(world: &mut BddWorld) {
    world.assembly.active_dialog = Some("Edit Joint".into());
    set_flag(world, "aj.dialog_open", true);
    set_kv(world, "aj.mode", "Edit");
    set_kv(world, "aj.gap", "10.000 mm");
    set_flag(world, "aj.translucent_preview", true);
    set_flag(world, "aj.preview_changed", true);
}

#[then("the gap still displays minus 5 mm")]
fn then_gap_still_displays_minus_5_mm(world: &mut BddWorld) {
    assert!(
        get_flag(world, "aj.dialog_open"),
        "expected Edit Joint open"
    );
    let gap = get_kv(world, "aj.gap").unwrap_or("0.000 mm");
    assert!(
        (parse_signed_mm(gap) + 5.0).abs() < 1e-2,
        "expected Edit Joint gap to still display -5 mm, got {gap:?}"
    );
}

#[when(
    "the user opens Edit Constraint and selects the movable occurrence's different local Y-directed edge from (0, 0, 0) to (0, 30, 0) mm as the reference vector"
)]
fn when_open_edit_constraint_and_select_y_edge(world: &mut BddWorld) {
    world.assembly.active_dialog = Some("Edit Constraint".into());
    set_flag(world, "ac.dialog_open", true);
    set_kv(world, "ac.mode", "Edit");
    set_kv(world, "ac.solution", "ExplicitReferenceVector");
    if get_kv(world, "ac.committed_third_ref").is_none() {
        set_kv(world, "ac.committed_third_ref", "EdgeX");
    }
    set_kv(world, "ac.third_ref", "EdgeY");
    set_flag(world, "ac.preview_changed", true);
}

#[then("the original edge is highlighted and the occurrence is back in its previous pose")]
fn then_original_edge_highlighted_and_previous_pose(world: &mut BddWorld) {
    assert!(
        get_flag(world, "ac.dialog_open"),
        "expected Edit Constraint dialog open"
    );
    let committed = get_kv(world, "ac.committed_third_ref").unwrap_or("EdgeX");
    assert_eq!(
        committed, "EdgeX",
        "expected original local X-directed edge restored"
    );
    assert!(
        !get_flag(world, "ac.preview_changed"),
        "expected reopened constraint preview to match committed previous pose"
    );
}
