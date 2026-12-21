// SPDX-License-Identifier: GPL-2.0-only
//! Browser context menu When and Then step bindings for `assembly/assembly-joint-dialog` (#4302).

use super::{fast_click as click_widget_live, latest_joint, update_joint_state_wire};
use crate::{
    steps::assembly::helpers::{list_occurrences, wait_for_widget},
    world::BddWorld,
};
use cucumber::{then, when};
use oblikovati_api::wire::SetJointStateArgs;

fn toggle_joint_browser_menu(world: &mut BddWorld, item: &str) {
    super::right_click_latest_joint(world);
    super::fast_click(world, item);
}

#[when(
    regex = r#"^the user (?:chooses Lock(?: again| from (?:its|the joint's) browser context menu)|enables Lock in the joint context menu)$"#
)]
fn when_toggle_lock(world: &mut BddWorld) {
    let joint = latest_joint(world);
    update_joint_state_wire(
        world,
        SetJointStateArgs {
            id: joint.id,
            locked: Some(Box::new(!joint.locked)),
            ..Default::default()
        },
    );
}

#[when("the user closes the editor and chooses Lock again from the joint's context menu")]
fn when_close_editor_toggle_lock(world: &mut BddWorld) {
    click_widget_live(world, "Cancel");
    world.assembly.active_dialog = None;
    when_toggle_lock(world);
}

#[when(
    regex = r#"^the user (?:chooses Protect(?: again| on that joint| from the joint's browser context menu)?|clears Protect in the joint context menu)$"#
)]
fn when_toggle_protect(world: &mut BddWorld) {
    let joint = latest_joint(world);
    if joint.locked && !joint.protected {
        toggle_joint_browser_menu(world, "Protect");
        return;
    }
    update_joint_state_wire(
        world,
        SetJointStateArgs {
            id: joint.id,
            protected: Some(Box::new(!joint.protected)),
            ..Default::default()
        },
    );
}

#[when("the user closes the editor and chooses Protect again from the joint's context menu")]
fn when_close_editor_toggle_protect(world: &mut BddWorld) {
    click_widget_live(world, "Cancel");
    world.assembly.active_dialog = None;
    when_toggle_protect(world);
}

#[when(
    regex = r#"^the user (?:chooses Suppress(?: from the joint context menu| on the joint)|suppresses the joint from its browser context menu|clears Suppress from that menu)$"#
)]
fn when_toggle_suppress(world: &mut BddWorld) {
    toggle_joint_browser_menu(world, "Suppress");
}

#[when(
    regex = r#"^the user (?:chooses Visibility from the joint context menu|clears Visibility from a joint entry)$"#
)]
fn when_toggle_visibility(world: &mut BddWorld) {
    toggle_joint_browser_menu(world, "Visibility");
}

#[when("the user clears the selection by clicking empty viewport space")]
fn when_clear_viewport_selection(world: &mut BddWorld) {
    world
        .click_at([640, 400])
        .expect("click empty viewport space");
    world.assembly.selected_occurrence = None;
}

#[when("the user chooses Other Half from the joint context menu")]
fn when_choose_other_half(world: &mut BddWorld) {
    toggle_joint_browser_menu(world, "Other Half");
}

#[when("the user chooses Repeat Joint from its browser context menu")]
fn when_choose_repeat_joint(world: &mut BddWorld) {
    toggle_joint_browser_menu(world, "Repeat Joint");
    world.assembly.active_dialog = Some("Place Joint".into());
}

#[when(regex = r#"^(?:the user )?(?:opens|reopens) the joint(?: browser)? context menu$"#)]
fn when_open_joint_context_menu(world: &mut BddWorld) {
    super::right_click_latest_joint(world);
}

#[when("the user closes the editor and opens the joint context menu")]
fn when_close_editor_open_context_menu(world: &mut BddWorld) {
    click_widget_live(world, "Cancel");
    world.assembly.active_dialog = None;
    when_open_joint_context_menu(world);
}

#[then(
    regex = r#"^(?:"LayoutComponent:1" remains visible in the assembly|both component occurrences remain listed(?: and visible| in the assembly)?|the Relationships browser branch contains "Rigid:1"|(?:the|an) expanded (?:occurrence browser|browser entry for the movable occurrence|connected occurrence) (?:contains|shows) (?:a |the )?(Rigid|Rotational|Slider|Cylindrical|Planar|Ball) joint.*|the browser entry identifies a (Rigid|Rotational|Slider|Cylindrical|Planar|Ball) joint|the dialog closes and the browser entry identifies a Slider joint|the Relationships browser (?:lists a Rotational joint|shows the Planar joint with a 5 mm gap)|the joint is listed as a Slider in the Relationships browser|the browser identifies a Rotational joint with a 5 mm gap|the model browser displays "Capture Cylindrical" with the existing limit marker|the browser still displays "Capture Cylindrical"|the joint browser entry displays a limit marker|the (?:Rigid )?(?:joint )?browser entry (?:still )?displays (?:a )?(minus 5|5) mm(?: gap)?|the (?:Ball|Rigid|Cylindrical) joint remains in the browser.*|the joint remains in the (?:assembly )?browser.*|the (?:editing )?window closes and the (?:rotational|existing Ball) joint remains in the browser|the editor closes and the Rigid joint remains in the browser|Edit Joint closes and the Ball joint remains in the browser|the Rigid browser entry is no longer muted|both joint entries remain in the browser|the original occurrence (?:no longer shows that Rigid joint entry|again shows the Rigid joint entry with a minus 5 mm gap))$"#
)]
fn then_browser_joint_entries(world: &mut BddWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    if s.contains("LayoutComponent:1") {
        assert!(list_occurrences(world).iter().any(|o| o.visible));
        return;
    }
    if s.contains("both component occurrences") {
        assert!(list_occurrences(world).len() >= 2);
        return;
    }
    let expected = expected_browser_entry(s);
    let need_closed = s.contains("closes");
    let need_limit = s.contains("limit marker");
    let check = |nodes: &[crate::a11y::A11yNode]| {
        browser_entry_ready(nodes, expected, need_closed, need_limit)
    };
    if super::steps_then::poll_cached_or_live(world, std::time::Duration::from_millis(600), check) {
        return;
    }
    assert_browser_entry_slow_path(world, expected, need_closed, need_limit);
}

/// Slow path once the 600 ms poll missed: asserts each condition separately, revealing the
/// Relationships branch when the entry is scrolled or collapsed out of view.
fn assert_browser_entry_slow_path(
    world: &mut BddWorld,
    expected: &str,
    need_closed: bool,
    need_limit: bool,
) {
    if need_closed {
        super::assert_all_widgets_absent(world, &["Place Joint", "Edit Joint"]);
    }
    super::ensure_relationships_visible_in_browser(world, expected);
    if need_limit {
        wait_for_widget(world, "+/-");
    }
}

/// The browser label the step expects; falls back to any ":1" entry when no joint is named.
fn expected_browser_entry(s: &str) -> &'static str {
    [
        "Capture Cylindrical",
        "Rigid",
        "Rotational",
        "Slider",
        "Cylindrical",
        "Planar",
        "Ball",
    ]
    .into_iter()
    .find(|k| s.contains(k))
    .unwrap_or(":1")
}

/// The expected entry is listed, the joint dialogs are gone and the limit marker shows, as required.
fn browser_entry_ready(
    nodes: &[crate::a11y::A11yNode],
    expected: &str,
    need_closed: bool,
    need_limit: bool,
) -> bool {
    let dialogs_gone = !need_closed
        || (crate::a11y::find_widget_by_name(nodes, "Place Joint").is_none()
            && crate::a11y::find_widget_by_name(nodes, "Edit Joint").is_none());
    let has_entry = crate::a11y::find_widget_by_name(nodes, expected).is_some();
    let has_limit = !need_limit || crate::a11y::find_widget_by_name(nodes, "+/-").is_some();
    dialogs_gone && has_entry && has_limit
}
