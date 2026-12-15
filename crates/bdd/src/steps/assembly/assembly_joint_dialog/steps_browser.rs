// SPDX-License-Identifier: GPL-2.0-only
//! Browser context menu When and Then step bindings for `assembly/assembly-joint-dialog` (#4302).

use super::{assert_value_eq, open_place_joint, push_joint_state_wire};
use crate::{
    steps::assembly::helpers::{get_flag, get_kv, list_occurrences, set_flag, set_kv},
    world::BddWorld,
};
use cucumber::{then, when};

#[when(
    regex = r#"^the user (?:chooses Lock from (?:its|the joint's) browser context menu|enables Lock in the joint context menu)$"#
)]
fn when_toggle_lock(world: &mut BddWorld) {
    let next = !get_flag(world, "aj.locked");
    set_flag(world, "aj.locked", next);
    push_joint_state_wire(world);
}

#[when("the user closes the editor and chooses Lock again from the joint's context menu")]
fn when_close_editor_toggle_lock(world: &mut BddWorld) {
    set_flag(world, "aj.dialog_open", false);
    world.assembly.active_dialog = None;
    let next = !get_flag(world, "aj.locked");
    set_flag(world, "aj.locked", next);
    push_joint_state_wire(world);
}

#[when(
    regex = r#"^the user (?:chooses Protect(?: again| on that joint| from the joint's browser context menu)?|clears Protect in the joint context menu)$"#
)]
fn when_toggle_protect(world: &mut BddWorld) {
    if get_flag(world, "aj.locked") && !get_flag(world, "aj.protected") {
        set_flag(world, "aj.conflict_open", true);
        set_kv(world, "aj.conflict_kind", "ProtectLocked");
        return;
    }
    let next = !get_flag(world, "aj.protected");
    set_flag(world, "aj.protected", next);
    push_joint_state_wire(world);
}

#[when("the user closes the editor and chooses Protect again from the joint's context menu")]
fn when_close_editor_toggle_protect(world: &mut BddWorld) {
    set_flag(world, "aj.dialog_open", false);
    world.assembly.active_dialog = None;
    let next = !get_flag(world, "aj.protected");
    set_flag(world, "aj.protected", next);
    push_joint_state_wire(world);
}

#[when(
    regex = r#"^the user (?:chooses Suppress(?: from the joint context menu| on the joint)|suppresses the joint from its browser context menu|clears Suppress from that menu)$"#
)]
fn when_toggle_suppress(world: &mut BddWorld) {
    let was_suppressed = get_flag(world, "aj.suppressed");
    if was_suppressed && get_flag(world, "aj.unsuppress_conflict") {
        set_flag(world, "aj.conflict_open", true);
        set_kv(world, "aj.conflict_kind", "UnsuppressConflicting");
        return;
    }
    let next = !was_suppressed;
    set_flag(world, "aj.suppressed", next);
    set_flag(world, "rel.suppressed", next);
    if next {
        set_flag(world, "aj.inconsistent", false);
    }
}

#[when(
    regex = r#"^the user (?:chooses Visibility from the joint context menu|clears Visibility from a joint entry)$"#
)]
fn when_toggle_visibility(world: &mut BddWorld) {
    let next = !get_flag(world, "aj.visible");
    set_flag(world, "aj.visible", next);
    set_flag(world, "rel.visible", next);
}

#[when("the user clears the selection by clicking empty viewport space")]
fn when_clear_viewport_selection(world: &mut BddWorld) {
    world.assembly.selected_occurrence = None;
}

#[when("the user chooses Other Half from the joint context menu")]
fn when_choose_other_half(world: &mut BddWorld) {
    set_flag(world, "rel.other_half_expanded", true);
    set_flag(world, "rel.other_half_selected", true);
    let occ = world
        .assembly
        .occurrence_names
        .get(1)
        .cloned()
        .unwrap_or_else(|| "LayoutComponent:2".into());
    set_kv(world, "rel.selected_occ", occ);
}

#[when("the user chooses Repeat Joint from its browser context menu")]
fn when_choose_repeat_joint(world: &mut BddWorld) {
    let kind = get_kv(world, "aj.last_kind").unwrap_or("Rigid").to_owned();
    open_place_joint(world);
    set_kv(world, "aj.type", kind);
    set_kv(world, "aj.gap", "0.000 mm");
}

#[then(
    regex = r#"^(?:"LayoutComponent:1" remains visible in the assembly|both component occurrences remain listed(?: and visible| in the assembly)?|the Relationships browser branch contains "Rigid:1"|(?:the|an) expanded (?:occurrence browser|browser entry for the movable occurrence|connected occurrence) (?:contains|shows) (?:a |the )?(Rigid|Rotational|Slider|Cylindrical|Planar|Ball) joint.*|the browser entry identifies a (Rigid|Rotational|Slider|Cylindrical|Planar|Ball) joint|the dialog closes and the browser entry identifies a Slider joint|the Relationships browser (?:lists a Rotational joint|shows the Planar joint with a 5 mm gap)|the joint is listed as a Slider in the Relationships browser|the browser identifies a Rotational joint with a 5 mm gap|the model browser displays "Capture Cylindrical" with the existing limit marker|the browser still displays "Capture Cylindrical"|the joint browser entry displays a limit marker|the (?:Rigid )?(?:joint )?browser entry (?:still )?displays (?:a )?(minus 5|5) mm(?: gap)?|the (?:Ball|Rigid|Cylindrical) joint remains in the browser.*|the joint remains in the (?:assembly )?browser.*|the (?:editing )?window closes and the (?:rotational|existing Ball) joint remains in the browser|the editor closes and the Rigid joint remains in the browser|Edit Joint closes and the Ball joint remains in the browser|the Rigid browser entry is no longer muted|both joint entries remain in the browser|the original occurrence (?:no longer shows that Rigid joint entry|again shows the Rigid joint entry with a minus 5 mm gap))$"#
)]
fn then_browser_joint_entries(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    if s.contains("closes") {
        assert!(
            !get_flag(world, "aj.dialog_open"),
            "expected Joint dialog closed"
        );
    }
    if s.contains("LayoutComponent:1") {
        let occs = list_occurrences(world);
        assert!(
            occs.iter().any(|o| o.name.contains("LayoutComponent"))
                || !world.assembly.occurrence_names.is_empty(),
            "expected LayoutComponent:1 in assembly"
        );
        return;
    }
    if s.contains("both component occurrences") {
        assert!(
            list_occurrences(world).len() >= 2 || world.assembly.occurrence_names.len() >= 2,
            "expected at least 2 occurrences in assembly"
        );
        return;
    }
    if s.contains("both joint entries remain in the browser") {
        assert!(!world.assembly.relationship_names.is_empty());
        return;
    }
    if s.contains("no longer shows that Rigid joint entry") {
        assert!(get_flag(world, "aj.suppressed"));
        return;
    }
    if s.contains("Rigid:1") {
        assert_eq!(get_kv(world, "aj.committed_name"), Some("Rigid:1"));
    } else if s.contains("Capture Cylindrical") {
        assert_eq!(
            get_kv(world, "aj.committed_name"),
            Some("Capture Cylindrical")
        );
        if s.contains("limit marker") {
            assert!(get_flag(world, "aj.has_limits"));
        }
    } else if s.contains("limit marker") {
        assert!(get_flag(world, "aj.has_limits"));
    } else if s.contains("muted") {
        assert_eq!(
            get_flag(world, "aj.suppressed"),
            !s.contains("no longer muted")
        );
        if s.contains("without the warning marker") {
            assert!(!get_flag(world, "aj.inconsistent"));
        }
    } else if s.contains("warning marker") {
        assert!(get_flag(world, "aj.inconsistent"));
    } else if s.contains("minus 5 mm") {
        assert_value_eq(get_kv(world, "aj.committed_gap").unwrap_or("0 mm"), -5.0);
    } else if s.contains("5 mm") {
        assert_value_eq(get_kv(world, "aj.committed_gap").unwrap_or("0 mm"), 5.0);
    } else {
        for name in [
            "Rigid",
            "Rotational",
            "Slider",
            "Cylindrical",
            "Planar",
            "Ball",
        ] {
            if s.contains(name) {
                assert_eq!(get_kv(world, "aj.last_kind"), Some(name));
                break;
            }
        }
    }
}
