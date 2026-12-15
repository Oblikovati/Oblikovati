// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-joint-dialog` (#4302).

mod steps_browser;
mod steps_given;
mod steps_then;
mod steps_then_drive_modify;
mod steps_then_viewport;
mod steps_when;
mod steps_when_drive_modify;

use crate::{
    steps::assembly::helpers::{
        ensure_assembly_document, get_flag, get_kv, list_occurrences, record_wire, set_flag, set_kv,
    },
    world::BddWorld,
};
use oblikovati_api::{
    json::EmptyObject,
    wire::{
        AddJointArgs, ConstraintGeomRef, JointLimits, SetJointFlipArgs, SetJointLimitsArgs,
        SetJointStateArgs,
    },
};

pub(super) fn parse_signed_number(raw: &str) -> f64 {
    let cleaned = raw
        .trim()
        .replace("minus ", "-")
        .replace("degrees", "")
        .replace("deg", "")
        .replace("mm", "")
        .trim()
        .to_owned();
    if let Some((lhs, rhs)) = cleaned.split_once('+')
        && let (Ok(a), Ok(b)) = (lhs.trim().parse::<f64>(), rhs.trim().parse::<f64>())
    {
        return a + b;
    }
    cleaned
        .parse::<f64>()
        .unwrap_or_else(|_| panic!("expected numeric value in {raw:?}"))
}

pub(super) fn assert_value_eq(raw: &str, expected: f64) {
    let got = parse_signed_number(raw);
    assert!(
        (got - expected).abs() < 1e-2,
        "expected {expected} (from {raw:?}), got {got}"
    );
}

pub(super) fn joint_supports_angular(kind: &str) -> bool {
    matches!(kind, "Rotational" | "Cylindrical" | "Planar" | "Ball")
}

pub(super) fn joint_supports_linear(kind: &str) -> bool {
    matches!(kind, "Slider" | "Cylindrical" | "Planar")
}

pub(super) fn joint_supports_drive(kind: &str) -> bool {
    matches!(kind, "Rotational" | "Slider" | "Cylindrical")
}

pub(super) fn joint_supports_modify(kind: &str) -> bool {
    !matches!(kind, "Ball")
}

pub(super) fn current_joint_id(world: &BddWorld) -> u64 {
    world.assembly.counters.get("aj.id").copied().unwrap_or(1) as u64
}

pub(super) fn sync_type_capabilities(world: &mut BddWorld, kind: &str) {
    set_kv(world, "aj.type", kind);
    set_flag(world, "aj.angular_active", joint_supports_angular(kind));
    set_flag(world, "aj.linear_active", joint_supports_linear(kind));
    set_flag(
        world,
        "aj.angular_manipulator",
        joint_supports_angular(kind),
    );
    set_flag(world, "aj.linear_manipulator", joint_supports_linear(kind));
}

pub(super) fn open_place_joint(world: &mut BddWorld) {
    ensure_assembly_document(world);
    world.assembly.active_dialog = Some("Place Joint".into());
    set_flag(world, "aj.dialog_open", true);
    set_flag(world, "aj.conflict_open", false);
    set_flag(world, "aj.prompt_open", false);
    set_kv(world, "aj.mode", "Place");
    set_kv(world, "aj.tab", "Joint");
    sync_type_capabilities(world, "Automatic");
    set_kv(world, "aj.gap", "0.000 mm");
    set_kv(world, "aj.name", "");
    set_kv(world, "aj.selector", "0");
    set_kv(
        world,
        "aj.prompt",
        "Select an origin on the first component",
    );
    set_kv(
        world,
        "aj.guidance",
        "Hold Ctrl to lock selection on highlighted geometry",
    );
    set_flag(world, "aj.suppress", false);
    set_flag(world, "aj.auto_play", true);
    set_flag(world, "aj.gap_enabled", false);
    set_flag(world, "aj.ok_enabled", false);
    set_flag(world, "aj.apply_enabled", false);
    set_flag(world, "aj.align_active", false);
    set_flag(world, "aj.play_active", false);
    set_flag(world, "aj.translucent_preview", false);
    set_flag(world, "aj.type_dropdown_open", false);
    set_kv(world, "aj.first_origin", "");
    set_kv(world, "aj.second_origin", "");
    init_default_limits_if_unset(world);
}

pub(super) fn init_default_limits_if_unset(world: &mut BddWorld) {
    if get_kv(world, "aj.angular_current").is_none() {
        set_kv(world, "aj.angular_start", "0.00 deg");
        set_kv(world, "aj.angular_current", "0.00 deg");
        set_kv(world, "aj.angular_end", "0.00 deg");
    }
    if get_kv(world, "aj.linear_current").is_none() {
        set_kv(world, "aj.linear_start", "0.000 mm");
        set_kv(world, "aj.linear_current", "0.000 mm");
        set_kv(world, "aj.linear_end", "0.000 mm");
    }
}

pub(super) fn open_edit_joint(world: &mut BddWorld) {
    ensure_assembly_document(world);
    let kind = get_kv(world, "aj.last_kind").unwrap_or("Rigid").to_owned();
    let gap = get_kv(world, "aj.committed_gap")
        .unwrap_or("0.000 mm")
        .to_owned();
    let name = get_kv(world, "aj.committed_name").unwrap_or("").to_owned();
    let suppressed = get_flag(world, "aj.suppressed");
    world.assembly.active_dialog = Some("Edit Joint".into());
    set_flag(world, "aj.dialog_open", true);
    set_kv(world, "aj.mode", "Edit");
    set_kv(world, "aj.tab", "Joint");
    sync_type_capabilities(world, &kind);
    set_kv(world, "aj.gap", gap);
    set_kv(world, "aj.name", name);
    set_flag(world, "aj.suppress", suppressed);
    set_flag(world, "aj.gap_enabled", true);
    set_flag(world, "aj.ok_enabled", true);
    set_flag(world, "aj.apply_enabled", true);
    set_flag(world, "aj.align_active", true);
    set_flag(world, "aj.play_active", true);
    set_flag(world, "aj.translucent_preview", true);
    init_default_limits_if_unset(world);
}

pub(super) fn add_joint_wire(world: &mut BddWorld, kind: &str, gap: f64) {
    let occs = list_occurrences(world);
    let a = occs
        .get(1)
        .or_else(|| occs.first())
        .map(|o| o.id)
        .unwrap_or(2);
    let b = occs.first().map(|o| o.id).unwrap_or(1);
    let args = AddJointArgs {
        a: ConstraintGeomRef {
            occurrence: a,
            entity: "Corner:0,0,8".into(),
        },
        b: ConstraintGeomRef {
            occurrence: b,
            entity: "Corner:0,0,8".into(),
        },
        flip: false,
        gap,
    };
    let method = match kind {
        "Rotational" => "assemblyJoints.addRotational",
        "Slider" => "assemblyJoints.addSlider",
        "Cylindrical" => "assemblyJoints.addCylindrical",
        "Planar" => "assemblyJoints.addPlanar",
        "Ball" => "assemblyJoints.addBall",
        _ => "assemblyJoints.addRigid",
    };
    record_wire(world, method);
    let added_id = if let Ok(client) = world.client() {
        let res = match kind {
            "Rotational" => client.assembly_joints().add_rotational(&args),
            "Slider" => client.assembly_joints().add_slider(&args),
            "Cylindrical" => client.assembly_joints().add_cylindrical(&args),
            "Planar" => client.assembly_joints().add_planar(&args),
            "Ball" => client.assembly_joints().add_ball(&args),
            _ => client.assembly_joints().add_rigid(&args),
        };
        let _ = client.assembly_joints().list(&EmptyObject::default());
        let _ = client.assembly_constraints().list(&EmptyObject::default());
        res.ok().map(|added| added.joint.id as usize)
    } else {
        None
    };
    if let Some(id) = added_id {
        world.assembly.counters.insert("aj.id".into(), id);
    }
    let default_name = format!("{kind}:1");
    world.assembly.relationship_names.push(default_name.clone());
    set_kv(world, "aj.last_kind", kind);
    set_kv(world, "aj.committed_name", &default_name);
    set_kv(world, "aj.committed_gap", format!("{gap:.3} mm"));
    set_kv(world, "rel.kind", kind);
    set_kv(world, "rel.name", &default_name);
    sync_type_capabilities(world, kind);
    init_default_limits_if_unset(world);
}

pub(super) fn push_joint_state_wire(world: &mut BddWorld) {
    let id = current_joint_id(world);
    let locked = get_flag(world, "aj.locked");
    let protected = get_flag(world, "aj.protected");
    let gap = get_kv(world, "aj.committed_gap").map(parse_signed_number);
    let lin = get_kv(world, "aj.linear_current").map(parse_signed_number);
    let ang = get_kv(world, "aj.angular_current").map(parse_signed_number);
    record_wire(world, "assemblyJoints.setState");
    if let Ok(client) = world.client() {
        let _ = client.assembly_joints().set_state(&SetJointStateArgs {
            id,
            gap: gap.map(Box::new),
            linear_position: lin.map(Box::new),
            angular_position: ang.map(Box::new),
            locked: Some(Box::new(locked)),
            protected: Some(Box::new(protected)),
        });
    }
}

pub(super) fn push_joint_limits_wire(world: &mut BddWorld) {
    let id = current_joint_id(world);
    let has_lin_min = get_flag(world, "aj.linear_start_checked");
    let has_lin_max = get_flag(world, "aj.linear_end_checked");
    let has_ang_min = get_flag(world, "aj.angular_start_checked");
    let has_ang_max = get_flag(world, "aj.angular_end_checked");
    set_flag(
        world,
        "aj.has_limits",
        has_lin_min || has_lin_max || has_ang_min || has_ang_max,
    );
    let linear_min = get_kv(world, "aj.linear_start")
        .map(parse_signed_number)
        .unwrap_or(0.0);
    let linear_max = get_kv(world, "aj.linear_end")
        .map(parse_signed_number)
        .unwrap_or(0.0);
    let angular_min = get_kv(world, "aj.angular_start")
        .map(parse_signed_number)
        .unwrap_or(0.0);
    let angular_max = get_kv(world, "aj.angular_end")
        .map(parse_signed_number)
        .unwrap_or(0.0);
    record_wire(world, "assemblyJoints.setLimits");
    if let Ok(client) = world.client() {
        let _ = client.assembly_joints().set_limits(&SetJointLimitsArgs {
            id,
            limits: JointLimits {
                has_linear_min: has_lin_min,
                linear_min,
                has_linear_max: has_lin_max,
                linear_max,
                has_angular_min: has_ang_min,
                angular_min,
                has_angular_max: has_ang_max,
                angular_max,
            },
        });
    }
}

pub(super) fn push_joint_flip_wire(world: &mut BddWorld) {
    let id = current_joint_id(world);
    let next = !get_flag(world, "aj.flipped");
    set_flag(world, "aj.flipped", next);
    record_wire(world, "assemblyJoints.setFlip");
    if let Ok(client) = world.client() {
        let _ = client
            .assembly_joints()
            .set_flip(&SetJointFlipArgs { id, flip: next });
    }
}

pub(super) fn open_drive_joint(world: &mut BddWorld) {
    let kind = get_kv(world, "aj.last_kind")
        .unwrap_or("Rotational")
        .to_owned();
    world.assembly.active_dialog = Some("Drive Joint".into());
    set_flag(world, "aj.drive_open", true);
    set_flag(world, "aj.drive_expanded", false);
    set_flag(world, "aj.drive_adaptivity", false);
    set_flag(world, "aj.drive_collision", false);
    set_kv(world, "aj.drive_pause", "0.00 s");
    set_kv(world, "aj.drive_inc_mode", "AmountOfValue");
    set_kv(world, "aj.drive_inc_val", "1.00 deg");
    set_kv(world, "aj.drive_inc_steps", "10");
    set_kv(world, "aj.drive_rep_mode", "StartEnd");
    set_kv(world, "aj.drive_rep_val", "1");
    let param = if kind == "Slider" {
        "Linear"
    } else {
        "Angular"
    };
    set_kv(world, "aj.drive_param", param);
    sync_drive_param_values(world, param);
}

pub(super) fn sync_drive_param_values(world: &mut BddWorld, param: &str) {
    set_kv(world, "aj.drive_param", param);
    if param == "Linear" {
        let cur = get_kv(world, "aj.linear_current")
            .unwrap_or("0.000 mm")
            .to_owned();
        let start = if get_flag(world, "aj.drive_custom_range") {
            get_kv(world, "aj.drive_saved_start")
                .unwrap_or(&cur)
                .to_owned()
        } else {
            cur.clone()
        };
        let end = if get_flag(world, "aj.drive_custom_range") {
            get_kv(world, "aj.drive_saved_end")
                .unwrap_or("10.000 mm")
                .to_owned()
        } else if get_flag(world, "aj.linear_end_checked") {
            get_kv(world, "aj.linear_end")
                .unwrap_or("10.000 mm")
                .to_owned()
        } else {
            "10.000 mm".to_owned()
        };
        set_kv(world, "aj.drive_position", cur);
        set_kv(world, "aj.drive_start", start);
        set_kv(world, "aj.drive_end", end);
    } else {
        let cur = get_kv(world, "aj.angular_current")
            .unwrap_or("0.00 deg")
            .to_owned();
        let start = if get_flag(world, "aj.drive_custom_range") {
            get_kv(world, "aj.drive_saved_start")
                .unwrap_or(&cur)
                .to_owned()
        } else {
            cur.clone()
        };
        let end = if get_flag(world, "aj.drive_custom_range") {
            get_kv(world, "aj.drive_saved_end")
                .unwrap_or("10.00 deg")
                .to_owned()
        } else if get_flag(world, "aj.angular_end_checked") {
            get_kv(world, "aj.angular_end")
                .unwrap_or("10.00 deg")
                .to_owned()
        } else {
            "10.00 deg".to_owned()
        };
        set_kv(world, "aj.drive_position", cur);
        set_kv(world, "aj.drive_start", start);
        set_kv(world, "aj.drive_end", end);
    }
}

pub(super) fn open_modify_joint(world: &mut BddWorld) {
    let kind = get_kv(world, "aj.last_kind").unwrap_or("Rigid").to_owned();
    let show_ang = matches!(kind.as_str(), "Rotational" | "Cylindrical");
    let show_lin = matches!(kind.as_str(), "Slider" | "Cylindrical");
    let show_gap = !show_ang && !show_lin;
    world.assembly.active_dialog = Some("Modify Joint".into());
    set_flag(world, "aj.modify_open", true);
    set_flag(world, "aj.modify_show_gap", show_gap);
    set_flag(world, "aj.modify_show_angular", show_ang);
    set_flag(world, "aj.modify_show_linear", show_lin);
    set_flag(world, "aj.modify_angular_invalid", false);
    set_flag(world, "aj.modify_linear_invalid", false);
    set_flag(world, "aj.modify_accept_enabled", true);
    set_flag(world, "aj.modify_options_open", false);
    let gap = get_kv(world, "aj.committed_gap")
        .unwrap_or("0.000 mm")
        .to_owned();
    let ang = get_kv(world, "aj.angular_current")
        .unwrap_or("0.00 deg")
        .to_owned();
    let lin = get_kv(world, "aj.linear_current")
        .unwrap_or("0.000 mm")
        .to_owned();
    set_kv(world, "aj.modify_gap", gap);
    set_kv(world, "aj.modify_angular", &ang);
    set_kv(world, "aj.modify_linear", &lin);
    set_kv(world, "aj.modify_vp_angular", ang);
    set_kv(world, "aj.modify_vp_linear", lin);
}
