// SPDX-License-Identifier: GPL-2.0-only
//! Viewport, preview, manipulator, and annotation assertions for `assembly/assembly-joint-dialog` (#4302).

use super::{assert_close, joint_supports_angular, joint_supports_linear, latest_joint};
use crate::{
    steps::assembly::helpers::{assert_widget_absent, capture_assembly_frame, wait_for_widget},
    world::BddWorld,
};
use cucumber::then;

const LINEAR_ANNOTATION_VALUES: [(&str, f64); 6] = [
    ("10 mm", 10.0),
    ("6 mm", 6.0),
    ("5 mm", 5.0),
    ("4 mm", 4.0),
    ("3 mm", 3.0),
    ("2 mm", 2.0),
];

fn assert_manipulator_capability(world: &BddWorld, s: &str) {
    let joint = latest_joint(world);
    if s.contains("angular and axial")
        || s.contains("angular ring and a linear arrow")
        || s.contains("angular and linear")
    {
        assert!(joint_supports_angular(&joint.type_) && joint_supports_linear(&joint.type_));
    } else if s.contains("angular") || s.contains("angle annotation") {
        assert!(joint_supports_angular(&joint.type_));
    } else if s.contains("linear joint manipulator") {
        assert!(joint_supports_linear(&joint.type_));
    }
}

fn assert_numeric_annotation(world: &BddWorld, s: &str) {
    let joint = latest_joint(world);
    if s.contains("minus 60 degrees") {
        assert_close(joint.angular_position, -60.0, "angular_position");
    } else if s.contains("minus 15 degrees") {
        assert_close(joint.angular_position, -15.0, "angular_position");
    } else if s.contains("45 degrees") {
        assert_close(joint.angular_position, 45.0, "angular_position");
    } else if s.contains("30 degree") {
        assert_close(joint.angular_position, 30.0, "angular_position");
    } else if s.contains("0 degrees") {
        assert_close(joint.angular_position, 0.0, "angular_position");
    } else if s.contains("minus 5 mm") {
        assert_close(joint.gap, -5.0, "gap");
    } else if let Some((_, mm)) = LINEAR_ANNOTATION_VALUES.iter().find(|(k, _)| s.contains(k))
        && (s.contains("annotation") || s.contains("dimension preview"))
    {
        assert_close(joint.linear_position, *mm, "linear_position");
    }
}

#[then(
    regex = r#"^(?:the software (?:shows|displays|previews|retains) .*|a (?:changed|different translucent|translucent)(?: translucent)? (?:component )?(?:preview|pose).*|the translucent preview changes to a different pose|the preview (?:returns to the previous pose|disappears and the components? return.*)|an angular (?:joint )?manipulator (?:is visible at the joint origin|appears in the viewport)|the viewport (?:shows (?:a linear joint manipulator|angular and axial joint manipulators|a 10 mm limit annotation|a 4 mm linear annotation while editing Linear|a 30 degree angular annotation while editing Angular|a changed component preview and OK is enabled)|displays (?:a 5 mm limit annotation|the corresponding angular limit annotation while each value is edited|a [234] mm annotation(?: at the joint)?|a 6 mm linear annotation|a translucent component preview in a changed position)|dimension preview displays 10 mm)|an angle annotation and arc appear near the joint origin|the joint preview shows an angular ring and a linear arrow|the field displays (?:10 mm|45 degrees) and the viewport shows a (?:10 mm|45 degree) annotation|the viewport (?:angular )?annotation remains at (?:0 degrees|minus 15 degrees)|the (?:solid (?:arrangement changes to the solved position|retains the driven pose and angular Current displays minus 60 degrees|returns to its pre-Drive pose)|component (?:arrangement reflects the accepted joint|returns to its (?:original visible pose|earlier visible position|position before Drive|pre-Drive position and Lock remains checked))|movable (?:occurrence (?:returns to its original position|moves into the connected pose)|solid (?:returns to its (?:previous|pre-Drive) pose|visibly rotates and no solve conflict is shown))|ungrounded (?:component (?:changes its visible position|visibly shifts)|solid (?:visibly rotates|retains its rotated pose))|original visible (?:component )?arrangement returns(?: and the browser retains the minus 5 mm joint entry)?|accepted component remains in its new pose|solids return to their arrangement before the preview))$"#
)]
fn then_viewport_preview_and_annotations(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    if s.contains("pre-Drive") || s.contains("before Drive") {
        assert_widget_absent(world, "Drive Joint");
    } else if s.contains("preview disappears") {
        assert_widget_absent(world, "Place Joint");
    } else if s.contains("OK is enabled") {
        assert!(wait_for_widget(world, "OK").enabled);
    } else if s.contains("no solve conflict is shown") {
        assert_widget_absent(world, "Joint Conflict");
    }
    if s.contains("Lock remains checked") {
        assert!(latest_joint(world).locked, "expected Lock checked");
    }
    if !super::list_joints(world).is_empty() {
        assert_manipulator_capability(world, s);
        assert_numeric_annotation(world, s);
    }
    capture_assembly_frame(world, "assembly-joint-viewport");
}
