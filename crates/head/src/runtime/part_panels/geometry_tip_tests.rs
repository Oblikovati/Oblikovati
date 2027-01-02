// SPDX-License-Identifier: GPL-2.0-only
use crate::runtime::DesktopRuntime;
use crate::runtime::tests::{author_extruded_part, call_wire};
use oblikovati_api::wire::METHOD_DOCUMENTS_CREATE;
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::json;

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn empty_part() -> Runtime {
    let mut rt = Runtime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    call_wire(
        &mut rt,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": "Empty"}),
    );
    rt
}

#[test]
fn an_empty_part_gives_a_tip_in_place_of_the_panel() {
    let _lease = crate::test_context::acquire();
    for (command, wanted) in [
        ("Create.Sweep", "a profile and a path"),
        ("Create.Loft", "two visible sketches"),
    ] {
        let mut rt = empty_part();
        rt.start_command(command).unwrap();
        let tip = rt.frame.sheet_notice.as_ref().expect("a tip");
        assert!(tip.text.contains(wanted), "{}", tip.text);
        assert_eq!(rt.active_part_panel(), None);
        assert!(rt.accept_sheet_notice());
        assert_eq!(rt.active_part_panel(), None, "OK only closes the tip");
    }
}

#[test]
fn a_part_with_geometry_opens_the_panel() {
    let _lease = crate::test_context::acquire();
    let mut rt = Runtime::new(MemoryDocumentFiles::default(), "0.170.0").unwrap();
    author_extruded_part(&mut rt, "Box", "5 mm");
    rt.start_command("Create.Sweep").unwrap();
    assert_eq!(rt.frame.sheet_notice, None);
    assert!(rt.active_part_panel().is_some());
}

#[test]
fn a_tool_that_starts_a_sketch_opens_its_panel_in_an_empty_part() {
    let _lease = crate::test_context::acquire();
    let mut rt = empty_part();
    rt.start_command("Create.Revolve").unwrap();
    assert_eq!(rt.frame.sheet_notice, None);
    assert!(rt.active_part_panel().is_some());
}
