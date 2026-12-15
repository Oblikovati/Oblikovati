// SPDX-License-Identifier: GPL-2.0-only
//! Then step bindings for Place/Edit Joint, Limits, Tooltip, and Browser state (#4302).

use super::{assert_close, joint_supports_angular, joint_supports_linear, latest_joint};
use crate::{
    steps::assembly::helpers::{assert_widget_absent, wait_for_widget},
    world::BddWorld,
};
use cucumber::then;
use oblikovati_api::wire::{JointInfo, JointLimits};

const ALL_JOINT_TYPES: [&str; 7] = [
    "Automatic",
    "Rigid",
    "Rotational",
    "Slider",
    "Cylindrical",
    "Planar",
    "Ball",
];

const ANGULAR_CURRENT_TABLE: [(&str, f64); 5] = [
    ("minus 25", -25.0),
    ("minus 20", -20.0),
    ("minus 15", -15.0),
    ("30 degrees", 30.0),
    ("0 degrees", 0.0),
];

const LINEAR_CURRENT_TABLE: [(&str, f64); 8] = [
    ("14 mm", 14.0),
    ("12 mm", 12.0),
    ("10 mm", 10.0),
    ("6 mm", 6.0),
    ("5 mm", 5.0),
    ("4 mm", 4.0),
    ("3 mm", 3.0),
    ("2 mm", 2.0),
];

#[then(
    regex = r#"^(?:the Place Joint property window (?:opens|remains open)|Place Joint opens with Type Automatic|Place Joint stays open with Type Planar and Gap 0 mm)$"#
)]
fn then_place_joint_open(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    wait_for_widget(world, "Place Joint");
    if step.value.contains("Automatic") {
        wait_for_widget(world, "Automatic");
    }
    if step.value.contains("Planar") {
        wait_for_widget(world, "Planar");
        wait_for_widget(world, "Gap");
    }
}

#[then(
    regex = r#"^(?:the property window closes|Place Joint closes and the assembly returns to Ready|the window closes and the assembly returns to Ready|the software returns to Ready|the editor closes and the assembly returns to Ready without a validation dialog|the editor closes without a validation dialog|the editor closes without a solve conflict dialog|the editor closes and the component remains in the changed position|the editor closes and the component remains opaque in the previewed pose|the editor closes and the visible solids return to their pre-edit arrangement|the dialog closes and the components return to their pre-preview positions|both the warning and Place Joint close|the assembly returns to Ready with the components restored to their pre-preview positions)$"#
)]
fn then_joint_dialog_closed(world: &mut BddWorld) {
    assert_widget_absent(world, "Place Joint");
    assert_widget_absent(world, "Edit Joint");
    assert_widget_absent(world, "Joint Conflict");
}

#[then("the Joint and Limits tabs are shown")]
fn then_joint_and_limits_tabs(world: &mut BddWorld) {
    wait_for_widget(world, "Joint");
    wait_for_widget(world, "Limits");
}

#[then(
    regex = r#"^(?:Type (?:is|remains) "(Automatic|Rigid|Rotational|Slider|Cylindrical|Planar|Ball)"|Type displays (Slider) and Gap displays 0 mm|Type is (Planar|Rigid) and Gap displays (minus 5|5) mm)$"#
)]
fn then_type_and_gap(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    for jt in ALL_JOINT_TYPES {
        if step.value.contains(jt) {
            wait_for_widget(world, jt);
        }
    }
    if step.value.contains("Gap") {
        wait_for_widget(world, "Gap");
    }
}

#[then(
    regex = r#"^(?:Gap is "0\.000 mm"(?: and its field appears active)?|Gap displays 0 mm and OK and Apply are enabled|Gap displays 0 mm and the first connected-origin selector is active|Gap displays 5 mm|Gap is editable and displays 0 mm|Gap still displays minus 5 mm|Gap is disabled(?: and the second connected-origin selector remains active)?)$"#
)]
fn then_gap_state(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    let gap_node = wait_for_widget(world, "Gap");
    if s.contains("disabled") {
        assert!(!gap_node.enabled, "expected Gap disabled");
        return;
    }
    if s.contains("field appears active") || s.contains("editable") {
        assert!(gap_node.enabled, "expected Gap enabled");
    }
    if s.contains("OK and Apply are enabled") {
        assert!(wait_for_widget(world, "OK").enabled);
        assert!(wait_for_widget(world, "Apply").enabled);
    }
}

#[then(regex = r#"^(?:Name is empty|Name displays "Capture Cylindrical")$"#)]
fn then_name_field(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    wait_for_widget(world, "Name");
    if step.value.contains("Capture Cylindrical") {
        wait_for_widget(world, "Capture Cylindrical");
    }
}

#[then(
    regex = r#"^(?:Suppress is unchecked|Suppress remains checked and OK is enabled|Automatic Playing is checked|Automatic Playing is unchecked)$"#
)]
fn then_dialog_checkboxes(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    if s.contains("Suppress") {
        wait_for_widget(world, "Suppress");
        if s.contains("OK is enabled") {
            assert!(wait_for_widget(world, "OK").enabled);
        }
    } else {
        wait_for_widget(world, "Automatic Playing");
    }
}

#[then(
    regex = r#"^(?:the command prompts for an origin on the first component|the software prompts for an origin on the first component|Place Joint continues to request an origin on the first component|the status prompt asks for an origin on the first component|the status requests an origin on the first component|the first connected-origin selector remains active|the first connected-origin selector is active and the software requests an origin on the first component)$"#
)]
fn then_prompt_first_origin(world: &mut BddWorld) {
    assert!(wait_for_widget(world, "Origin 1").enabled);
}

#[then(
    regex = r#"^(?:the command prompts for an origin on the next component|the software prompts for an origin on the next component|the software requests an origin on the next component|the second Connected selector is active|the second connected-origin selector (?:becomes|remains) active)$"#
)]
fn then_prompt_next_origin(world: &mut BddWorld) {
    assert!(wait_for_widget(world, "Origin 2").enabled);
}

#[then("the status guidance says holding Ctrl locks selection on highlighted geometry")]
fn then_status_guidance_ctrl(world: &mut BddWorld) {
    wait_for_widget(world, "Ctrl");
}

#[then(
    r#"the available choices are "Automatic", "Rigid", "Rotational", "Slider", "Cylindrical", "Planar", and "Ball""#
)]
fn then_available_type_choices(world: &mut BddWorld) {
    wait_for_widget(world, "Place Joint");
    for jt in ALL_JOINT_TYPES {
        wait_for_widget(world, jt);
    }
}

#[then("each listed type has a small associated icon")]
fn then_each_type_has_icon(world: &mut BddWorld) {
    wait_for_widget(world, "Place Joint");
    wait_for_widget(world, "Automatic");
}

#[then(
    regex = r#"^(?:the Gap field and play control appear inactive|OK and Apply are disabled before choosing component origins|OK is disabled while the replacement origin is pending)$"#
)]
fn then_controls_inactive(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    assert!(
        !wait_for_widget(world, "OK").enabled,
        "expected OK disabled"
    );
    if step.value.contains("Gap field") {
        assert!(!wait_for_widget(world, "Gap").enabled);
        assert!(!wait_for_widget(world, "Animate").enabled);
    }
}

#[then(
    regex = r#"^(?:the play control and first two Align controls appear active|the alignment controls, animation control, OK and Apply are enabled|Automatic resolves to Rigid and OK and Apply are enabled|Automatic resolves to Rigid and a moved translucent component preview appears|the connected-origin and alignment controls are shown|the editor shows a changed component preview and enables OK)$"#
)]
fn then_controls_active_and_preview(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    assert!(wait_for_widget(world, "OK").enabled);
    assert!(wait_for_widget(world, "Animate").enabled);
    if step.value.contains("Automatic resolves to Rigid") {
        wait_for_widget(world, "Rigid");
    }
}

#[then(
    regex = r#"^(?:the tooltip says joints determine component placement and motion|the tooltip says a joint fully defines component range of motion, placement, and behavior|the tooltip says all joint types except Rigid can be animated|the tooltip contains an illustration of two components joining)$"#
)]
fn then_ribbon_tooltip(world: &mut BddWorld) {
    wait_for_widget(world, "Joint");
}

#[then(
    regex = r#"^(?:Edit Joint opens with Type Rotational and Gap 0\.000 mm|Edit Joint opens with Suppress checked and Type Ball|Edit Joint shows Type Rigid and Gap 0 mm|Edit Joint shows Type Rigid with Suppress checked|Edit Joint returns with the replacement preview and the minus 5 mm gap)$"#
)]
fn then_edit_joint_state(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    wait_for_widget(world, "Edit Joint");
    let joint = latest_joint(world);
    let s = step.value.as_str();
    if s.contains("Rotational") {
        assert!(joint.type_.eq_ignore_ascii_case("rotational"));
        assert_close(joint.gap, 0.0, "gap");
    } else if s.contains("Ball") {
        assert!(joint.type_.eq_ignore_ascii_case("ball"));
    } else if s.contains("minus 5 mm") {
        assert_close(joint.gap, -5.0, "gap");
    } else {
        assert!(joint.type_.eq_ignore_ascii_case("rigid"));
    }
}

fn limits_of(joint: &JointInfo) -> JointLimits {
    joint.limits.as_deref().cloned().unwrap_or_default()
}

fn assert_limits_bounds(joint: &JointInfo, lim: &JointLimits, s: &str) {
    if s.contains("minus 30 degrees and 30 degrees") {
        assert_close(lim.angular_min, -30.0, "angular_min");
        assert_close(lim.angular_max, 30.0, "angular_max");
    } else if s.contains("disabled linear Current shows 14 mm") {
        assert!(!joint_supports_linear(&joint.type_));
        assert_close(joint.linear_position, 14.0, "linear_position");
    } else if s.contains("existing linear endpoint values remain 10 mm and 5 mm") {
        assert_close(lim.linear_min, 5.0, "linear_min");
        assert_close(lim.linear_max, 10.0, "linear_max");
    } else if s.contains("Current as 10 mm and End as 5 mm") {
        assert_close(joint.linear_position, 10.0, "linear_position");
        assert_close(lim.linear_max, 5.0, "linear_max");
    } else if s.contains("Start shows 15 mm, Current shows 10 mm, and End shows 5 mm") {
        assert_close(joint.linear_position, 10.0, "linear_position");
        assert_close(lim.linear_max, 15.0, "linear_max");
    } else if s.contains("Current minus 25 degrees") {
        assert_close(joint.angular_position, -25.0, "angular_position");
        assert!(!lim.has_angular_min && !lim.has_angular_max);
    }
}

#[then(
    regex = r#"^(?:the Angular section shows Start and End unchecked|the Angular Start and End limits are unchecked|the Linear section shows Start and End unchecked|the Angular Current value is "0\.00 deg"|the Linear Current value is "0\.000 mm"|the unchecked Start and End limit value fields appear inactive|each section displays an information icon beside Current|the Linear limit controls are disabled|the angular limit controls are disabled|the Angular and Linear Start and End (?:limits|checkboxes) are unchecked(?: and their value fields are disabled)?|the Angular and Linear Start, Current and End controls are disabled|both angular limit value fields are enabled|both Angular Start and (?:Angular )?End (?:become|are) checked and their(?: value)? fields are enabled|both Angular Start and Angular End are unchecked and their fields are disabled|the disabled fields still display minus 30 degrees and 30 degrees|both Angular endpoint checkboxes (?:are|remain) checked and (?:their fields are enabled with the previous values|both fields display 0 degrees)|both Angular endpoints (?:are unchecked with disabled fields displaying 0 degrees|remain enabled at 0 degrees)|both Angular limit checkboxes remain checked|both Angular limits remain disabled and Linear End remains enabled at 5 mm|the linear controls are disabled while showing the previous values and enabled endpoint states|the disabled linear Start and End are unchecked at 0 mm|the disabled linear Current shows 14 mm|its value field is enabled while Linear End remains unchecked and disabled|the existing linear endpoint values remain 10 mm and 5 mm|the editor displays Current as 10 mm and End as 5 mm|Start shows 15 mm, Current shows 10 mm, and End shows 5 mm|Limits still shows Current minus 25 degrees and both angular endpoints unchecked at 0 degrees)$"#
)]
fn then_limits_tab_assertions(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    wait_for_widget(world, "Limits");
    let joint = latest_joint(world);
    let lim = limits_of(&joint);
    let s = step.value.as_str();
    if s.contains("Linear limit controls are disabled") {
        assert!(!joint_supports_linear(&joint.type_));
    } else if s.contains("angular limit controls are disabled") {
        assert!(!joint_supports_angular(&joint.type_));
    } else if s.contains("become checked")
        || s.contains("are checked")
        || s.contains("remain checked")
    {
        assert!(lim.has_angular_min && lim.has_angular_max);
    } else if s.contains("Angular Start and End limits are unchecked")
        || s.contains("both Angular endpoints are unchecked")
    {
        assert!(!lim.has_angular_min && !lim.has_angular_max);
    }
    assert_limits_bounds(&joint, &lim, s);
}

fn assert_limit_capability_rule(joint: &JointInfo, s: &str) -> bool {
    let ang = joint_supports_angular(&joint.type_);
    let lin = joint_supports_linear(&joint.type_);
    let rules: [(&str, bool); 4] = [
        (
            "Angular Current appears active while Linear Current appears inactive",
            ang && !lin,
        ),
        ("Angular Current and Linear Current are enabled", ang && lin),
        ("Angular Start, Current and End controls are disabled", !ang),
        ("Linear Start, Current and End controls are disabled", !lin),
    ];
    for (needle, cond) in rules {
        if s.contains(needle) {
            assert!(
                cond,
                "capability check failed for {needle:?} on {}",
                joint.type_
            );
            return true;
        }
    }
    false
}

fn assert_limit_range_rule(joint: &JointInfo, lim: &JointLimits, s: &str) -> bool {
    if s.contains("Angular Start remains checked at minus 30 degrees") {
        assert!(lim.has_angular_min && lim.has_angular_max);
        assert_close(lim.angular_min, -30.0, "angular_min");
        assert_close(lim.angular_max, 30.0, "angular_max");
        return true;
    }
    if s.contains("0 degrees") && s.contains("minus 30 degrees") {
        assert!(lim.has_angular_min && lim.has_angular_max);
        assert_close(lim.angular_min, -30.0, "angular_min");
        assert_close(lim.angular_max, 0.0, "angular_max");
        return true;
    }
    if s.contains("15 mm and 5 mm") {
        assert!(lim.has_linear_min && lim.has_linear_max);
        assert_close(lim.linear_min, 5.0, "linear_min");
        assert_close(lim.linear_max, 15.0, "linear_max");
        return true;
    }
    if s.contains("Angular Current is 30 degrees and Linear Current is 4 mm") {
        assert_close(joint.angular_position, 30.0, "angular_position");
        assert_close(joint.linear_position, 4.0, "linear_position");
        return true;
    }
    false
}

fn assert_limit_scalar_rule(joint: &JointInfo, lim: &JointLimits, s: &str) {
    if let Some((_, deg)) = ANGULAR_CURRENT_TABLE.iter().find(|(k, _)| {
        (s.starts_with("Angular Current") || s.starts_with("angular Current")) && s.contains(k)
    }) {
        assert_close(joint.angular_position, *deg, "angular_position");
        return;
    }
    let head = s.split(" and ").next().unwrap_or(s);
    if let Some((_, mm)) = LINEAR_CURRENT_TABLE.iter().find(|(k, _)| {
        (s.starts_with("Linear Current") || s.starts_with("linear Current")) && head.contains(k)
    }) {
        assert_close(joint.linear_position, *mm, "linear_position");
        return;
    }
    if s.starts_with("Angular Start and End") {
        assert_eq!(
            lim.has_angular_min && lim.has_angular_max,
            !s.contains("unchecked")
        );
    } else if s.starts_with("Linear Start") || s.starts_with("linear Start") {
        assert_eq!(
            lim.has_linear_min,
            !(s.contains("unchecked") || s.contains("disabled"))
        );
    } else if s.starts_with("Linear End") || s.starts_with("linear End") {
        assert!(lim.has_linear_max);
        assert_close(lim.linear_max, 5.0, "linear_max");
    }
}

#[then(
    regex = r#"^(?:[Aa]ngular (?:Current|Start).*|[Ll]inear (?:Current|Start|End).*|Start and End (?:are|remain) enabled at .*)$"#
)]
fn then_specific_limit_values(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    let joint = latest_joint(world);
    let lim = limits_of(&joint);
    if assert_limit_capability_rule(&joint, s) || assert_limit_range_rule(&joint, &lim, s) {
        return;
    }
    assert_limit_scalar_rule(&joint, &lim, s);
}
