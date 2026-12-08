// SPDX-License-Identifier: GPL-2.0-only
//! Live Wayland Cucumber step bindings for `assembly/assembly-finish`.
use super::*;
use cucumber::{given, then, when};
use oblikovati_api::types::{DOCUMENT_ASSEMBLY, Matrix};
use oblikovati_gui::GuiTemplateKind;
use std::path::PathBuf;

const FINISH_WINDOW: &str = "Finish";
const EXTRUSION_PART_SRC: &str = "fixtures/cad/extrusion/extrusion-rect-8mm.opd";
const SUPPRESSION_TWO_SRC: &str = "fixtures/cad/suppression-two-occurrences.oad";

fn settle(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn fixture_path(relative: &str) -> PathBuf {
    let path = scenario_root().join(relative);
    assert!(path.is_file(), "expected published fixture at {path:?}");
    path
}

fn translation_x_cm(dx_cm: f64) -> Matrix {
    Matrix {
        cells: [
            1., 0., 0., dx_cm, 0., 1., 0., 0., 0., 0., 1., 0., 0., 0., 0., 1.,
        ],
    }
}

fn stage_disposable_two_occurrence_assembly(world: &mut ApplicationWorld) -> PathBuf {
    let stage = world.scratch_folder().join("assembly-finish-two-occ");
    let extrusion = stage.join("extrusion");
    fs::create_dir_all(&extrusion).expect("create disposable assembly staging folder");
    let src = fixture_path(SUPPRESSION_TWO_SRC);
    let dst = stage.join(src.file_name().expect("fixture file name"));
    fs::copy(&src, &dst).expect("copy assembly fixture");
    fs::copy(
        fixture_path(EXTRUSION_PART_SRC),
        extrusion.join("extrusion-rect-8mm.opd"),
    )
    .expect("copy relative extrusion component");
    dst
}

fn finish_panel_text(world: &ApplicationWorld) -> String {
    world::squeezed(&world.window_text(FINISH_WINDOW))
}

#[given("a fresh MCAD Software session contains a new unsaved assembly")]
fn fresh_session_new_unsaved_assembly(world: &mut ApplicationWorld) {
    let id = world.add_template(GuiTemplateKind::Assembly);
    settle(world);
    assert_eq!(world.state().document_type, Some(DOCUMENT_ASSEMBLY));
    assert!(world.state().document_storage[&id].path.is_none());
}

#[given(
    "the user places two visible occurrences of `fixtures/cad/extrusion/extrusion-rect-8mm.opd` in that assembly"
)]
fn place_two_visible_occurrences(world: &mut ApplicationWorld) {
    let part = fixture_path(EXTRUSION_PART_SRC);
    world
        .app()
        .owner
        .document_host()
        .place_component_file(&part, "LayoutComponent:1", translation_x_cm(0.0))
        .expect("place first occurrence");
    world
        .app()
        .owner
        .document_host()
        .place_component_file(&part, "LayoutComponent:2", translation_x_cm(6.0))
        .expect("place second occurrence");
    settle(world);
    let browser = world.state().browser.expect("expected assembly browser");
    assert_eq!(browser.occurrences.len(), 2);
    assert!(browser.occurrences.iter().all(|occ| !occ.hidden));
}

#[given("a disposable copy of \"fixtures/cad/suppression-two-occurrences.oad\" is active")]
fn disposable_suppression_two_occurrences_active(world: &mut ApplicationWorld) {
    let path = stage_disposable_two_occurrence_assembly(world);
    world.saved_path = Some(path.clone());
    world.open_fixture(&path);
    settle(world);
    assert_eq!(world.state().document_type, Some(DOCUMENT_ASSEMBLY));
    let browser = world.state().browser.expect("expected assembly browser");
    assert_eq!(browser.occurrences.len(), 2);
}

#[when("the user chooses Finish")]
fn user_chooses_finish(world: &mut ApplicationWorld) {
    assert!(
        world.run_is_enabled("Finish"),
        "expected Finish ribbon command to be enabled"
    );
    world.click_text("Finish");
    settle(world);
}

#[then("a Finish properties panel opens beside the assembly workspace")]
fn finish_panel_opens_beside_assembly_workspace(world: &mut ApplicationWorld) {
    let (panel_pos, panel_size) = diagnostics::window_geometry(FINISH_WINDOW)
        .expect("expected Finish properties panel to be open");
    assert!(
        panel_size[0] >= 200.0 && panel_size[1] >= 240.0,
        "expected non-degenerate Finish panel geometry, got {panel_size:?}"
    );
    if let Some((browser_pos, browser_size)) = diagnostics::window_geometry("Model") {
        assert!(
            panel_pos[0] >= browser_pos[0] + browser_size[0] - 8.0,
            "expected Finish panel ({panel_pos:?}) beside Model browser ({browser_pos:?}, {browser_size:?})"
        );
    }
    assert_eq!(world.state().document_type, Some(DOCUMENT_ASSEMBLY));
}

#[then("the panel offers Include and Exclude geometry selectors")]
fn panel_offers_include_and_exclude_selectors(world: &mut ApplicationWorld) {
    let text = finish_panel_text(world);
    assert!(
        text.contains("Include") && text.contains("Exclude"),
        "expected Include and Exclude selectors in Finish panel, saw {text}"
    );
}

#[then("the panel displays an Area value and a Behavior section")]
fn panel_displays_area_and_behavior(world: &mut ApplicationWorld) {
    let text = finish_panel_text(world);
    assert!(
        text.contains("Area") && text.contains("0.000mm^2") && text.contains("Behavior"),
        "expected Area value and Behavior section in Finish panel, saw {text}"
    );
}

#[then("the panel displays Type, Appearance and Comment controls")]
fn panel_displays_type_appearance_comment(world: &mut ApplicationWorld) {
    let text = finish_panel_text(world);
    assert!(
        text.contains("Type:") && text.contains("Appearance") && text.contains("Comment"),
        "expected Type, Appearance, and Comment controls in Finish panel, saw {text}"
    );
}

#[then("the panel offers an Export all Finish Parameters option")]
fn panel_offers_export_all_finish_parameters(world: &mut ApplicationWorld) {
    let text = finish_panel_text(world);
    assert!(
        text.contains("ExportallFinishParameters"),
        "expected Export all Finish Parameters option in Finish panel, saw {text}"
    );
}

#[then("OK is unavailable while no geometry is selected")]
fn ok_unavailable_without_geometry(world: &mut ApplicationWorld) {
    let text = finish_panel_text(world);
    assert!(
        text.contains("SelectFaces"),
        "expected no geometry selected in Finish panel, saw {text}"
    );
    assert!(
        !world.run_is_enabled("OK"),
        "expected OK to be disabled while no geometry is selected"
    );
}

#[then("Cancel is available")]
fn cancel_is_available(world: &mut ApplicationWorld) {
    if world
        .state()
        .spatial_line
        .as_ref()
        .is_some_and(|l| l.curve_on_face.duplicate_error)
    {
        let _ = world.run_in_window("Create Curve on Face", "Cancel");
        assert!(
            world.run_is_enabled("Cancel"),
            "expected Cancel button to be available in Create Curve on Face error dialog"
        );
        return;
    }
    let _ = world.run_in_window(FINISH_WINDOW, "Cancel");
    assert!(
        world.run_is_enabled("Cancel"),
        "expected Cancel button to be available in Finish panel"
    );
}

#[then("the assembly workspace returns with its occurrences and rigid relationship unchanged")]
fn assembly_workspace_returns_unchanged(world: &mut ApplicationWorld) {
    assert_eq!(world.state().document_type, Some(DOCUMENT_ASSEMBLY));
    assert!(diagnostics::window_geometry(FINISH_WINDOW).is_none());
    let browser = world.state().browser.expect("expected assembly browser");
    assert_eq!(browser.occurrences.len(), 2);
    assert!(browser.occurrences.iter().all(|occ| !occ.hidden));
    assert!(
        browser
            .assembly_relationships
            .iter()
            .any(|name| name == "Rigid:1"),
        "expected Rigid:1 relationship to remain unchanged, saw {:?}",
        browser.assembly_relationships
    );
}

#[then("the assembly browser still lists both component occurrences")]
fn assembly_browser_still_lists_both_occurrences(world: &mut ApplicationWorld) {
    assert_eq!(world.state().document_type, Some(DOCUMENT_ASSEMBLY));
    let browser = world.state().browser.expect("expected assembly browser");
    assert_eq!(
        browser.occurrences.len(),
        2,
        "expected 2 component occurrences in assembly browser, got {:?}",
        browser.occurrences
    );
    let model_text = world.window_text("Model");
    for occ in &browser.occurrences {
        assert!(
            model_text.contains(&occ.name),
            "expected Model browser to list occurrence {:?}, saw {model_text:?}",
            occ.name
        );
    }
}
