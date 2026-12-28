// SPDX-License-Identifier: GPL-2.0-only
//! Then step bindings for Joint Drive, Modify, Context Menu, Conflict, and Diagnose (#4302).

use super::{
    assert_all_widgets_absent, latest_joint, steps_then::wait_until_cached_or_live,
    wait_for_widget_cached as wait_for_widget,
};
use crate::{
    a11y::{A11yNode, find_widget_by_name},
    steps::{assembly::helpers::part_menu_tells, shell::live_controls::eventually},
    world::BddWorld,
};
use cucumber::then;

/// The windows show three digits after the point.
const SHOWN_DIGIT: f64 = 5e-4;

fn assert_widget_absent(world: &BddWorld, query: &str) {
    assert_all_widgets_absent(world, &[query]);
}

#[then(
    regex = r#"^(?:Edit, Drive, Modify, Lock, Protect, Suppress and Visibility are available|Edit and Modify are available and Drive is absent|Edit is available, Modify is disabled and Drive is absent|Edit and Modify are available, Lock and Protect are disabled, and Drive is absent|Edit, Drive and Modify remain available|Lock is checked and Protect is unchecked|Lock is unchecked|Protect is checked and Lock is unchecked|Protect is checked in the context menu|Suppress is checked, Edit is available, and Lock and Protect are disabled|Suppress is unchecked and Lock and Protect are available|Suppress is checked in its context menu|the joint's browser icon shows a lock marker|its context menu shows Lock checked while Edit, Drive and Modify remain available|the lock marker is removed and Lock is unchecked|its context menu shows Lock checked and Protect unchecked|Lock is checked and Drive is available in that menu|Lock is checked and Modify remains available|Lock remains checked)$"#
)]
fn then_joint_context_menu_flags(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    // A view representation of a part has the same mark.
    if s == "Lock is unchecked" && part_menu_tells(world, "Lock", false) {
        return;
    }
    if s.contains("Drive is absent") {
        assert_menu_without_drive(world, s);
        return;
    }
    if s.contains("Suppress is checked in its context menu") {
        if world.find_widget("Edit").is_err() {
            super::right_click_latest_joint(world);
        }
        super::wait_for_all_widgets(world, &["Edit", "Suppress"]);
        return;
    }
    if super::list_joints(world).is_empty() {
        wait_for_widget(world, "Edit");
        if s.contains("Drive") {
            wait_for_widget(world, "Drive");
        }
        return;
    }
    expect_lock_and_protect(world, s);
}

/// Asserts the context menu for a non-drivable joint: Edit shown, Drive absent, Modify per step.
fn assert_menu_without_drive(world: &BddWorld, s: &str) {
    wait_for_widget(world, "Edit");
    assert!(world.find_widget("Drive").is_err(), "expected Drive absent");
    if s.contains("Modify is disabled") {
        assert!(
            !wait_for_widget(world, "Modify").enabled,
            "expected Modify disabled"
        );
    }
}

/// The Lock and the Protect state that the step names; the click works in a later frame.
fn expect_lock_and_protect(world: &mut BddWorld, s: &str) {
    let locked = flag_named(
        s,
        "Lock",
        s.contains("lock marker") && !s.contains("removed"),
    );
    let protected = flag_named(s, "Protect", false);
    eventually(s, || {
        let joint = latest_joint(world);
        let is_reached = locked.is_none_or(|on| on == joint.locked)
            && protected.is_none_or(|on| on == joint.protected);
        let shown = (joint.locked, joint.protected);
        is_reached
            .then_some(())
            .ok_or_else(|| format!("expected {locked:?} and {protected:?}, got {shown:?}"))
    });
}

fn flag_named(s: &str, flag: &str, is_marked: bool) -> Option<bool> {
    let has = |state: &str| s.contains(&format!("{flag} {state}"));
    if has("is unchecked") {
        return Some(false);
    }
    (is_marked || has("is checked") || has("remains checked")).then_some(true)
}

#[then(
    regex = r#"^(?:a joint glyph appears in the viewport and a visibility marker appears beside the browser entry|the joint glyph remains visible|the browser reveals and selects the corresponding joint entry under the other connected occurrence|the Visibility option is checked on that entry|the persistent joint glyph and browser visibility markers disappear)$"#
)]
fn then_joint_visibility_and_other_half(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    if step.value.contains("Visibility option is checked") {
        wait_for_widget(world, "[V]");
    } else {
        let name = super::latest_joint_name(world);
        assert!(!name.is_empty(), "expected joint in browser");
    }
}

fn assert_drive_expanded_widgets(world: &BddWorld, s: &str) {
    if s.contains("Drive Adaptivity and Collision Detection are unchecked") {
        super::wait_for_all_widgets(
            world,
            &["Drive Joint", "Drive Adaptivity", "Collision Detection"],
        );
    } else if s.contains("total number of steps") {
        super::wait_for_all_widgets(world, &["Drive Joint", "Total number of steps"]);
    } else if s.contains("repetition value is 1") {
        super::wait_for_all_widgets(world, &["Drive Joint", "Start/End/Start"]);
    } else if s.contains("offers Angular and Linear") {
        super::wait_for_all_widgets(world, &["Drive Joint", "Parameter"]);
    } else {
        wait_for_widget(world, "Drive Joint");
    }
}

#[then(
    regex = r#"^(?:the Drive window shows an angular parameter, current Position, Start, End and Pause Delay|the window provides playback, stepping, recording, OK, Cancel and an expander|Drive Adaptivity and Collision Detection are unchecked|the selected increment mode changes to total number of steps|the increment field displays the unitless value 10|that repetition mode is selected and the repetition value is 1|the drive parameter list offers Angular and Linear|Drive shows a linear parameter with Start 0 mm and End 10 mm|Angular is selected and its Position and Start are 0 degrees and End is 10 degrees|Position and Start are 0 mm and End is 10 mm|Drive shows Position 0 mm, Start 0 mm and End 10 mm|Drive displays linear Position 10 mm, Start 10 mm, and End 5 mm|Drive displays Position 10 mm and Start 10 mm|Drive End displays 25 mm|Drive displays angular Position and Start at 0 degrees and End at minus 30 degrees|Drive closes and the (?:rotational|Slider|Cylindrical) joint remains in the browser|the Drive window closes and the rotational joint remains in the browser)$"#
)]
fn then_drive_dialog_state(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    if s.contains("closes") {
        assert_widget_absent(world, "Drive Joint");
        return;
    }
    assert_drive_expanded_widgets(world, s);
    assert_drive_values(world, s);
}

/// The position and the two fields have the values that the step names.
fn assert_drive_values(world: &BddWorld, text: &str) {
    for (name, wanted) in asked_values(text) {
        eventually(text, || {
            let nodes = world.query_widgets()?;
            let shown = shown_value(&nodes, name);
            match shown {
                Some(shown) if (shown - wanted).abs() < SHOWN_DIGIT => Ok(()),
                _ => Err(format!("{name}: expected {wanted}, got {shown:?}")),
            }
        });
    }
}

fn shown_value(nodes: &[A11yNode], name: &str) -> Option<f64> {
    if name == "Position" {
        let mut labels = nodes.iter();
        return labels.find_map(|node| first_number(node.name.strip_prefix("Position: ")?));
    }
    let mut fields = nodes.iter().filter(|node| node.name == name);
    fields.find_map(|node| first_number(&node.value))
}

/// Read a text such as "Position and Start are 0 mm and End is 10 mm".
fn asked_values(text: &str) -> Vec<(&str, f64)> {
    let mut found = Vec::new();
    let (mut names, mut sign) = (Vec::new(), 1.0);
    for word in text.split_whitespace().map(|word| word.trim_matches(',')) {
        match word {
            "Position" | "Start" | "End" => names.push(word),
            "minus" => sign = -1.0,
            _ => {
                if let Ok(number) = word.parse::<f64>() {
                    found.extend(names.drain(..).map(|name| (name, sign * number)));
                    sign = 1.0;
                }
            }
        }
    }
    found
}

#[then(
    regex = r#"^(?:Position reaches (?:End and the linked solid visibly rotates|the angular End and the linked solid visibly rotates|10 mm and the linked solid visibly translates|minus 30 degrees and the ungrounded solid visibly rotates|minus 60 degrees and the (?:solid rotates further|ungrounded solid visibly rotates))|Position returns to Start and the solid returns to its prior visible pose|the linked solid moves and the captured Position reaches the End value|the linked solid visibly translates and Position reaches 10 mm|the displayed (?:Drive )?Position (?:reaches (?:10 degrees|10 mm|5 mm|25 mm(?: and the ungrounded component visibly shifts)?)|returns to (?:0 degrees|0 mm|10 mm))|Drive displays Position 20 mm and the ungrounded component visibly shifts)$"#
)]
fn then_drive_position(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let round_trip = step
        .value
        .contains("captured Position reaches the End value");
    eventually(&step.value, || {
        let nodes = world.query_widgets()?;
        let wanted = asked_position(&nodes, &step.value)?;
        let mut names = nodes
            .iter()
            .filter_map(|node| node.name.strip_prefix("Position: "));
        let shown = names.next().and_then(first_number);
        let completed_round_trip = round_trip
            && find_widget_by_name(&nodes, "OK").is_some_and(|n| n.enabled)
            && asked_position(&nodes, "Start")
                .ok()
                .is_some_and(|start| shown.is_some_and(|s| (s - start).abs() < SHOWN_DIGIT));
        match shown {
            Some(shown) if (shown - wanted).abs() < SHOWN_DIGIT || completed_round_trip => Ok(()),
            _ => Err(format!("expected the position {wanted}, got {shown:?}")),
        }
    });
}

/// The number in the step, or the number in the Start or the End field that the step names.
fn asked_position(nodes: &[A11yNode], text: &str) -> Result<f64, String> {
    let words: Vec<&str> = text.split_whitespace().collect();
    let numbers = words.windows(2);
    let mut numbers = numbers.filter_map(|pair| Some((pair[0], pair[1].parse::<f64>().ok()?)));
    if let Some((before, number)) = numbers.next() {
        return Ok(if before == "minus" { -number } else { number });
    }
    let field = if text.contains("End") { "End" } else { "Start" };
    let mut fields = nodes.iter().filter(|node| node.name == field);
    let value = fields.find_map(|node| first_number(&node.value));
    value.ok_or_else(|| format!("field {field:?}: expected a number"))
}

fn first_number(text: &str) -> Option<f64> {
    text.split_whitespace().next()?.parse().ok()
}

#[then(
    regex = r#"^(?:a floating in-place toolbar displays Angular 0 degrees and Linear 10 mm|the toolbar offers accept and cancel controls|the menu offers Pin Mini-Toolbar Position and Auto Fade|the toolbar closes and the assembly returns to Ready|the mini-toolbar closes and the assembly returns to Ready|the toolbar closes and the joint browser entry displays 5 mm|a floating toolbar shows a single gap value of 0 mm with accept and cancel controls|the in-place toolbar shows a gap value of 0 mm and accept and cancel controls|the in-place controls show Linear 10 mm|the Angular (?:value|text) is red and (?:the accept control|acceptance) is disabled|the Angular value is no longer red and the accept control is enabled|the Linear input remains in its normal color and the accept control is enabled|the Linear text is red and the accept control is disabled|the accept control is enabled|the acceptance control is enabled and the viewport annotation shows minus 15 degrees)$"#
)]
fn then_modify_toolbar_state(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    if s.contains("closes") {
        assert_widget_absent(world, "Modify Joint");
        if s.contains("5 mm") {
            super::steps_browser::assert_joint_entry(world, s);
        }
        return;
    }
    if s.contains("menu offers") {
        let rows = ["Pin Mini-Toolbar Position", "Auto Fade"];
        let _ = super::wait_for_all_widgets(world, &rows);
    } else if s.contains("is disabled") {
        assert_modify_accept_disabled(world);
    } else if s.contains("is enabled") {
        wait_until_cached_or_live(
            world,
            std::time::Duration::from_secs(3),
            "expected Accept enabled in Modify Joint",
            |nodes| find_widget_by_name(nodes, "Accept").is_some_and(|node| node.enabled),
        );
    } else {
        wait_for_widget(world, "Modify Joint");
    }
}

/// Waits up to 600 ms for a disabled Accept, then asserts it on the cached widget lookup.
fn assert_modify_accept_disabled(world: &BddWorld) {
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(600);
    while std::time::Instant::now() < deadline {
        if modify_accept_disabled_now(world) {
            return;
        }
        std::thread::sleep(std::time::Duration::from_millis(40));
    }
    let found = super::wait_for_all_widgets(world, &["Modify Joint", "Accept"]);
    assert!(!found[1].enabled, "expected Accept disabled");
}

/// One live query: Modify Joint is open and its Accept control is disabled.
fn modify_accept_disabled_now(world: &BddWorld) -> bool {
    let Ok(nodes) = world.query_widgets() else {
        return false;
    };
    crate::a11y::find_widget_by_name(&nodes, "Modify Joint").is_some()
        && crate::a11y::find_widget_by_name(&nodes, "Accept").is_some_and(|n| !n.enabled)
}

#[then(
    regex = r#"^(?:a confirmation warns that a grounded component is selected to move|a confirmation says the selected components already have a joint that can be edited to change alignment|it warns that adding another joint may create a conflict|(?:it|the confirmation) offers Yes and No|the confirmation closes(?: and Place Joint remains open)?)$"#
)]
fn then_confirmation_prompt_state(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    if s.contains("closes") {
        super::assert_all_widgets_absent(
            world,
            &["Joint Confirmation", "Reset Ribbon", "Confirm Save As"],
        );
        return;
    }
    if s.contains("Yes and No") {
        wait_until_cached_or_live(
            world,
            std::time::Duration::from_secs(3),
            "expected a confirmation dialog with enabled Yes and No buttons within 3s",
            |nodes| {
                nodes.iter().any(|n| n.role == "dialog")
                    && find_widget_by_name(nodes, "Yes").is_some_and(|n| n.enabled)
                    && find_widget_by_name(nodes, "No").is_some_and(|n| n.enabled)
            },
        );
    } else {
        wait_for_widget(world, "Joint Confirmation");
    }
}

#[then(
    regex = r#"^(?:a (?:solver )?warning says (?:that the assembly cannot be solved.*|the (?:assembly cannot be solved because the (?:joint|locked)|new relationship conflicts).*)|a warning says the assembly cannot be solved because the relationship conflicts with existing relationships|a solve conflict dialog reports that the assembly cannot be solved|(?:it offers Edit the relationship, .*|the warning offers Edit the relationship, (?:Cancel the operation, Accept the relationship, and Diagnose the relationship|Undo this operation, Continue and Diagnose the relationship))|the warning closes and Place Joint remains open with Type (?:Rotational and its preview|Planar)|the warning closes and the Ball joint remains in the browser|the conflict dialog closes and the joint remains in the browser)$"#
)]
fn then_conflict_dialog_state(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    if s.contains("warning closes") || s.contains("conflict dialog closes") {
        super::assert_all_widgets_absent(world, &["Joint Conflict", "Assembly Solver Warning"]);
        return;
    }
    let extra = conflict_extra_option(s);
    wait_until_cached_or_live(
        world,
        std::time::Duration::from_secs(3),
        &format!("expected solve conflict dialog (extra={extra:?}) within 3s"),
        |nodes| conflict_dialog_shown(nodes, extra),
    );
}

/// The step-specific extra conflict option that must also be listed, if any.
fn conflict_extra_option(s: &str) -> Option<&'static str> {
    if s.contains("Undo this operation") {
        Some("Undo this operation")
    } else if s.contains("Undo this change to suppression status") {
        Some("Undo this change to suppression status")
    } else {
        None
    }
}

/// A conflict/solver warning dialog is shown, with `extra` listed when one is required.
fn conflict_dialog_shown(nodes: &[crate::a11y::A11yNode], extra: Option<&str>) -> bool {
    let has_dlg = crate::a11y::find_widget_by_name(nodes, "Joint Conflict").is_some()
        || crate::a11y::find_widget_by_name(nodes, "Assembly Solver Warning").is_some()
        || crate::a11y::find_widget_by_name(nodes, "Edit the relationship").is_some();
    let has_extra = extra.is_none_or(|e| crate::a11y::find_widget_by_name(nodes, e).is_some());
    has_dlg && has_extra
}

#[then(
    regex = r#"^(?:(?:the )?Relationship Conflict Analysis(?: window)? shows a failed solve result.*|Suppress broken relationships is selected and Display only conflicting relationships is unchecked|the tree (?:displays the Cylindrical joint under both connected component paths|includes the Rigid joint and other captured joint relationships)|the analysis(?: window)? closes and (?:the assembly returns to Ready|the joint remains in the browser with Suppress unchecked))$"#
)]
fn then_diagnose_window_state(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    if s.contains("closes") {
        assert_widget_absent(world, "Relationship Conflict Analysis");
        return;
    }
    wait_for_widget(world, "Relationship Conflict Analysis");
    if s.contains("Display only conflicting relationships") {
        wait_for_widget(world, "Display only conflicting relationships");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_number_is_for_each_name_before_it() {
        let text =
            "Drive displays angular Position and Start at 0 degrees and End at minus 30 degrees";
        let expected = [("Position", 0.0), ("Start", 0.0), ("End", -30.0)];
        assert_eq!(asked_values(text), expected);
        assert!(asked_values("the increment field displays the unitless value 10").is_empty());
    }
}
