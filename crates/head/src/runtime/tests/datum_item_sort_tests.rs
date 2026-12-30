// SPDX-License-Identifier: GPL-2.0-only
//! An item goes to its own field of the general Plane, Axis, and Point panels (#4432).

use super::part_panel_picks_tests::{click_at, frame, runtime_over_box, selection};
use crate::runtime::DesktopRuntime;
use oblikovati_command_core::SelectorKind;
use oblikovati_gui::{GuiShellAction, PropertyPanelEvent};
use oblikovati_workspace::MemoryDocumentFiles;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn opened(command: &'static str) -> Runtime {
    let mut rt = runtime_over_box();
    rt.handle_shell_action(&GuiShellAction::Command(command));
    frame(&mut rt);
    rt
}

fn counts<const N: usize>(rt: &Runtime, fields: [&str; N]) -> [usize; N] {
    fields.map(|field| selection(rt, field).len())
}

#[test]
fn a_click_in_the_view_selects_the_field_for_the_item() {
    let _lease = crate::test_context::acquire();
    let mut rt = opened("Work.Plane");
    let fields = ["planes", "edge", "points"];
    click_at(&mut rt, [1.0, 0.5]);
    assert_eq!(counts(&rt, fields), [1, 0, 0], "{}", rt.status_message);
    click_at(&mut rt, [1.0, 1.0]);
    assert_eq!(counts(&rt, fields), [1, 1, 0], "{}", rt.status_message);
    click_at(&mut rt, [1.0, 1.0]);
    click_at(&mut rt, [2.0, 1.0]);
    assert_eq!(counts(&rt, fields), [1, 0, 1], "{}", rt.status_message);
    rt.commit_part_panel(false)
        .expect("a plane through a corner");
}

#[test]
fn the_field_that_the_user_selected_comes_first() {
    let _lease = crate::test_context::acquire();
    let mut rt = opened("Work.Plane");
    let event = PropertyPanelEvent::SelectorActivated {
        field_id: "planes".to_owned(),
        kind: SelectorKind::WorkPlane,
    };
    rt.handle_property_panel_event(&event);
    let fields = ["planes", "edge"];
    // The place is on the edge and on the face beside it.
    click_at(&mut rt, [1.0, 0.99]);
    assert_eq!(counts(&rt, fields), [1, 0], "{}", rt.status_message);
}

#[test]
fn a_browser_row_goes_to_the_field_for_its_kind() {
    let _lease = crate::test_context::acquire();
    let mut rt = opened("Work.Point");
    for row in ["origin/plane/xy", "origin/axis/z"] {
        rt.offer_row_to_panel(row).expect("an item of the panel");
    }
    assert_eq!(counts(&rt, ["planes", "axis", "edge"]), [1, 1, 0]);
    rt.commit_part_panel(false).expect("the point on the axis");
}
