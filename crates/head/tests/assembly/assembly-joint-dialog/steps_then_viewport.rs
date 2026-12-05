// SPDX-License-Identifier: GPL-2.0-only
//! Real viewport, preview, manipulator, and annotation assertions for `assembly/assembly-joint-dialog`.
use super::super::*;
use super::setup::{
    ac_state, aj_state, assert_value_eq, dialog_snap, last_joint, modify_snap, occurrence_names,
};
use cucumber::then;

fn movable_name(world: &mut ApplicationWorld) -> String {
    let (_, movable) = occurrence_names(world);
    movable
}

fn assert_committed_movable_transform(world: &mut ApplicationWorld) {
    let doc = world.state().document.expect("expected active assembly");
    let movable = movable_name(world);
    assert!(
        world
            .app()
            .owner
            .assembly_occurrence_transform(doc, &movable)
            .is_some(),
        "expected committed transform for {movable}"
    );
}

#[then(
    regex = r#"^(?:the software (?:shows|displays|previews|retains) .*|a (?:changed|different translucent|translucent)(?: translucent)? (?:component )?(?:preview|pose).*|the translucent preview changes to a different pose|the preview (?:returns to the previous pose|disappears and the components? return.*)|an angular (?:joint )?manipulator (?:is visible at the joint origin|appears in the viewport)|the viewport (?:shows (?:a linear joint manipulator|angular and axial joint manipulators|a 10 mm limit annotation|a 4 mm linear annotation while editing Linear|a 30 degree angular annotation while editing Angular|a changed component preview and OK is enabled)|displays (?:a 5 mm limit annotation|the corresponding angular limit annotation while each value is edited|a [234] mm annotation(?: at the joint)?|a 6 mm linear annotation|a translucent component preview in a changed position)|dimension preview displays 10 mm)|an angle annotation and arc appear near the joint origin|the joint preview shows an angular ring and a linear arrow|the field displays (?:10 mm|45 degrees) and the viewport shows a (?:10 mm|45 degree) annotation|the viewport (?:angular )?annotation remains at (?:0 degrees|minus 15 degrees)|the (?:solid (?:arrangement changes to the solved position|retains the driven pose and angular Current displays minus 60 degrees|returns to its pre-Drive pose)|component (?:arrangement reflects the accepted joint|returns to its (?:original visible pose|earlier visible position|position before Drive|pre-Drive position and Lock remains checked))|movable (?:occurrence (?:returns to its original position|moves into the connected pose)|solid (?:returns to its (?:previous|pre-Drive) pose|visibly rotates and no solve conflict is shown))|ungrounded (?:component (?:changes its visible position|visibly shifts)|solid (?:visibly rotates|retains its rotated pose))|original visible (?:component )?arrangement returns(?: and the browser retains the minus 5 mm joint entry)?|accepted component remains in its new pose|solids return to their arrangement before the preview))$"#
)]
fn then_viewport_preview_and_annotations(
    world: &mut ApplicationWorld,
    step: &cucumber::gherkin::Step,
) {
    let s = step.value.as_str();
    if super::super::assembly_in_place_component::handle_joint_catchall(world, s)
        || super::super::common_relationship_edit::handle_joint_preview_catchall(world, s)
    {
        return;
    }
    let aj = aj_state(world);
    if s.contains("angular manipulator") || s.contains("angular joint manipulator") {
        assert!(dialog_snap(world).angular_manipulator_visible);
    } else if s.contains("linear joint manipulator") {
        assert!(dialog_snap(world).linear_manipulator_visible);
    } else if s.contains("angular and axial joint manipulators")
        || s.contains("angular ring and a linear arrow")
        || s.contains("angular and linear manipulators")
    {
        let d = dialog_snap(world);
        assert!(d.angular_manipulator_visible && d.linear_manipulator_visible);
        if s.contains("translucent") {
            assert!(d.translucent_preview);
        }
    } else if s.contains("angle annotation and arc appear") {
        let d = dialog_snap(world);
        assert!(d.angular_manipulator_visible);
        assert!(
            d.viewport_angle_annotation.is_some() || !d.angular_current_text.is_empty(),
            "expected angular annotation near joint origin"
        );
    } else if s.contains("annotation remains at 0 degrees") {
        assert_eq!(
            modify_snap(world).viewport_angular_annotation.as_deref(),
            Some("0.00 deg")
        );
    } else if s.contains("annotation remains at minus 15 degrees") {
        assert_eq!(
            modify_snap(world).viewport_angular_annotation.as_deref(),
            Some("-15.00 deg")
        );
    } else if s.contains("dimension preview displays 10 mm") {
        assert_eq!(
            modify_snap(world).viewport_linear_annotation.as_deref(),
            Some("10.000 mm")
        );
    } else if s.contains("45 degrees") && s.contains("45 degree annotation") {
        let d = dialog_snap(world);
        assert_value_eq(&d.angular_current_text, 45.0);
        let ann = d
            .viewport_angle_annotation
            .as_deref()
            .expect("expected 45 degree viewport annotation");
        assert_value_eq(ann, 45.0);
    } else if s.contains("10 mm") && s.contains("10 mm annotation") {
        let d = dialog_snap(world);
        assert_value_eq(&d.linear_current_text, 10.0);
        let ann = d
            .viewport_linear_annotation
            .as_deref()
            .expect("expected 10 mm viewport annotation");
        assert_value_eq(ann, 10.0);
    } else if s.contains("corresponding angular limit annotation") {
        assert!(
            dialog_snap(world).viewport_angle_annotation.is_some(),
            "expected angular limit annotation in viewport"
        );
    } else if s.contains("30 degree angular annotation") {
        let ann = if let Some(d) = aj.dialog.as_ref() {
            d.viewport_angle_annotation.clone()
        } else {
            modify_snap(world).viewport_angular_annotation
        }
        .expect("expected 30 deg viewport annotation");
        assert_value_eq(&ann, 30.0);
    } else if let Some(expected_mm) = linear_annotation_mm(s) {
        let ann = if let Some(d) = aj.dialog.as_ref() {
            d.viewport_linear_annotation.clone()
        } else {
            modify_snap(world).viewport_linear_annotation
        }
        .unwrap_or_else(|| panic!("expected {expected_mm} mm viewport annotation for {s:?}"));
        assert_value_eq(&ann, expected_mm);
    } else if s.contains("solid retains the driven pose") {
        assert_value_eq(&dialog_snap(world).angular_current_text, -60.0);
    } else if s.contains("Lock remains checked") {
        assert!(aj.drive.is_none(), "expected Drive closed");
        assert!(last_joint(world).locked, "expected Lock remains checked");
        assert_committed_movable_transform(world);
    } else if s.contains("minus 5 mm joint entry") {
        assert!(aj.dialog.is_none(), "expected Edit Joint closed");
        let joint = last_joint(world);
        assert!(
            (joint.offset + 5.0).abs() < 1e-2,
            "expected -5 mm joint entry retained, got {}",
            joint.offset
        );
        assert_committed_movable_transform(world);
    } else if s.contains("no solve conflict is shown") {
        assert!(aj.conflict.is_none(), "expected no solve conflict dialog");
        assert_committed_movable_transform(world);
    } else if is_active_preview_phrase(s) {
        let d = dialog_snap(world);
        assert!(
            d.translucent_preview,
            "expected translucent joint preview for {s:?}"
        );
        if s.contains("OK is enabled") {
            assert!(d.ok_enabled, "expected OK enabled");
        }
    } else if is_restored_pose_phrase(s) {
        if s.contains("pre-Drive") || s.contains("before Drive") {
            assert!(aj.drive.is_none(), "expected Drive closed for {s:?}");
        } else if s.contains("before the preview") {
            let d = dialog_snap(world);
            assert!(
                !d.translucent_preview,
                "expected translucent preview cleared for {s:?}"
            );
            let movable = movable_name(world);
            assert!(
                world
                    .app()
                    .owner
                    .assembly_joint_preview_transform(&movable)
                    .is_none(),
                "expected joint preview transform cleared for {movable}"
            );
        } else if s.contains("preview disappears") {
            assert!(
                aj.dialog.is_none(),
                "expected Joint dialog closed for {s:?}"
            );
        }
        assert_committed_movable_transform(world);
    } else if is_solved_or_driven_pose_phrase(s) {
        assert!(
            !ac_state(world).relationships.is_empty(),
            "expected active joint relationship for {s:?}"
        );
        assert_committed_movable_transform(world);
    } else {
        panic!("unhandled viewport/preview assertion phrasing: {s:?}");
    }
}

fn linear_annotation_mm(s: &str) -> Option<f64> {
    if !s.contains("annotation") {
        return None;
    }
    for (needle, mm) in [
        ("10 mm", 10.0),
        ("6 mm", 6.0),
        ("5 mm", 5.0),
        ("4 mm", 4.0),
        ("3 mm", 3.0),
        ("2 mm", 2.0),
    ] {
        if s.contains(needle) {
            return Some(mm);
        }
    }
    None
}

fn is_active_preview_phrase(s: &str) -> bool {
    s.contains("translucent")
        || s.contains("changed component preview")
        || s == "the preview returns to the previous pose"
}

fn is_restored_pose_phrase(s: &str) -> bool {
    s.contains("returns to") || s.contains("return to") || s.contains("original visible")
}

fn is_solved_or_driven_pose_phrase(s: &str) -> bool {
    s.contains("solved position")
        || s.contains("reflects the accepted joint")
        || s.contains("retains the accepted component pose")
        || s.contains("remains in its new pose")
        || s.contains("moves into the connected pose")
        || s.contains("changes its visible position")
        || s.contains("visibly shifts")
        || s.contains("visibly rotates")
        || s.contains("retains its rotated pose")
}
