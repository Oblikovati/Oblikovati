// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `features/assembly/assembly-joint-dialog` (#4302).

mod a11y_cache;
mod steps_browser;
mod steps_given;
mod steps_then;
mod steps_then_drive_modify;
mod steps_then_viewport;
mod steps_when;
mod steps_when_drive_modify;
mod steps_when_extra;

use a11y_cache::{
    assert_all_absent_cached as assert_all_widgets_absent, invalidate as invalidate_a11y_cache,
    wait_for_all_cached as wait_for_all_widgets, wait_for_one_cached as wait_for_widget_cached,
};

use crate::{
    steps::assembly::helpers::{
        ensure_assembly_document, list_occurrences, record_wire, wait_for_widget,
    },
    world::BddWorld,
};
use oblikovati_api::{
    json::EmptyObject,
    wire::{
        AddJointArgs, ConstraintGeomRef, DriveJointArgs, DriveResult, DriveSettingsDTO, JointInfo,
        JointLimits, SetJointFlipArgs, SetJointLimitsArgs, SetJointStateArgs,
    },
};

pub(super) fn list_joints(world: &BddWorld) -> Vec<JointInfo> {
    world
        .client()
        .expect("wire client")
        .assembly_joints()
        .list(&EmptyObject::default())
        .expect("assemblyJoints.list should succeed")
        .joints
        .unwrap_or_default()
}

pub(super) fn latest_joint(world: &BddWorld) -> JointInfo {
    list_joints(world)
        .pop()
        .expect("expected at least one assembly joint via wire API")
}

pub(super) fn latest_joint_name(world: &BddWorld) -> String {
    if let Ok(nodes) = world.query_widgets() {
        for prefix in [
            "Capture Cylindrical",
            "Slider:1",
            "Cylindrical:1",
            "Planar:1",
            "Ball:1",
            "Rotational:1",
            "Rigid:1",
        ] {
            let needle = prefix.to_ascii_lowercase();
            if nodes
                .iter()
                .any(|n| n.name.to_ascii_lowercase().contains(&needle))
            {
                return prefix.to_owned();
            }
        }
    }
    if let Some(j) = list_joints(world).pop() {
        return j.name;
    }
    world
        .assembly
        .relationship_names
        .last()
        .cloned()
        .unwrap_or_else(|| ":1".to_owned())
}

pub(super) fn fast_click(world: &mut BddWorld, query: &str) {
    let node = wait_for_widget_cached(world, query);
    let center = node
        .center()
        .unwrap_or_else(|| panic!("accessible widget {query:?} has no bounds"));
    invalidate_a11y_cache();
    world
        .click_at(center)
        .unwrap_or_else(|e| panic!("click {query:?}: {e}"));
}

pub(super) fn fast_right_click(world: &mut BddWorld, query: &str) {
    let node = wait_for_widget_cached(world, query);
    let center = node
        .center()
        .unwrap_or_else(|| panic!("accessible widget {query:?} has no bounds"));
    invalidate_a11y_cache();
    world
        .right_click_at(center)
        .unwrap_or_else(|e| panic!("right-click {query:?}: {e}"));
}

pub(crate) fn type_into_center(world: &mut BddWorld, center: [i16; 2], field: &str, text: &str) {
    invalidate_a11y_cache();
    world
        .click_at(center)
        .unwrap_or_else(|e| panic!("click {field:?}: {e}"));
    let ctrl = crate::named_key_keysym("ctrl").expect("ctrl keysym");
    let key_a = crate::named_key_keysym("a").expect("a keysym");
    world
        .key_combo(&[ctrl], key_a)
        .expect("select all in field");
    world.tap_key("BackSpace").expect("clear field text");
    world
        .type_text(text)
        .unwrap_or_else(|e| panic!("type {text:?} into {field:?}: {e}"));
}

pub(crate) fn replace_field_text(world: &mut BddWorld, field: &str, text: &str) {
    let center = wait_for_widget_cached(world, field)
        .center()
        .unwrap_or_else(|| panic!("accessible widget {field:?} has no bounds"));
    type_into_center(world, center, field, text);
}

pub(super) fn collapse_assembly_origin(world: &mut BddWorld) {
    if let Ok(nodes) = world.query_widgets()
        && crate::a11y::find_widget_by_name(&nodes, "XY Plane").is_some()
        && let Some(pt) = nodes
            .iter()
            .find(|n| n.name == "Origin" && n.role.contains("tree"))
            .and_then(|n| n.center())
    {
        world.click_at(pt).expect("collapse assembly Origin");
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

pub(crate) fn expand_assembly_browser(world: &mut BddWorld) {
    let root = world
        .shell
        .active_document_name
        .clone()
        .unwrap_or_else(|| ".oad".into());
    fast_right_click(world, &root);
    fast_click(world, "Expand All Children");
}

pub(crate) fn ensure_relationships_visible_in_browser(world: &mut BddWorld, expected: &str) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(500);
    while std::time::Instant::now() < deadline {
        if world.find_widget(expected).is_ok() {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(40));
    }
    fast_click(world, "Constrain");
    wait_for_widget(world, "Place Constraint");
    fast_click(world, "Cancel");
    wait_for_widget(world, expected);
}

pub(super) fn right_click_latest_joint(world: &mut BddWorld) {
    let nodes = a11y_cache::query_cached(world);
    for prefix in [
        "Capture Cylindrical",
        "Slider:1",
        "Cylindrical:1",
        "Planar:1",
        "Ball:1",
        "Rotational:1",
        "Rigid:1",
    ] {
        let needle = prefix.to_ascii_lowercase();
        if let Some(pt) = nodes
            .iter()
            .find(|n| n.name.to_ascii_lowercase().contains(&needle))
            .and_then(|n| n.center())
        {
            invalidate_a11y_cache();
            world.right_click_at(pt).expect("right-click joint");
            return;
        }
    }
    let name = latest_joint_name(world);
    fast_right_click(world, &name);
}

pub(crate) fn create_joint_gui(
    world: &mut BddWorld,
    kind: &str,
    gap: Option<f64>,
    custom_name: Option<&str>,
) -> String {
    ensure_assembly_document(world);
    let occs = list_occurrences(world);
    let first = occs.get(1).or_else(|| occs.first()).expect("movable occ");
    let second = occs.first().expect("grounded occ");
    expand_assembly_browser(world);
    open_place_joint(world);
    if !kind.eq_ignore_ascii_case("Automatic") {
        steps_when::select_joint_type_gui(world, kind);
    }
    let p1 = format!("YZ Plane ({})", first.name);
    let p2 = format!("YZ Plane ({})", second.name);
    let planes = wait_for_all_widgets(world, &["Place Joint", &p1, &p2]);
    world
        .click_at(planes[1].center().expect("first plane center"))
        .expect("click first plane");
    std::thread::sleep(std::time::Duration::from_millis(60));
    world
        .click_at(planes[2].center().expect("second plane center"))
        .expect("click second plane");
    let ok_node = wait_for_ok_enabled(world);
    if let Some(g) = gap {
        replace_field_text(world, "Gap", &format!("{g} mm"));
    }
    if let Some(name) = custom_name {
        replace_field_text(world, "Name", name);
    }
    if gap.is_none() && custom_name.is_none() {
        world
            .click_at(ok_node.center().expect("OK center"))
            .expect("click OK");
    } else {
        fast_click(world, "OK");
    }
    world.assembly.active_dialog = None;
    let label = custom_name
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| format!("{kind}:1"));
    ensure_relationships_visible_in_browser(world, &label);
    world.assembly.relationship_names.push(label.clone());
    label
}

pub(super) fn wait_for_ok_enabled(world: &BddWorld) -> crate::a11y::A11yNode {
    if let Some(nodes) = a11y_cache::fresh_snapshot(world)
        && let Some(node) = crate::a11y::find_widget_by_name(&nodes, "OK")
        && node.enabled
    {
        return node.clone();
    }
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    loop {
        if let Ok(nodes) = world.query_widgets()
            && let Some(node) = crate::a11y::find_widget_by_name(&nodes, "OK")
            && node.enabled
        {
            let out = node.clone();
            a11y_cache::store(world, nodes);
            return out;
        }
        assert!(
            std::time::Instant::now() < deadline,
            "expected OK enabled in Place/Edit Joint"
        );
        std::thread::sleep(std::time::Duration::from_millis(40));
    }
}

pub(crate) fn create_constraint_gui(
    world: &mut BddWorld,
    tab: Option<&str>,
    kind_btn: &str,
    solution_btn: Option<&str>,
    refs: &[&str],
    value_field: Option<(&str, &str)>,
    expected_prefix: &str,
) -> String {
    ensure_assembly_document(world);
    expand_assembly_browser(world);
    fast_click(world, "Constrain");
    wait_for_widget(world, "Place Constraint");
    if let Some(t) = tab {
        fast_click(world, t);
    }
    fast_click(world, kind_btn);
    if let Some(sol) = solution_btn {
        fast_click(world, sol);
    }
    for r in refs {
        fast_click(world, r);
    }
    if let Some((field, val)) = value_field {
        replace_field_text(world, field, val);
    }
    fast_click(world, "OK");
    world.assembly.active_dialog = None;
    wait_for_widget(world, expected_prefix);
    world
        .assembly
        .relationship_names
        .push(expected_prefix.to_owned());
    expected_prefix.to_owned()
}

pub(super) fn open_place_joint(world: &mut BddWorld) {
    ensure_assembly_document(world);
    fast_click(world, "Joint");
    world.assembly.active_dialog = Some("Place Joint".into());
}

fn click_widgets_spaced(world: &mut BddWorld, nodes: &[crate::a11y::A11yNode]) {
    invalidate_a11y_cache();
    for node in nodes {
        world
            .click_at(node.center().expect("origin widget center"))
            .expect("click origin widget");
        std::thread::sleep(std::time::Duration::from_millis(60));
    }
}

pub(super) fn ensure_edit_joint_origins(world: &mut BddWorld) -> Option<crate::a11y::A11yNode> {
    let ok = wait_for_widget_cached(world, "OK");
    if ok.enabled {
        return Some(ok);
    }
    let occs = list_occurrences(world);
    if occs.len() < 2 {
        return None;
    }
    let (p2, p1) = (
        format!("YZ Plane ({})", occs[1].name),
        format!("YZ Plane ({})", occs[0].name),
    );
    let all = a11y_cache::query_cached(world);
    invalidate_a11y_cache();
    if crate::a11y::find_widget_by_name(&all, "Origin 1").is_none()
        && let Some(pt) = all
            .iter()
            .rev()
            .find(|n| n.name.eq_ignore_ascii_case("Joint"))
            .and_then(|n| n.center())
    {
        world.click_at(pt).expect("click Joint tab in Edit Joint");
        std::thread::sleep(std::time::Duration::from_millis(60));
    }
    if crate::a11y::find_widget_by_name(&all, &p2).is_none() {
        let root = world
            .shell
            .active_document_name
            .clone()
            .unwrap_or_else(|| ".oad".into());
        if let Some(pt) = crate::a11y::find_widget_by_name(&all, &root).and_then(|n| n.center()) {
            world.right_click_at(pt).expect("right-click root");
            fast_click(world, "Expand All Children");
        } else {
            expand_assembly_browser(world);
        }
    }
    let found = wait_for_all_widgets(world, &["Origin 1", &p2, "Origin 2", &p1]);
    if found[1].center().is_some_and(|[_, y]| y > 880) {
        collapse_assembly_origin(world);
        let refreshed = wait_for_all_widgets(world, &["Origin 1", &p2, "Origin 2", &p1]);
        click_widgets_spaced(world, &refreshed);
    } else {
        click_widgets_spaced(world, &found);
    }
    None
}

pub(super) fn open_edit_joint(world: &mut BddWorld) {
    ensure_assembly_document(world);
    right_click_latest_joint(world);
    fast_click(world, "Edit");
    world.assembly.active_dialog = Some("Edit Joint".into());
}

pub(super) fn open_drive_joint(world: &mut BddWorld) {
    ensure_assembly_document(world);
    right_click_latest_joint(world);
    fast_click(world, "Drive");
    world.assembly.active_dialog = Some("Drive Joint".into());
}

pub(super) fn open_modify_joint(world: &mut BddWorld) {
    ensure_assembly_document(world);
    right_click_latest_joint(world);
    fast_click(world, "Modify");
    world.assembly.active_dialog = Some("Modify Joint".into());
}

fn build_joint_args(world: &BddWorld, gap: f64) -> AddJointArgs {
    let occs = list_occurrences(world);
    let b = occs.first().expect("first occurrence").id;
    let a = occs.get(1).map_or(b, |o| o.id);
    AddJointArgs {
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
    }
}

pub(super) fn add_joint_wire(world: &mut BddWorld, kind: &str, gap: f64) -> JointInfo {
    let args = build_joint_args(world, gap);
    let method = match kind {
        "Rotational" => "assemblyJoints.addRotational",
        "Slider" => "assemblyJoints.addSlider",
        "Cylindrical" => "assemblyJoints.addCylindrical",
        "Planar" => "assemblyJoints.addPlanar",
        "Ball" => "assemblyJoints.addBall",
        _ => "assemblyJoints.addRigid",
    };
    record_wire(world, method);
    let client = world.client().expect("wire client");
    let joints = client.assembly_joints();
    let res = match kind {
        "Rotational" => joints.add_rotational(&args),
        "Slider" => joints.add_slider(&args),
        "Cylindrical" => joints.add_cylindrical(&args),
        "Planar" => joints.add_planar(&args),
        "Ball" => joints.add_ball(&args),
        _ => joints.add_rigid(&args),
    }
    .unwrap_or_else(|e| panic!("{method} failed: {e}"));
    world
        .assembly
        .relationship_names
        .push(res.joint.name.clone());
    res.joint
}

pub(super) fn update_joint_state_wire(world: &mut BddWorld, args: SetJointStateArgs) -> JointInfo {
    record_wire(world, "assemblyJoints.setState");
    world
        .client()
        .expect("wire client")
        .assembly_joints()
        .set_state(&args)
        .expect("assemblyJoints.setState should succeed")
        .joint
}

pub(super) fn update_joint_limits_wire(world: &mut BddWorld, limits: JointLimits) -> JointInfo {
    let id = latest_joint(world).id;
    record_wire(world, "assemblyJoints.setLimits");
    world
        .client()
        .expect("wire client")
        .assembly_joints()
        .set_limits(&SetJointLimitsArgs { id, limits })
        .expect("assemblyJoints.setLimits should succeed")
        .joint
}

pub(super) fn toggle_joint_flip_wire(world: &mut BddWorld) -> JointInfo {
    let joint = latest_joint(world);
    record_wire(world, "assemblyJoints.setFlip");
    world
        .client()
        .expect("wire client")
        .assembly_joints()
        .set_flip(&SetJointFlipArgs {
            id: joint.id,
            flip: !joint.flip,
        })
        .expect("assemblyJoints.setFlip should succeed")
        .joint
}

pub(super) fn preview_joint_drive_wire(
    world: &mut BddWorld,
    variable: &str,
    start: f64,
    end: f64,
    step: f64,
) -> DriveResult {
    let id = latest_joint(world).id;
    record_wire(world, "assemblyDrive.preview");
    world
        .client()
        .expect("wire client")
        .assembly_drive()
        .preview(&DriveJointArgs {
            joint: id,
            settings: DriveSettingsDTO {
                variable: variable.into(),
                start,
                end,
                step,
                repetition_count: 1,
                repetition_start_end_start: false,
                collision_detection: false,
            },
        })
        .expect("assemblyDrive.preview should succeed")
}
