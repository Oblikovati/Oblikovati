// SPDX-License-Identifier: GPL-2.0-only
//! Cucumber step module and shared-step delegation hooks for `assembly/assembly-constraint-set`.
mod setup;
mod steps_given;
mod steps_then;
mod steps_when;

use super::*;
use setup::{ac_state, dialog_snap, stage_rigid_separated_files};

pub(super) fn is_constraint_set_feature(world: &ApplicationWorld) -> bool {
    world.scenario_feature_path.as_ref().is_some_and(|p| {
        p.ends_with("features/assembly/assembly-constraint-set/assembly-constraint-set.feature")
    })
}

pub(super) fn handle_staged_rigid_separated(world: &mut ApplicationWorld) -> bool {
    if !is_constraint_set_feature(world) {
        return false;
    }
    stage_rigid_separated_files(world);
    true
}

pub(super) fn handle_window_closed(world: &mut ApplicationWorld) -> bool {
    if !is_constraint_set_feature(world) {
        return false;
    }
    let ac = ac_state(world);
    assert!(ac.dialog.is_none(), "expected Place Constraint closed");
    assert!(ac.conflict.is_none(), "expected no solver conflict dialog");
    true
}

pub(super) fn handle_ok_apply_enabled(world: &mut ApplicationWorld) -> bool {
    if !is_constraint_set_feature(world) {
        return false;
    }
    let d = dialog_snap(world);
    assert!(d.ok_enabled, "expected OK enabled");
    assert!(d.apply_enabled, "expected Apply enabled");
    true
}

pub(super) fn handle_given_set_first_flush_5mm(world: &mut ApplicationWorld) -> bool {
    if !is_constraint_set_feature(world) {
        return false;
    }
    setup::set_first_flush_to_5mm(world);
    true
}
