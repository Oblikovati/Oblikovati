// SPDX-License-Identifier: GPL-2.0-only
//! The GUI state of a frame shows the active document.

use super::{author_extruded_part, call_wire, lock_gui_runtime, part_panel_picks_tests as picks};
use crate::runtime::DesktopRuntime;
use oblikovati_command_core::PanelValue;
use oblikovati_gui::{GuiBrowserChoice, GuiBrowserKind, GuiCommandState, GuiShellAction};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::{Value, json};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

fn runtime() -> Runtime {
    DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap()
}

fn create(rt: &mut Runtime, kind: &str) -> Value {
    call_wire(rt, "documents.create", json!({"type": kind, "name": "Doc"}))
}

fn frame_state(rt: &mut Runtime) -> GuiCommandState {
    rt.refresh_document_projection();
    rt.build_frame_commands()
}

#[test]
fn without_a_document_there_is_no_browser() {
    let _lease = crate::test_context::acquire();
    let _gui = lock_gui_runtime();
    let state = frame_state(&mut runtime());
    assert!(state.browser.is_none());
    assert!(!state.extrude_available);
}

#[test]
fn a_part_shows_its_sketch_below_the_feature_and_its_body() {
    let _lease = crate::test_context::acquire();
    let _gui = lock_gui_runtime();
    let mut rt = runtime();
    author_extruded_part(&mut rt, "Box", "2 cm");
    rt.sync_display_from_workspace().unwrap();
    let state = frame_state(&mut rt);
    let browser = state.browser.expect("browser of an open part");
    assert_eq!(
        (browser.kind, browser.has_origin),
        (GuiBrowserKind::Part, true)
    );
    assert_eq!(browser.features[0].kind, "Extrusion");
    let extended = browser.features[0].extended.as_deref();
    assert_eq!(extended, Some("New Solid, 20 mm"));
    assert_eq!(
        browser.sketches[0].consumed_by,
        Some(browser.features[0].id)
    );
    assert_eq!(browser.bodies[0].feature, browser.features[0].id);
    assert_eq!(browser.bodies[0].faces, 6);
    assert!(state.undo_label.is_some() && state.redo_label.is_none());
    assert!(state.document_units.is_some());
}

#[test]
fn undo_moves_the_step_to_the_redo_label() {
    let _lease = crate::test_context::acquire();
    let _gui = lock_gui_runtime();
    let mut rt = runtime();
    create(&mut rt, "part");
    let width = json!({"name": "width", "expression": "20 mm"});
    call_wire(&mut rt, "parameters.add", width);
    let before = frame_state(&mut rt);
    assert!(before.parameters.iter().any(|row| row.name == "width"));
    call_wire(&mut rt, "transaction.undo", json!({}));
    let after = frame_state(&mut rt);
    assert!(!after.parameters.iter().any(|row| row.name == "width"));
    assert_eq!(after.redo_label, before.undo_label);
}

#[test]
fn an_assembly_shows_its_occurrences() {
    let _lease = crate::test_context::acquire();
    let _gui = lock_gui_runtime();
    let mut rt = runtime();
    let part = create(&mut rt, "part");
    create(&mut rt, "assembly");
    let place = json!({"document": part["id"], "name": "Bolt:1"});
    call_wire(&mut rt, "assembly.place", place);
    let browser = frame_state(&mut rt).browser.unwrap();
    assert_eq!(browser.kind, GuiBrowserKind::Assembly);
    assert_eq!(browser.occurrences.len(), 1);
    assert!(browser.features.is_empty());
}

#[test]
fn a_subassembly_shows_its_components_below_its_row() {
    let _lease = crate::test_context::acquire();
    let _gui = lock_gui_runtime();
    let mut rt = runtime();
    let part = create(&mut rt, "part");
    let sub = create(&mut rt, "assembly");
    let bolt = json!({"document": part["id"], "name": "Bolt:1"});
    call_wire(&mut rt, "assembly.place", bolt);
    create(&mut rt, "assembly");
    let frame = json!({"document": sub["id"], "name": "Frame:1"});
    call_wire(&mut rt, "assembly.place", frame);
    let browser = frame_state(&mut rt).browser.unwrap();
    let below = &browser.occurrences[0].children;
    assert_eq!(below.len(), 1);
    assert_eq!(below[0].name, "Bolt:1");
    assert_eq!(below[0].path.len(), 2, "the row knows its owner");
}

#[test]
fn a_drawing_and_a_presentation_name_their_own_tree() {
    let _lease = crate::test_context::acquire();
    let _gui = lock_gui_runtime();
    let mut rt = runtime();
    for (kind, tree) in [
        ("drawing", GuiBrowserKind::Drawing),
        ("presentation", GuiBrowserKind::Presentation),
    ] {
        create(&mut rt, kind);
        let state = frame_state(&mut rt);
        assert_eq!(state.browser.map(|browser| browser.kind), Some(tree));
        assert_eq!(rt.status_message(), "Ready", "{kind}");
    }
}

#[test]
fn a_part_shows_its_collections_and_the_window_changes_them() {
    let _lease = crate::test_context::acquire();
    let _gui = lock_gui_runtime();
    let mut rt = runtime();
    create(&mut rt, "part");
    let args = json!({"name": "Hull", "visible": true, "referenceLock": false});
    call_wire(&mut rt, "collections.create", args);
    let layers = |rt: &mut Runtime| frame_state(rt).browser.unwrap().layers;
    let [layer] = &layers(&mut rt)[..] else {
        panic!("expected one collection");
    };
    let id = layer.id.clone();
    assert_eq!((layer.name.as_str(), layer.visible), ("Hull", true));
    let document = rt.workspace.active_document_id().unwrap().raw();
    let mut choose = |choice| {
        rt.handle_shell_action(&GuiShellAction::BrowserChoice { document, choice });
        layers(&mut rt)
    };
    let hide = GuiBrowserChoice::LayerVisible {
        id: id.clone(),
        visible: false,
    };
    assert!(!choose(hide)[0].visible);
    let lock = GuiBrowserChoice::LayerLocked {
        id: id.clone(),
        locked: true,
    };
    assert!(choose(lock)[0].is_locked);
    assert!(choose(GuiBrowserChoice::DeleteLayer(id)).is_empty());
}

/// The browser tells why a feature did not build, also without the extended names (#4405).
#[test]
fn a_failed_feature_has_its_reason_in_the_browser() {
    let _lease = crate::test_context::acquire();
    let _gui = lock_gui_runtime();
    let mut rt = picks::runtime_over_box();
    let bend = |size: &str| json!({"name": "bend", "expression": size});
    call_wire(&mut rt, "parameters.add", bend("1 mm"));
    call_wire(&mut rt, "commands.execute", json!({"id": "Modify.Fillet"}));
    picks::frame(&mut rt);
    picks::click_at(&mut rt, [1.0, 0.0]);
    let radius = PanelValue::Expression("bend".into());
    picks::change(&mut rt, "radius", radius);
    rt.commit_part_panel(false).unwrap();
    let reason = |rt: &mut Runtime| {
        rt.sync_display_from_workspace().unwrap();
        let browser = frame_state(rt).browser.expect("browser");
        browser.features[1].problem.clone()
    };
    assert_eq!(reason(&mut rt), None);
    call_wire(&mut rt, "parameters.set", bend("9 cm"));
    let told = reason(&mut rt).expect("the box is smaller than the radius");
    assert!(!told.trim().is_empty());
}
