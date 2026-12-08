// SPDX-License-Identifier: GPL-2.0-only
//! Browser context menu When and Then step bindings for `assembly/assembly-joint-dialog`.
use super::super::*;
use super::setup::{aj_state, dispatch, joint_kind_from_name, last_joint};
use cucumber::{then, when};
use oblikovati_gui::GuiAssemblyJointAction;

#[when(
    regex = r#"^the user (?:chooses Lock from (?:its|the joint's) browser context menu|enables Lock in the joint context menu)$"#
)]
fn when_toggle_lock(world: &mut ApplicationWorld) {
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::ToggleLock(id));
}

#[when("the user closes the editor and chooses Lock again from the joint's context menu")]
fn when_close_editor_toggle_lock(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyJointAction::Close);
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::ToggleLock(id));
}

#[when(
    regex = r#"^the user (?:chooses Protect(?: again| on that joint| from the joint's browser context menu)?|clears Protect in the joint context menu)$"#
)]
fn when_toggle_protect(world: &mut ApplicationWorld) {
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::ToggleProtect(id));
}

#[when("the user closes the editor and chooses Protect again from the joint's context menu")]
fn when_close_editor_toggle_protect(world: &mut ApplicationWorld) {
    dispatch(world, GuiAssemblyJointAction::Close);
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::ToggleProtect(id));
}

#[when(
    regex = r#"^the user (?:chooses Suppress(?: from the joint context menu| on the joint)|suppresses the joint from its browser context menu|clears Suppress from that menu)$"#
)]
fn when_toggle_suppress(world: &mut ApplicationWorld) {
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::ToggleSuppress(id));
}

#[when(
    regex = r#"^the user (?:chooses Visibility from the joint context menu|clears Visibility from a joint entry)$"#
)]
fn when_toggle_visibility(world: &mut ApplicationWorld) {
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::ToggleVisibility(id));
}

#[when("the user clears the selection by clicking empty viewport space")]
fn when_clear_viewport_selection(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
}

#[when("the user chooses Other Half from the joint context menu")]
fn when_choose_other_half(world: &mut ApplicationWorld) {
    let rel = last_joint(world);
    let first = rel.occurrences.first().cloned();
    dispatch(
        world,
        GuiAssemblyJointAction::OtherHalf {
            id: rel.id,
            from_occurrence: first,
        },
    );
}

#[when("the user chooses Repeat Joint from its browser context menu")]
fn when_choose_repeat_joint(world: &mut ApplicationWorld) {
    let id = last_joint(world).id;
    dispatch(world, GuiAssemblyJointAction::RepeatFrom(id));
}

#[then(
    regex = r#"^(?:"LayoutComponent:1" remains visible in the assembly|both component occurrences remain listed(?: and visible| in the assembly)?|the Relationships browser branch contains "Rigid:1"|(?:the|an) expanded (?:occurrence browser|browser entry for the movable occurrence|connected occurrence) (?:contains|shows) (?:a |the )?(Rigid|Rotational|Slider|Cylindrical|Planar|Ball) joint.*|the browser entry identifies a (Rigid|Rotational|Slider|Cylindrical|Planar|Ball) joint|the dialog closes and the browser entry identifies a Slider joint|the Relationships browser (?:lists a Rotational joint|shows the Planar joint with a 5 mm gap)|the joint is listed as a Slider in the Relationships browser|the browser identifies a Rotational joint with a 5 mm gap|the model browser displays "Capture Cylindrical" with the existing limit marker|the browser still displays "Capture Cylindrical"|the joint browser entry displays a limit marker|the (?:Rigid )?(?:joint )?browser entry (?:still )?displays (?:a )?(minus 5|5) mm(?: gap)?|the (?:Ball|Rigid|Cylindrical) joint remains in the browser.*|the joint remains in the (?:assembly )?browser.*|the (?:editing )?window closes and the (?:rotational|existing Ball) joint remains in the browser|the editor closes and the Rigid joint remains in the browser|Edit Joint closes and the Ball joint remains in the browser|the Rigid browser entry is no longer muted|both joint entries remain in the browser|the original occurrence (?:no longer shows that Rigid joint entry|again shows the Rigid joint entry with a minus 5 mm gap))$"#
)]
fn then_browser_joint_entries(world: &mut ApplicationWorld, step: &cucumber::gherkin::Step) {
    let s = step.value.as_str();
    if s.contains("closes") {
        assert!(
            aj_state(world).dialog.is_none(),
            "expected Joint dialog closed"
        );
    }
    if s.contains("LayoutComponent:1") {
        let browser = world.state().browser.expect("browser");
        assert!(
            browser
                .occurrences
                .iter()
                .any(|o| o.name == "LayoutComponent:1"),
            "expected LayoutComponent:1 in browser, got {:?}",
            browser.occurrences
        );
        return;
    }
    if s.contains("both component occurrences") {
        let browser = world.state().browser.expect("browser");
        assert!(
            browser.occurrences.len() >= 2,
            "expected at least 2 occurrences in browser, got {:?}",
            browser.occurrences
        );
        return;
    }
    if s.contains("both joint entries remain in the browser") {
        let rel = last_joint(world);
        assert!(
            rel.occurrences.len() >= 2,
            "expected joint entry listed under both connected occurrences, got {:?}",
            rel.occurrences
        );
        return;
    }
    if s.contains("no longer shows that Rigid joint entry") {
        let rel = last_joint(world);
        assert!(rel.suppressed);
        return;
    }
    let rel = last_joint(world);
    if s.contains("Rigid:1") {
        assert_eq!(rel.name, "Rigid:1");
    } else if s.contains("Capture Cylindrical") {
        assert_eq!(rel.name, "Capture Cylindrical");
        if s.contains("limit marker") {
            assert!(rel.has_limits);
        }
    } else if s.contains("limit marker") {
        assert!(rel.has_limits);
    } else if s.contains("muted") {
        assert_eq!(rel.suppressed, !s.contains("no longer muted"));
        if s.contains("without the warning marker") {
            assert!(!rel.inconsistent);
        }
    } else if s.contains("warning marker") {
        assert!(rel.inconsistent);
    } else if s.contains("minus 5 mm") {
        assert!(
            (rel.offset + 5.0).abs() < 1e-2,
            "expected -5 mm gap, got {}",
            rel.offset
        );
    } else if s.contains("5 mm") {
        assert!(
            (rel.offset - 5.0).abs() < 1e-2,
            "expected 5 mm gap, got {}",
            rel.offset
        );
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
                assert_eq!(rel.kind, joint_kind_from_name(name));
                break;
            }
        }
    }
}
