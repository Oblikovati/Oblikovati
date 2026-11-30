// SPDX-License-Identifier: GPL-2.0-only
//! Native BDD bindings for `features/assembly/assembly-free-move`.

use super::*;
use cucumber::{given, then, when};
use oblikovati_api::types::DOCUMENT_ASSEMBLY;
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey};

const RIBBON_WINDOW: &str = "##application-ribbon";
const MODEL_WINDOW: &str = "Model";
const STATUS_BAR_WINDOW: &str = "##status-bar";

fn click_window_control(world: &mut ApplicationWorld, window: &str, label: &str) {
    let center = world.run_in_window(window, label).center();
    let point = diagnostics::pointer_pixels(center);
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position: point,
        modifiers: ViewportModifiers::default(),
    })]);
    world.click(point);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn press_physical_key(world: &mut ApplicationWorld, key: ViewportPhysicalKey) {
    let event = |pressed| {
        ViewportEvent::Input(ViewportInput::PhysicalKey {
            key,
            layout_key: key,
            command: None,
            pressed,
            modifiers: ViewportModifiers::default(),
        })
    };
    world.pump(vec![event(true), event(false)]);
    world.pump(Vec::new());
}

fn first_ungrounded_occurrence(
    world: &mut ApplicationWorld,
) -> (String, oblikovati_gui::GuiOccurrencePath) {
    let browser = world
        .state()
        .browser
        .expect("expected active assembly browser");
    let row = browser
        .occurrences
        .iter()
        .find(|row| !row.grounded)
        .unwrap_or_else(|| {
            panic!(
                "expected at least one ungrounded occurrence in {:?}",
                browser.occurrences
            )
        });
    (row.name.clone(), row.path.clone())
}

// ── Scenario 1: Start Free Move with its shortcut and exit without moving ────

#[given("no assembly geometry is selected and no text field has focus")]
fn no_assembly_geometry_selected(world: &mut ApplicationWorld) {
    let state = world.state();
    assert_eq!(
        state.document_type,
        Some(DOCUMENT_ASSEMBLY),
        "expected active assembly document"
    );
    let browser = state.browser.expect("expected assembly browser");
    assert!(
        browser.selected_occurrence.is_none(),
        "expected no selected occurrence"
    );
    assert!(
        state.selected_face_appearances.is_empty() && state.selected_edge_count == 0,
        "expected no selected assembly geometry"
    );
    assert!(
        state.assembly_free_move.is_none(),
        "expected Free Move initially inactive"
    );
    world.pump(Vec::new());
}

#[when("the user presses V")]
fn user_presses_v(world: &mut ApplicationWorld) {
    press_physical_key(world, ViewportPhysicalKey::V);
}

#[then("the Free Move ribbon command is active")]
fn free_move_ribbon_command_is_active(world: &mut ApplicationWorld) {
    let state = world.state();
    let active = state
        .assembly_free_move
        .as_ref()
        .expect("expected Free Move ribbon command to be active");
    assert_eq!(Some(active.assembly), state.document);
    let ribbon_text = world.window_text(RIBBON_WINDOW);
    let normalized: String = ribbon_text
        .chars()
        .filter(|ch| !ch.is_whitespace())
        .collect();
    assert!(
        normalized.contains("FreeMove"),
        "expected Free Move control in Assemble ribbon; saw {ribbon_text:?}"
    );
}

#[then("the Free Move ribbon command is inactive")]
fn free_move_ribbon_command_is_inactive(world: &mut ApplicationWorld) {
    let state = world.state();
    assert!(
        state.assembly_free_move.is_none(),
        "expected Free Move ribbon command to be inactive; got {:?}",
        state.assembly_free_move
    );
    let ribbon_text = world.window_text(RIBBON_WINDOW);
    let normalized: String = ribbon_text
        .chars()
        .filter(|ch| !ch.is_whitespace())
        .collect();
    assert!(
        normalized.contains("FreeMove"),
        "expected Free Move control in Assemble ribbon; saw {ribbon_text:?}"
    );
}

// ── Scenario 2: Start Free Move with a browser occurrence selected ───────────

#[given("a disposable native assembly contains an ungrounded occurrence")]
fn disposable_assembly_with_ungrounded_occurrence(world: &mut ApplicationWorld) {
    let cad_root = scenario_root().join("fixtures/cad");
    let staged = world.scratch_folder().join("free-move-fixture");
    let extrusion_dir = staged.join("extrusion");
    std::fs::create_dir_all(&extrusion_dir)
        .unwrap_or_else(|e| panic!("mkdir {extrusion_dir:?}: {e}"));
    let src_asm = cad_root.join("two-occurrences-ungrounded.oad");
    let dst_asm = staged.join("two-occurrences-ungrounded.oad");
    std::fs::copy(&src_asm, &dst_asm)
        .unwrap_or_else(|e| panic!("copy {src_asm:?} -> {dst_asm:?}: {e}"));
    let src_part = cad_root.join("extrusion/extrusion-rect-8mm.opd");
    let dst_part = extrusion_dir.join("extrusion-rect-8mm.opd");
    std::fs::copy(&src_part, &dst_part)
        .unwrap_or_else(|e| panic!("copy {src_part:?} -> {dst_part:?}: {e}"));

    world
        .app()
        .owner
        .open_document_from_gui(&oblikovati_api::wire::OpenDocumentArgs {
            full_document_name: dst_asm.to_string_lossy().into_owned(),
            visible: true,
            ..Default::default()
        })
        .unwrap_or_else(|e| panic!("open disposable assembly {dst_asm:?}: {e}"));
    for _ in 0..6 {
        world.pump(Vec::new());
    }
    let _ = first_ungrounded_occurrence(world);
}

#[given("the occurrence is selected in the browser")]
fn occurrence_is_selected_in_browser(world: &mut ApplicationWorld) {
    let (name, expected_path) = first_ungrounded_occurrence(world);
    click_window_control(world, MODEL_WINDOW, &name);
    let browser = world.state().browser.expect("expected assembly browser");
    assert_eq!(
        browser.selected_occurrence.as_ref(),
        Some(&expected_path),
        "expected ungrounded occurrence {name:?} selected in browser"
    );
}

#[when("the user chooses Free Move from the Assemble ribbon")]
fn user_chooses_free_move_from_assemble_ribbon(world: &mut ApplicationWorld) {
    click_window_control(world, RIBBON_WINDOW, "FreeMove");
}

#[then("the command status requests dragging a component to a new location")]
fn command_status_requests_dragging_component(world: &mut ApplicationWorld) {
    assert!(
        world.state().assembly_free_move.is_some(),
        "expected Free Move active"
    );
    let status = world.window_text(STATUS_BAR_WINDOW);
    let lower = status.to_ascii_lowercase();
    assert!(
        lower.contains("drag") && lower.contains("component") && lower.contains("location"),
        "expected status bar to request dragging a component to a new location; saw {status:?}"
    );
}

#[then("the occurrence browser row remains highlighted")]
fn occurrence_browser_row_remains_highlighted(world: &mut ApplicationWorld) {
    let (_, expected_path) = first_ungrounded_occurrence(world);
    let browser = world.state().browser.expect("expected assembly browser");
    assert_eq!(
        browser.selected_occurrence.as_ref(),
        Some(&expected_path),
        "expected occurrence browser row to remain highlighted"
    );
}
