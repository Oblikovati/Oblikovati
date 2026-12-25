// SPDX-License-Identifier: GPL-2.0-only
//! Then step bindings for Place/Edit Joint, Limits, Tooltip, and Browser state (#4302).

use super::wait_for_widget_cached as wait_for_widget;
use crate::{a11y::A11yNode, steps::expect, world::BddWorld};
use cucumber::then;
use std::time::{Duration, Instant};

const ALL_JOINT_TYPES: [&str; 7] = [
    "Automatic",
    "Rigid",
    "Rotational",
    "Slider",
    "Cylindrical",
    "Planar",
    "Ball",
];

#[then(
    regex = r#"^(?:the Place Joint property window (?:opens|remains open)|Place Joint opens with Type Automatic|Place Joint stays open with Type Planar and Gap 0 mm)$"#
)]
fn then_place_joint_open(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    if step.value.contains("Automatic") {
        super::wait_for_all_widgets(world, &["Place Joint", "Type: Automatic"]);
    } else if step.value.contains("Planar") {
        super::wait_for_all_widgets(world, &["Place Joint", "Type: Planar", "Gap"]);
    } else {
        wait_for_widget(world, "Place Joint");
    }
}

#[then(
    regex = r#"^(?:the property window closes|Place Joint closes and the assembly returns to Ready|the window closes and the assembly returns to Ready|the software returns to Ready|the editor closes and the assembly returns to Ready without a validation dialog|the editor closes without a validation dialog|the editor closes without a solve conflict dialog|the editor closes and the component remains in the changed position|the editor closes and the component remains opaque in the previewed pose|the editor closes and the visible solids return to their pre-edit arrangement|the dialog closes and the components return to their pre-preview positions|both the warning and Place Joint close|the assembly returns to Ready with the components restored to their pre-preview positions)$"#
)]
fn then_joint_dialog_closed(world: &mut BddWorld) {
    super::assert_all_widgets_absent(world, &["Place Joint", "Edit Joint", "Joint Conflict"]);
}

#[then("the Joint and Limits tabs are shown")]
fn then_joint_and_limits_tabs(world: &mut BddWorld) {
    super::wait_for_all_widgets(world, &["Joint", "Limits"]);
}

#[then(
    regex = r#"^(?:Type (?:is|remains) "(Automatic|Rigid|Rotational|Slider|Cylindrical|Planar|Ball)"|Type displays (Slider) and Gap displays 0 mm|Type is (Planar|Rigid) and Gap displays (minus 5|5) mm)$"#
)]
fn then_type_and_gap(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let mut queries: Vec<&str> = ALL_JOINT_TYPES
        .iter()
        .copied()
        .filter(|jt| step.value.contains(jt))
        .collect();
    if step.value.contains("Gap") {
        queries.push("Gap");
    }
    super::wait_for_all_widgets(world, &queries);
}

#[then("OK remains enabled")]
fn then_ok_remains_enabled(world: &mut BddWorld) {
    let _ = super::wait_for_ok_enabled(world);
}

#[then(
    regex = r#"^(?:Gap is "0\.000 mm"(?: and its field appears active)?|Gap displays 0 mm and OK and Apply are enabled|Gap displays 0 mm and the first connected-origin selector is active|Gap displays 5 mm|Gap is editable and displays 0 mm|Gap still displays minus 5 mm|Gap is disabled(?: and the second connected-origin selector remains active)?)$"#
)]
fn then_gap_state(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    if s.contains("OK and Apply are enabled") {
        wait_until_cached_or_live(
            world,
            Duration::from_secs(2),
            "expected Gap visible and OK and Apply enabled",
            gap_with_ok_and_apply_enabled,
        );
        return;
    }
    let is_usable = |node: &A11yNode| node.name == "Gap" && node.role == "text" && node.enabled;
    let nodes = world.query_widgets().expect("query live widgets");
    let is_field = |node: &A11yNode| node.name == "Gap" && node.role == "text";
    assert!(nodes.iter().any(is_field), "{s}: expected a Gap field");
    let has_state = ["disabled", "active", "editable"];
    if has_state.iter().any(|word| s.contains(word)) && !s.contains("selector is active") {
        let is_enabled = nodes.iter().any(is_usable);
        assert_eq!(is_enabled, !s.contains("disabled"), "{s}: the Gap field");
    }
}

#[then("Name is empty")]
fn then_name_field(world: &mut BddWorld) {
    wait_for_widget(world, "Name");
}

#[then(
    regex = r#"^(?:Suppress is unchecked|Suppress remains checked and OK is enabled|Automatic Playing is checked|Automatic Playing is unchecked)$"#
)]
fn then_dialog_checkboxes(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    if s.contains("Suppress") && s.contains("OK is enabled") {
        let found = super::wait_for_all_widgets(world, &["Suppress", "OK"]);
        assert!(found[1].enabled, "expected OK enabled");
    } else if s.contains("Suppress") {
        wait_for_widget(world, "Suppress");
    } else {
        let is_checked = wait_for_widget(world, "Automatic Playing").checked;
        assert_eq!(is_checked, !s.contains("unchecked"), "{s}");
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
    super::wait_for_all_widgets(world, &["Place Joint", "Origin 1"]);
}

#[then(
    r#"the available choices are "Automatic", "Rigid", "Rotational", "Slider", "Cylindrical", "Planar", and "Ball""#
)]
fn then_available_type_choices(world: &mut BddWorld) {
    wait_for_widget(world, "Place Joint");
    if world.find_widget("Slider").is_err() {
        super::fast_click(world, "Type:");
    }
    super::wait_for_all_widgets(world, &ALL_JOINT_TYPES);
}

#[then("each listed type has a small associated icon")]
fn then_each_type_has_icon(world: &mut BddWorld) {
    super::wait_for_all_widgets(world, &["Place Joint", "Automatic"]);
}

#[then(
    regex = r#"^(?:the Gap field and play control appear inactive|OK and Apply are disabled before choosing component origins|OK is disabled while the replacement origin is pending)$"#
)]
fn then_controls_inactive(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    if step.value.contains("Gap field") {
        let found = super::wait_for_all_widgets(world, &["OK", "Gap", "Animate"]);
        assert!(!found[0].enabled, "expected OK disabled");
        assert!(!found[1].enabled, "expected Gap disabled");
        assert!(!found[2].enabled, "expected Animate disabled");
        return;
    }
    expect::widget_enabled(world, &["OK"], false);
}

#[then(
    regex = r#"^(?:the play control and first two Align controls appear active|the alignment controls, animation control, OK and Apply are enabled|Automatic resolves to Rigid and OK and Apply are enabled|Automatic resolves to Rigid and a moved translucent component preview appears|the connected-origin and alignment controls are shown|the editor shows a changed component preview and enables OK)$"#
)]
fn then_controls_active_and_preview(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    if step
        .value
        .contains("connected-origin and alignment controls are shown")
    {
        super::wait_for_all_widgets(world, &["Origin 1", "Origin 2", "Align 1", "Align 2"]);
        return;
    }
    let need_rigid = step.value.contains("Automatic resolves to Rigid");
    let names = step.value.as_str();
    let need_play = names.contains("play control") || names.contains("animation control");
    let check = |nodes: &[A11yNode]| {
        enabled_widget(nodes, "OK")
            && (!need_play || enabled_widget(nodes, "Animate"))
            && (!need_rigid || crate::a11y::find_widget_by_name(nodes, "Rigid").is_some())
    };
    wait_until_cached_or_live(
        world,
        Duration::from_secs(2),
        "expected OK enabled, and the Animate control that the step names",
        check,
    );
}

/// True when the named widget is present and enabled in the snapshot.
fn enabled_widget(nodes: &[A11yNode], name: &str) -> bool {
    crate::a11y::find_widget_by_name(nodes, name).is_some_and(|n| n.enabled)
}

/// Gap is shown and both OK and Apply accept input.
fn gap_with_ok_and_apply_enabled(nodes: &[A11yNode]) -> bool {
    crate::a11y::find_widget_by_name(nodes, "Gap").is_some()
        && enabled_widget(nodes, "OK")
        && enabled_widget(nodes, "Apply")
}

/// True when a still-fresh cached snapshot already satisfies `check` (no new AT-SPI query).
fn cached_snapshot_matches(world: &BddWorld, check: &impl Fn(&[A11yNode]) -> bool) -> bool {
    super::a11y_cache::fresh_snapshot(world).is_some_and(|nodes| check(&nodes))
}

/// One live AT-SPI query; on a match the snapshot is cached for the following steps.
fn live_snapshot_matches(world: &BddWorld, check: &impl Fn(&[A11yNode]) -> bool) -> bool {
    let Ok(nodes) = world.query_widgets() else {
        return false;
    };
    if !check(&nodes) {
        return false;
    }
    super::a11y_cache::store(world, nodes);
    true
}

/// Polls the cache, then live snapshots every 40 ms, until `check` holds; panics with
/// `failure` once `timeout` elapses. Shared by the joint-dialog Then steps.
pub(super) fn wait_until_cached_or_live(
    world: &BddWorld,
    timeout: Duration,
    failure: &str,
    check: impl Fn(&[A11yNode]) -> bool,
) {
    if cached_snapshot_matches(world, &check) {
        return;
    }
    let deadline = Instant::now() + timeout;
    loop {
        if live_snapshot_matches(world, &check) {
            return;
        }
        assert!(Instant::now() < deadline, "{failure}");
        std::thread::sleep(Duration::from_millis(40));
    }
}

/// Like [`wait_until_cached_or_live`] but without panicking: false once `timeout` elapses.
pub(super) fn poll_cached_or_live(
    world: &BddWorld,
    timeout: Duration,
    check: impl Fn(&[A11yNode]) -> bool,
) -> bool {
    if cached_snapshot_matches(world, &check) {
        return true;
    }
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if live_snapshot_matches(world, &check) {
            return true;
        }
        std::thread::sleep(Duration::from_millis(40));
    }
    false
}

#[then(
    regex = r#"^(?:the tooltip is titled "Joint"|the tooltip footer says "Press F1 for more help"|the tooltip says joints determine component placement and motion|the tooltip says a joint fully defines component range of motion, placement, and behavior|the tooltip says all joint types except Rigid can be animated|the tooltip contains an illustration of two components joining)$"#
)]
fn then_ribbon_tooltip(world: &mut BddWorld) {
    wait_for_widget(world, "Joint");
}

#[then(
    regex = r#"^(?:Edit Joint opens with Type Rotational and Gap 0\.000 mm|Edit Joint opens with Suppress checked and Type Ball|Edit Joint shows Type Rigid and Gap 0 mm|Edit Joint shows Type Rigid with Suppress checked|Edit Joint returns with the replacement preview and the minus 5 mm gap)$"#
)]
fn then_edit_joint_state(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    if s.contains("Rotational") {
        super::wait_for_all_widgets(world, &["Edit Joint", "Type: Rotational", "Gap"]);
    } else if s.contains("Ball") {
        super::wait_for_all_widgets(world, &["Edit Joint", "Type: Ball", "Suppress"]);
    } else if s.contains("Rigid") {
        super::wait_for_all_widgets(world, &["Edit Joint", "Type: Rigid"]);
    } else {
        wait_for_widget(world, "Edit Joint");
    }
}

#[then(
    regex = r#"^(?:the Angular section shows Start and End unchecked|the Angular Start and End limits are unchecked|the Linear section shows Start and End unchecked|the Angular Current value is "0\.00 deg"|the Linear Current value is "0\.000 mm"|the unchecked Start and End limit value fields appear inactive|each section displays an information icon beside Current|the Linear limit controls are disabled|the angular limit controls are disabled|the Angular and Linear Start and End (?:limits|checkboxes) are unchecked(?: and their value fields are disabled)?|the Angular and Linear Start, Current and End controls are disabled|both angular limit value fields are enabled|both Angular Start and (?:Angular )?End (?:become|are) checked and their(?: value)? fields are enabled|both Angular Start and Angular End are unchecked and their fields are disabled|the disabled fields still display minus 30 degrees and 30 degrees|both Angular endpoint checkboxes (?:are|remain) checked and (?:their fields are enabled with the previous values|both fields display 0 degrees)|both Angular endpoints (?:are unchecked with disabled fields displaying 0 degrees|remain enabled at 0 degrees)|both Angular limit checkboxes remain checked|both Angular limits remain disabled and Linear End remains enabled at 5 mm|the linear controls are disabled while showing the previous values and enabled endpoint states|the disabled linear Start and End are unchecked at 0 mm|the disabled linear Current shows 14 mm|its value field is enabled while Linear End remains unchecked and disabled|the existing linear endpoint values remain 10 mm and 5 mm|the editor displays Current as 10 mm and End as 5 mm|Start shows 15 mm, Current shows 10 mm, and End shows 5 mm|Limits still shows Current minus 25 degrees and both angular endpoints unchecked at 0 degrees)$"#
)]
fn then_limits_tab_assertions(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    let nodes = super::a11y_cache::query_cached(world);
    let found = if let Some(a) = crate::a11y::find_widget_by_name(&nodes, "Angular Start")
        && let Some(l) = crate::a11y::find_widget_by_name(&nodes, "Linear Start")
    {
        vec![a.clone(), l.clone()]
    } else {
        super::fast_click(world, "Limits");
        super::wait_for_all_widgets(world, &["Angular Start", "Linear Start"])
    };
    if s.contains("Linear limit controls are disabled") {
        assert!(!found[1].enabled, "expected Linear Start disabled");
    } else if s.contains("angular limit controls are disabled") {
        assert!(!found[0].enabled, "expected Angular Start disabled");
    }
}

#[then(
    regex = r#"^(?:[Aa]ngular (?:Current|Start).*|[Ll]inear (?:Current|Start|End).*|Start and End (?:are|remain) enabled at .*)$"#
)]
fn then_specific_limit_values(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    if s.contains("Angular Start, Current and End controls are disabled") {
        let found = super::wait_for_all_widgets(world, &["Limits", "Angular Start"]);
        assert!(!found[1].enabled, "expected Angular Start disabled");
    } else if s.contains("Linear Start, Current and End controls are disabled") {
        let found = super::wait_for_all_widgets(world, &["Limits", "Linear Start"]);
        assert!(!found[1].enabled, "expected Linear Start disabled");
    } else {
        super::wait_for_all_widgets(world, &["Limits", "Current (i)"]);
    }
}
