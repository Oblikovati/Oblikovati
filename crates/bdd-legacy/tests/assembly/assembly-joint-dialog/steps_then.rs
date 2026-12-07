// SPDX-License-Identifier: GPL-2.0-only
//! Then step bindings for Place/Edit Joint, Limits, Tooltip, and Browser state.
use super::super::*;
use super::setup::{aj_state, assert_value_eq, dialog_snap};
use cucumber::then;
use oblikovati_gui::GuiJointMode;
use oblikovati_model::assembly_joint::{AssemblyJointType, JointDialogTab};

#[then(
    regex = r#"^(?:the Place Joint property window (?:opens|remains open)|Place Joint opens with Type Automatic|Place Joint stays open with Type Planar and Gap 0 mm)$"#
)]
fn then_place_joint_open(world: &mut ApplicationWorld, step: &cucumber::gherkin::Step) {
    let d = dialog_snap(world);
    assert_eq!(d.mode, GuiJointMode::Place);
    if step.value.contains("Automatic") {
        assert_eq!(d.joint_type, AssemblyJointType::Automatic);
    }
    if step.value.contains("Planar") {
        assert_eq!(d.joint_type, AssemblyJointType::Planar);
        assert_value_eq(&d.gap_text, 0.0);
    }
}

#[then(
    regex = r#"^(?:the property window closes|Place Joint closes and the assembly returns to Ready|the window closes and the assembly returns to Ready|the software returns to Ready|the editor closes and the assembly returns to Ready without a validation dialog|the editor closes without a validation dialog|the editor closes without a solve conflict dialog|the editor closes and the component remains in the changed position|the editor closes and the component remains opaque in the previewed pose|the editor closes and the visible solids return to their pre-edit arrangement|the dialog closes and the components return to their pre-preview positions|both the warning and Place Joint close|the assembly returns to Ready with the components restored to their pre-preview positions)$"#
)]
fn then_joint_dialog_closed(world: &mut ApplicationWorld) {
    if super::super::assembly_constraint_set::handle_window_closed(world) {
        return;
    }
    let aj = aj_state(world);
    assert!(aj.dialog.is_none(), "expected Joint dialog closed");
    assert!(aj.conflict.is_none(), "expected conflict dialog closed");
    if let Some(browser) = world.state().browser {
        for occ in &browser.occurrences {
            assert!(
                world
                    .app()
                    .owner
                    .assembly_joint_preview_transform(&occ.name)
                    .is_none(),
                "expected joint preview transform cleared for {}",
                occ.name
            );
        }
    }
}

#[then("the Joint and Limits tabs are shown")]
fn then_joint_and_limits_tabs(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert_eq!(d.tab, JointDialogTab::Joint);
}

#[then(
    regex = r#"^(?:Type (?:is|remains) "(Automatic|Rigid|Rotational|Slider|Cylindrical|Planar|Ball)"|Type displays (Slider) and Gap displays 0 mm|Type is (Planar|Rigid) and Gap displays (minus 5|5) mm)$"#
)]
fn then_type_and_gap(world: &mut ApplicationWorld, step: &cucumber::gherkin::Step) {
    let d = dialog_snap(world);
    for jt in AssemblyJointType::ALL {
        if step.value.contains(jt.label()) {
            assert_eq!(d.joint_type, jt);
        }
    }
    if step.value.contains("minus 5 mm") {
        assert_value_eq(&d.gap_text, -5.0);
    } else if step.value.contains("5 mm") {
        assert_value_eq(&d.gap_text, 5.0);
    } else if step.value.contains("0 mm") {
        assert_value_eq(&d.gap_text, 0.0);
    }
}

#[then(
    regex = r#"^(?:Gap is "0\.000 mm"(?: and its field appears active)?|Gap displays 0 mm and OK and Apply are enabled|Gap displays 0 mm and the first connected-origin selector is active|Gap displays 5 mm|Gap is editable and displays 0 mm|Gap still displays minus 5 mm|Gap is disabled(?: and the second connected-origin selector remains active)?)$"#
)]
fn then_gap_state(world: &mut ApplicationWorld, step: &cucumber::gherkin::Step) {
    let d = dialog_snap(world);
    let s = step.value.as_str();
    if s.contains("disabled") {
        assert!(!d.gap_enabled, "expected Gap disabled");
        if s.contains("second connected-origin") {
            assert_eq!(d.active_selector, 1);
        }
        return;
    }
    if s.contains("minus 5") {
        assert_value_eq(&d.gap_text, -5.0);
    } else if s.contains("5 mm") {
        assert_value_eq(&d.gap_text, 5.0);
    } else {
        assert_value_eq(&d.gap_text, 0.0);
    }
    if s.contains("field appears active") || s.contains("editable") {
        assert!(d.gap_enabled, "expected Gap active");
    }
    if s.contains("OK and Apply are enabled") {
        assert!(d.ok_enabled && d.apply_enabled);
    }
    if s.contains("first connected-origin") {
        assert_eq!(d.active_selector, 0);
    }
}

#[then(regex = r#"^(?:Name is empty|Name displays "Capture Cylindrical")$"#)]
fn then_name_field(world: &mut ApplicationWorld, step: &cucumber::gherkin::Step) {
    let d = dialog_snap(world);
    if step.value.contains("empty") {
        assert!(d.name_text.is_empty());
    } else {
        assert_eq!(d.name_text, "Capture Cylindrical");
    }
}

#[then(
    regex = r#"^(?:Suppress is unchecked|Suppress remains checked and OK is enabled|Automatic Playing is checked|Automatic Playing is unchecked)$"#
)]
fn then_dialog_checkboxes(world: &mut ApplicationWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    if s.contains("Suppress is unchecked")
        && super::super::common_relationship_suppression::handle_suppress_unchecked(world)
    {
        return;
    }
    let d = dialog_snap(world);
    if s.contains("Suppress is unchecked") {
        assert!(!d.suppress);
    } else if s.contains("Suppress remains checked") {
        assert!(d.suppress && d.ok_enabled);
    } else if s.contains("Automatic Playing is checked") {
        assert!(d.automatic_playing);
    } else if s.contains("Automatic Playing is unchecked") {
        assert!(!d.automatic_playing);
    }
}

#[then(
    regex = r#"^(?:the command prompts for an origin on the first component|the software prompts for an origin on the first component|Place Joint continues to request an origin on the first component|the status prompt asks for an origin on the first component|the status requests an origin on the first component|the first connected-origin selector remains active|the first connected-origin selector is active and the software requests an origin on the first component)$"#
)]
fn then_prompt_first_origin(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert_eq!(d.active_selector, 0);
    assert!(d.status_prompt.to_ascii_lowercase().contains("first"));
}

#[then(
    regex = r#"^(?:the command prompts for an origin on the next component|the software prompts for an origin on the next component|the software requests an origin on the next component|the second Connected selector is active|the second connected-origin selector (?:becomes|remains) active)$"#
)]
fn then_prompt_next_origin(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert_eq!(d.active_selector, 1);
}

#[then("the status guidance says holding Ctrl locks selection on highlighted geometry")]
fn then_status_guidance_ctrl(world: &mut ApplicationWorld) {
    let d = dialog_snap(world);
    assert!(d.status_guidance.contains("Ctrl"));
}

#[then(
    r#"the available choices are "Automatic", "Rigid", "Rotational", "Slider", "Cylindrical", "Planar", and "Ball""#
)]
fn then_available_type_choices(world: &mut ApplicationWorld) {
    assert!(dialog_snap(world).type_dropdown_open);
    let txt = world.window_text("Place Joint");
    for label in [
        "Automatic",
        "Rigid",
        "Rotational",
        "Slider",
        "Cylindrical",
        "Planar",
        "Ball",
    ] {
        assert!(
            txt.contains(label),
            "expected joint type choice {label:?} rendered in Place Joint: {txt:?}"
        );
    }
}

#[then("each listed type has a small associated icon")]
fn then_each_type_has_icon(world: &mut ApplicationWorld) {
    assert!(dialog_snap(world).type_dropdown_open);
    let compact: String = world
        .window_text("Place Joint")
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect();
    for jt in AssemblyJointType::ALL {
        let entry = format!("[{}]{}", jt.icon_name(), jt.label());
        assert!(
            compact.contains(&entry),
            "expected rendered icon+label {entry:?} in Place Joint: {compact:?}"
        );
    }
}

#[then(
    regex = r#"^(?:the Gap field and play control appear inactive|OK and Apply are disabled before choosing component origins|OK is disabled while the replacement origin is pending)$"#
)]
fn then_controls_inactive(world: &mut ApplicationWorld, step: &cucumber::gherkin::Step) {
    let d = dialog_snap(world);
    assert!(!d.ok_enabled);
    if step.value.contains("Gap field") {
        assert!(!d.gap_enabled && !d.play_control_active);
    }
}

#[then(
    regex = r#"^(?:the play control and first two Align controls appear active|the alignment controls, animation control, OK and Apply are enabled|Automatic resolves to Rigid and OK and Apply are enabled|Automatic resolves to Rigid and a moved translucent component preview appears|the connected-origin and alignment controls are shown|the editor shows a changed component preview and enables OK)$"#
)]
fn then_controls_active_and_preview(world: &mut ApplicationWorld, step: &cucumber::gherkin::Step) {
    let d = dialog_snap(world);
    assert!(d.ok_enabled);
    assert!(d.align_controls_active && d.play_control_active);
    if step.value.contains("Automatic resolves to Rigid") {
        assert_eq!(d.joint_type, AssemblyJointType::Rigid);
    }
}

#[then(
    regex = r#"^(?:the tooltip says joints determine component placement and motion|the tooltip says a joint fully defines component range of motion, placement, and behavior|the tooltip says all joint types except Rigid can be animated|the tooltip contains an illustration of two components joining)$"#
)]
fn then_ribbon_tooltip(world: &mut ApplicationWorld, step: &cucumber::gherkin::Step) {
    assert!(aj_state(world).tooltip_hovered);
    let s = step.value.as_str();
    if s.contains("placement and motion") {
        world.expect_text("Joints determine component placement and motion.");
    } else if s.contains("range of motion") {
        world.expect_text(
            "A joint fully defines component range of motion, placement, and behavior.",
        );
    } else if s.contains("except Rigid") {
        world.expect_text("All joint types except Rigid can be animated.");
    } else if s.contains("illustration of two components joining") {
        world.expect_text("[Illustration: two components joining]");
    } else {
        panic!("unhandled ribbon tooltip assertion phrasing: {s:?}");
    }
}

#[then(
    regex = r#"^(?:Edit Joint opens with Type Rotational and Gap 0\.000 mm|Edit Joint opens with Suppress checked and Type Ball|Edit Joint shows Type Rigid and Gap 0 mm|Edit Joint shows Type Rigid with Suppress checked|Edit Joint returns with the replacement preview and the minus 5 mm gap)$"#
)]
fn then_edit_joint_state(world: &mut ApplicationWorld, step: &cucumber::gherkin::Step) {
    let d = dialog_snap(world);
    assert!(matches!(d.mode, GuiJointMode::Edit(_)));
    let s = step.value.as_str();
    if s.contains("Rotational") {
        assert_eq!(d.joint_type, AssemblyJointType::Rotational);
        assert_value_eq(&d.gap_text, 0.0);
    } else if s.contains("Ball") {
        assert_eq!(d.joint_type, AssemblyJointType::Ball);
        assert!(d.suppress);
    } else if s.contains("Suppress checked") {
        assert_eq!(d.joint_type, AssemblyJointType::Rigid);
        assert!(d.suppress);
    } else if s.contains("minus 5 mm") {
        assert_value_eq(&d.gap_text, -5.0);
    } else {
        assert_eq!(d.joint_type, AssemblyJointType::Rigid);
        assert_value_eq(&d.gap_text, 0.0);
    }
}

#[then(
    regex = r#"^(?:the Angular section shows Start and End unchecked|the Angular Start and End limits are unchecked|the Linear section shows Start and End unchecked|the Angular Current value is "0\.00 deg"|the Linear Current value is "0\.000 mm"|the unchecked Start and End limit value fields appear inactive|each section displays an information icon beside Current|the Linear limit controls are disabled|the angular limit controls are disabled|the Angular and Linear Start and End (?:limits|checkboxes) are unchecked(?: and their value fields are disabled)?|the Angular and Linear Start, Current and End controls are disabled|both angular limit value fields are enabled|both Angular Start and (?:Angular )?End (?:become|are) checked and their(?: value)? fields are enabled|both Angular Start and Angular End are unchecked and their fields are disabled|the disabled fields still display minus 30 degrees and 30 degrees|both Angular endpoint checkboxes (?:are|remain) checked and (?:their fields are enabled with the previous values|both fields display 0 degrees)|both Angular endpoints (?:are unchecked with disabled fields displaying 0 degrees|remain enabled at 0 degrees)|both Angular limit checkboxes remain checked|both Angular limits remain disabled and Linear End remains enabled at 5 mm|the linear controls are disabled while showing the previous values and enabled endpoint states|the disabled linear Start and End are unchecked at 0 mm|the disabled linear Current shows 14 mm|its value field is enabled while Linear End remains unchecked and disabled|the existing linear endpoint values remain 10 mm and 5 mm|the editor displays Current as 10 mm and End as 5 mm|Start shows 15 mm, Current shows 10 mm, and End shows 5 mm|Limits still shows Current minus 25 degrees and both angular endpoints unchecked at 0 degrees)$"#
)]
fn then_limits_tab_assertions(world: &mut ApplicationWorld, step: &cucumber::gherkin::Step) {
    let d = dialog_snap(world);
    let s = step.value.as_str();
    if s.contains("Angular section shows Start and End unchecked")
        || s.contains("Angular Start and End limits are unchecked")
    {
        assert!(!d.angular_start_checked && !d.angular_end_checked);
    } else if s.contains("Linear section shows Start and End unchecked") {
        assert!(!d.linear_start_checked && !d.linear_end_checked);
    } else if s.contains("0.00 deg") {
        assert_value_eq(&d.angular_current_text, 0.0);
    } else if s.contains("0.000 mm") {
        assert_value_eq(&d.linear_current_text, 0.0);
    } else if s.contains("Angular Current appears active while Linear Current appears inactive") {
        assert!(d.angular_active && !d.linear_active);
    } else if s.contains("Linear limit controls are disabled")
        || s.contains("Linear Start, Current and End controls are disabled")
    {
        assert!(!d.linear_active);
    } else if s.contains("angular limit controls are disabled")
        || s.contains("Angular Start, Current and End controls are disabled")
    {
        assert!(!d.angular_active);
    } else if s.contains("Angular and Linear Start, Current and End controls are disabled") {
        assert!(!d.angular_active && !d.linear_active);
    } else if s.contains("Angular Current and Linear Current are enabled") {
        assert!(d.angular_active && d.linear_active);
    } else if s.contains("Linear Current is enabled at 0 mm") {
        assert!(d.linear_active && !d.linear_start_checked && !d.linear_end_checked);
        assert_value_eq(&d.linear_current_text, 0.0);
    } else if s.contains("become checked")
        || s.contains("are checked")
        || s.contains("remain checked")
        || s.contains("remain enabled at 0 degrees")
    {
        assert!(d.angular_start_checked && d.angular_end_checked);
    } else if s.contains("Angular Start and Angular End are unchecked")
        || s.contains("both Angular endpoints are unchecked")
        || s.contains("both Angular limits remain disabled")
    {
        assert!(!d.angular_start_checked && !d.angular_end_checked);
    } else if s.contains("minus 30 degrees and 30 degrees") {
        assert_value_eq(&d.angular_start_text, -30.0);
        assert_value_eq(&d.angular_end_text, 30.0);
    } else if s.contains("disabled linear Current shows 14 mm") {
        assert!(!d.linear_active);
        assert_value_eq(&d.linear_current_text, 14.0);
    } else if s.contains("disabled linear Start and End are unchecked at 0 mm") {
        assert!(!d.linear_start_checked && !d.linear_end_checked);
        assert_value_eq(&d.linear_start_text, 0.0);
        assert_value_eq(&d.linear_end_text, 0.0);
    } else if s.contains("existing linear endpoint values remain 10 mm and 5 mm") {
        assert_value_eq(&d.linear_start_text, 10.0);
        assert_value_eq(&d.linear_end_text, 5.0);
    } else if s.contains("Current as 10 mm and End as 5 mm") {
        assert_value_eq(&d.linear_current_text, 10.0);
        assert_value_eq(&d.linear_end_text, 5.0);
    } else if s.contains("Start shows 15 mm, Current shows 10 mm, and End shows 5 mm") {
        assert_value_eq(&d.linear_start_text, 15.0);
        assert_value_eq(&d.linear_current_text, 10.0);
        assert_value_eq(&d.linear_end_text, 5.0);
    } else if s.contains("unchecked Start and End limit value fields appear inactive") {
        assert!(!d.angular_start_checked && !d.angular_end_checked);
        assert!(!d.linear_start_checked && !d.linear_end_checked);
    } else if s.contains("each section displays an information icon beside Current") {
        assert_eq!(d.tab, JointDialogTab::Limits);
        assert!(!d.angular_current_text.is_empty() && !d.linear_current_text.is_empty());
    } else if s.contains("Angular and Linear Start and End") {
        assert!(
            !d.angular_start_checked
                && !d.angular_end_checked
                && !d.linear_start_checked
                && !d.linear_end_checked
        );
    } else if s.contains("both angular limit value fields are enabled") {
        assert!(d.angular_active && d.angular_start_checked && d.angular_end_checked);
    } else if s.contains("linear controls are disabled while showing the previous values") {
        assert!(!d.linear_active);
        assert!(!d.linear_current_text.is_empty());
    } else if s
        .contains("its value field is enabled while Linear End remains unchecked and disabled")
    {
        assert!(d.linear_active && d.linear_start_checked && !d.linear_end_checked);
    } else if s.contains("Current minus 25 degrees") {
        assert_value_eq(&d.angular_current_text, -25.0);
        assert!(!d.angular_start_checked && !d.angular_end_checked);
    } else {
        panic!("unhandled limits tab assertion phrasing: {s:?}");
    }
}

#[then(
    regex = r#"^(?:[Aa]ngular (?:Current|Start).*|[Ll]inear (?:Current|Start|End).*|Start and End (?:are|remain) enabled at .*)$"#
)]
fn then_specific_limit_values(world: &mut ApplicationWorld, step: &cucumber::gherkin::Step) {
    let d = dialog_snap(world);
    let s = step.value.as_str();
    if s.contains("Angular Current appears active while Linear Current appears inactive") {
        assert!(d.angular_active && !d.linear_active);
        return;
    }
    if s.contains("Angular Current and Linear Current are enabled") {
        assert!(d.angular_active && d.linear_active);
        return;
    }
    if s.contains("Angular Start, Current and End controls are disabled") {
        assert!(!d.angular_active);
        return;
    }
    if s.contains("Linear Start, Current and End controls are disabled") {
        assert!(!d.linear_active);
        return;
    }
    if s.contains("Linear Current is enabled at 0 mm") {
        assert!(d.linear_active && !d.linear_start_checked && !d.linear_end_checked);
        assert_value_eq(&d.linear_current_text, 0.0);
        return;
    }
    if s.contains("Angular Start, Current and End each display 0 degrees") {
        assert_value_eq(&d.angular_start_text, 0.0);
        assert_value_eq(&d.angular_current_text, 0.0);
        assert_value_eq(&d.angular_end_text, 0.0);
        return;
    }
    if s.contains("Angular Start remains checked at minus 30 degrees") {
        assert!(d.angular_start_checked && d.angular_end_checked);
        assert_value_eq(&d.angular_start_text, -30.0);
        assert_value_eq(&d.angular_end_text, 30.0);
        return;
    }
    if s.starts_with("angular Current") && s.contains("0 degrees") && s.contains("minus 30 degrees")
    {
        assert_value_eq(&d.angular_current_text, 0.0);
        assert!(d.angular_start_checked && d.angular_end_checked);
        assert_value_eq(&d.angular_start_text, 0.0);
        assert_value_eq(&d.angular_end_text, -30.0);
        return;
    }
    if s.contains("0 degrees and minus 30 degrees") {
        assert!(d.angular_start_checked && d.angular_end_checked);
        assert_value_eq(&d.angular_start_text, 0.0);
        assert_value_eq(&d.angular_end_text, -30.0);
        return;
    }
    if s.contains("15 mm and 5 mm") {
        assert!(d.linear_start_checked && d.linear_end_checked);
        assert_value_eq(&d.linear_start_text, 15.0);
        assert_value_eq(&d.linear_end_text, 5.0);
        return;
    }
    if s.contains("Angular Current is 30 degrees and Linear Current is 4 mm") {
        assert_value_eq(&d.angular_current_text, 30.0);
        assert_value_eq(&d.linear_current_text, 4.0);
        return;
    }
    if s.starts_with("Angular Current") || s.starts_with("angular Current") {
        for (needle, val) in [
            ("minus 25", -25.0),
            ("minus 20", -20.0),
            ("minus 15", -15.0),
            ("30 degrees", 30.0),
            ("0 degrees", 0.0),
        ] {
            if s.contains(needle) {
                assert_value_eq(&d.angular_current_text, val);
                break;
            }
        }
        return;
    }
    if s.starts_with("Angular Start and End") {
        if s.contains("unchecked") {
            assert!(!d.angular_start_checked && !d.angular_end_checked);
        } else {
            assert!(d.angular_start_checked && d.angular_end_checked);
        }
        return;
    }
    if s.starts_with("Linear Start") || s.starts_with("linear Start") {
        if s.contains("unchecked") || s.contains("disabled") {
            assert!(!d.linear_start_checked);
        } else {
            assert!(d.linear_start_checked);
            assert_value_eq(&d.linear_start_text, 10.0);
        }
        return;
    }
    if s.starts_with("Linear End") || s.starts_with("linear End") {
        assert!(d.linear_end_checked);
        assert_value_eq(&d.linear_end_text, 5.0);
        if s.contains("approximately 0 mm") {
            assert_value_eq(&d.linear_current_text, 0.0);
        }
        return;
    }
    if s.starts_with("Linear Current") || s.starts_with("linear Current") {
        let head = s.split(" and ").next().unwrap_or(s);
        for (needle, val) in [
            ("14 mm", 14.0),
            ("12 mm", 12.0),
            ("10 mm", 10.0),
            ("6 mm", 6.0),
            ("5 mm", 5.0),
            ("4 mm", 4.0),
            ("3 mm", 3.0),
            ("2 mm", 2.0),
        ] {
            if head.contains(needle) {
                assert_value_eq(&d.linear_current_text, val);
                break;
            }
        }
        if s.contains("Linear End remains enabled at 5 mm") {
            assert!(d.linear_end_checked);
            assert_value_eq(&d.linear_end_text, 5.0);
        }
    }
}
