// SPDX-License-Identifier: GPL-2.0-only
//! The state of the joint that a scenario of `assembly/assembly-joint-dialog` starts with (#4378).

use super::{latest_joint, list_joints, open_edit_joint, steps_browser::assert_joint_entry};
use crate::{
    steps::assembly::helpers::{ensure_assembly_document, wait_for_widget_checked},
    world::BddWorld,
};
use cucumber::given;
use oblikovati_api::wire::{JointInfo, JointLimits};

#[given(
    regex = r#"^(?:Lock and Protect are unchecked for that joint|that joint is unsuppressed|the joint Visibility menu option is unchecked|its linear limit endpoints are initially unchecked|both Angular endpoints are unchecked|the joint has a minus 5 mm gap and visible connected components|the unsuppressed joint appears under its original occurrence with a minus 5 mm gap|the Rigid joint appears in the Relationships browser with a minus 5 mm gap|Suppress is checked in the joint context menu|Automatic Playing is checked in the joint editor)$"#
)]
fn given_state_of_joint(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    ensure_assembly_document(world);
    let text = step.value.as_str();
    if text.contains("minus 5 mm gap") {
        return assert_joint_entry(world, &format!("Rigid: {text}"));
    }
    if text.contains("Automatic Playing") {
        open_edit_joint(world);
        let _ = wait_for_widget_checked(world, "Automatic Playing", true);
        return;
    }
    if text.contains("Visibility") {
        return assert_no_glyph_mark(world);
    }
    if text.contains("Suppress is checked") {
        let joints = list_joints(world);
        assert!(
            joints.iter().any(|joint| joint.suppressed),
            "{text}: {joints:?}"
        );
        return;
    }
    let joint = latest_joint(world);
    assert!(has_state(&joint, text), "{text}: got {joint:?}");
}

/// The browser has this mark behind a joint that has its glyph in the view.
fn assert_no_glyph_mark(world: &BddWorld) {
    let nodes = world.query_widgets().expect("query accessible widgets");
    let marked = nodes.iter().any(|node| node.name.trim() == "[V]");
    assert!(!marked, "expected no joint with a visible glyph");
}

fn has_state(joint: &JointInfo, text: &str) -> bool {
    let limits = joint.limits.as_deref().cloned().unwrap_or_default();
    match text {
        _ if text.contains("Lock and Protect") => !joint.locked && !joint.protected,
        _ if text.contains("linear limit") => !(limits.has_linear_min || limits.has_linear_max),
        _ if text.contains("Angular endpoints") => !has_angular_limit(&limits),
        _ => !joint.suppressed,
    }
}

const fn has_angular_limit(limits: &JointLimits) -> bool {
    limits.has_angular_min || limits.has_angular_max
}
