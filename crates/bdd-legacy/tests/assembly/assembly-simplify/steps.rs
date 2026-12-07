// SPDX-License-Identifier: GPL-2.0-only
//! Live headless Cucumber step bindings for `assembly/assembly-simplify`.
mod steps_filters_envelopes;
mod steps_output;
mod steps_presets;

use super::*;
use cucumber::{given, then, when};
use oblikovati_api::types::{DOCUMENT_ASSEMBLY, Matrix};
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportModifiers};
use std::path::PathBuf;

pub(super) const SIMPLIFY_WINDOW: &str = "Simplify";
pub(super) const EXTRUSION_PART_SRC: &str = "fixtures/cad/extrusion/extrusion-rect-8mm.opd";
pub(super) const SUPPRESSION_TWO_SRC: &str = "fixtures/cad/suppression-two-occurrences.oad";
pub(super) const SEPARATED_RIGID_SRC: &str =
    "fixtures/cad/rigid-assembly-separated-relative-candidate.oad";

pub(super) fn settle(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    world.pump(Vec::new());
}

pub(super) fn fixture_path(relative: &str) -> PathBuf {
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

pub(super) fn stage_disposable_assembly(
    world: &mut ApplicationWorld,
    subdir: &str,
    assembly_src: &str,
) -> PathBuf {
    let stage = world.scratch_folder().join(subdir);
    let extrusion = stage.join("extrusion");
    fs::create_dir_all(&extrusion).expect("create disposable assembly staging folder");
    let src = fixture_path(assembly_src);
    let dst = stage.join(src.file_name().expect("fixture file name"));
    fs::copy(&src, &dst).expect("copy assembly fixture");
    fs::copy(
        fixture_path(EXTRUSION_PART_SRC),
        extrusion.join("extrusion-rect-8mm.opd"),
    )
    .expect("copy relative extrusion component");
    dst
}

pub(super) fn simplify_panel_text(world: &ApplicationWorld) -> String {
    world::squeezed(&world.window_text(SIMPLIFY_WINDOW))
}

pub(super) fn scroll_simplify_panel(world: &mut ApplicationWorld, delta_y: f64) {
    let Some((pos, size)) = diagnostics::window_geometry(SIMPLIFY_WINDOW) else {
        return;
    };
    let center = diagnostics::pointer_pixels([pos[0] + size[0] * 0.5, pos[1] + size[1] * 0.5]);
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position: center,
        modifiers: ViewportModifiers::default(),
    })]);
    world.pump(vec![ViewportEvent::Input(ViewportInput::Wheel {
        notches: delta_y as i32,
        position: center,
    })]);
    settle(world);
}

pub(super) fn find_run_in_simplify_scrolling(
    world: &mut ApplicationWorld,
    label: &str,
) -> diagnostics::RenderedRun {
    if let Some(run) = try_run_in_simplify(world, label) {
        return run;
    }
    for _ in 0..8 {
        scroll_simplify_panel(world, 6.0);
        if let Some(run) = try_run_in_simplify(world, label) {
            return run;
        }
    }
    for _ in 0..16 {
        scroll_simplify_panel(world, -6.0);
        if let Some(run) = try_run_in_simplify(world, label) {
            return run;
        }
    }
    panic!(
        "Simplify panel: expected visible control {label:?}; saw {:?}",
        world.window_text(SIMPLIFY_WINDOW)
    );
}

pub(super) fn try_run_in_simplify(
    world: &ApplicationWorld,
    label: &str,
) -> Option<diagnostics::RenderedRun> {
    let (pos, size) = diagnostics::window_geometry(SIMPLIFY_WINDOW)?;
    let wanted = world::squeezed(label);
    world
        .frame
        .runs
        .iter()
        .find(|run| {
            let p = run.center();
            (0..2).all(|axis| p[axis] >= pos[axis] && p[axis] <= pos[axis] + size[axis])
                && (world::squeezed(&run.text) == wanted
                    || world::squeezed(&run.text).contains(&wanted))
        })
        .cloned()
}

pub(super) fn click_simplify_control(world: &mut ApplicationWorld, label: &str) {
    let run = find_run_in_simplify_scrolling(world, label);
    world.click(diagnostics::pointer_pixels(run.center()));
    settle(world);
}

pub(super) fn section_is_expanded(world: &mut ApplicationWorld, title: &str) -> bool {
    let expanded = format!("v {title}");
    if try_run_in_simplify(world, &expanded).is_some() {
        return true;
    }
    if try_run_in_simplify(world, &format!("> {title}")).is_some() {
        return false;
    }
    let _ = find_run_in_simplify_scrolling(world, title);
    try_run_in_simplify(world, &expanded).is_some()
}

pub(super) fn expand_section(world: &mut ApplicationWorld, title: &str) {
    if !section_is_expanded(world, title) {
        let collapsed = format!("> {title}");
        click_simplify_control(world, &collapsed);
        assert!(
            section_is_expanded(world, title),
            "expected Simplify section {title:?} to expand"
        );
    }
}

pub(super) fn click_combo_beside(world: &mut ApplicationWorld, label: &str) {
    let run = find_run_in_simplify_scrolling(world, label);
    let target = diagnostics::pointer_pixels([run.minimum[0] + 150.0, run.center()[1]]);
    world.click(target);
    settle(world);
}

pub(super) fn click_popup_item(world: &mut ApplicationWorld, item: &str) {
    let wanted = world::squeezed(item);
    let run = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| world::squeezed(&run.text) == wanted)
        .unwrap_or_else(|| {
            panic!(
                "expected popup item {item:?}; visible runs: {:?}",
                world
                    .frame
                    .runs
                    .iter()
                    .map(|r| r.text.as_str())
                    .collect::<Vec<_>>()
            )
        })
        .clone();
    world.click(diagnostics::pointer_pixels(run.center()));
    settle(world);
}

pub(super) fn visible_assembly_pixels(world: &mut ApplicationWorld) -> usize {
    let capture = capture_framebuffer(&mut world.app().window.native);
    solid_visibility::fixture_pixel_count(&capture, &diagnostics::window_occlusions())
}

pub(super) fn green_envelope_pixels(world: &mut ApplicationWorld) -> usize {
    let capture = capture_framebuffer(&mut world.app().window.native);
    let windows = diagnostics::window_occlusions();
    let width = capture.extent[0] as usize;
    capture
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .enumerate()
        .filter(|(idx, px)| {
            let x = (idx % width) as f32;
            let y = (idx / width) as f32;
            let occluded = windows
                .iter()
                .any(|w| x >= w[0] && x < w[2] && y >= w[1] && y < w[3]);
            !occluded
                && px[1] > 60
                && px[1] > px[0].saturating_add(25)
                && px[1] > px[2].saturating_add(25)
        })
        .count()
}

pub(super) fn assert_assembly_unchanged(world: &mut ApplicationWorld) {
    assert_eq!(world.state().document_type, Some(DOCUMENT_ASSEMBLY));
    let browser = world.state().browser.expect("expected assembly browser");
    assert_eq!(browser.occurrences.len(), 2);
    assert!(browser.occurrences.iter().all(|occ| !occ.hidden));
}

#[given(
    "the user places two visible occurrences of \"fixtures/cad/extrusion/extrusion-rect-8mm.opd\" in that assembly"
)]
fn place_two_visible_occurrences_quoted(world: &mut ApplicationWorld) {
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
    assert_assembly_unchanged(world);
}

#[given("the saved probe assembly \"fixtures/cad/suppression-two-occurrences.oad\" is active")]
#[given("a fresh disposable copy of \"fixtures/cad/suppression-two-occurrences.oad\" is active")]
#[given(
    "a fresh disposable copy of \"fixtures/cad/suppression-two-occurrences.oad\" is active with two overlapping visible occurrences"
)]
fn saved_probe_assembly_active(world: &mut ApplicationWorld) {
    let path = stage_disposable_assembly(world, "assembly-simplify-probe", SUPPRESSION_TWO_SRC);
    world.saved_path = Some(path.clone());
    world.open_fixture(&path);
    settle(world);
    assert_assembly_unchanged(world);
}

#[given("the assembly is unchanged from its saved state")]
fn assembly_unchanged_from_saved(world: &mut ApplicationWorld) {
    assert_assembly_unchanged(world);
}

#[when("the user chooses Simplify")]
#[when("the user chooses Simplify again")]
pub(super) fn user_chooses_simplify(world: &mut ApplicationWorld) {
    assert!(
        world.run_is_enabled("Simplify"),
        "expected Simplify ribbon command to be enabled"
    );
    world.click_text("Simplify");
    settle(world);
}

pub(crate) fn select_simplify_item_if_open(world: &mut ApplicationWorld, label: &str) -> bool {
    if diagnostics::window_geometry(SIMPLIFY_WINDOW).is_none() {
        return false;
    }
    let is_envelope_type = matches!(
        label,
        "Orthogonal Bounding Box"
            | "Oriented Minimum Bounding Box"
            | "Oriented Minimum Bounding Cylinder"
    );
    let wanted = world::squeezed(label);
    let popup_open = world
        .frame
        .runs
        .iter()
        .any(|run| world::squeezed(&run.text) == wanted);
    if !popup_open {
        if is_envelope_type {
            expand_section(world, "Replace with Envelopes");
            click_combo_beside(world, "Type");
        } else {
            click_combo_beside(world, "Preset");
        }
    }
    click_popup_item(world, label);
    true
}

#[then("the MCAD Software reports that the assembly must be saved before the Simplify operation")]
fn reports_assembly_must_be_saved(world: &mut ApplicationWorld) {
    let text = simplify_panel_text(world);
    assert!(
        text.contains("mustbesaved"),
        "expected save-required message in Simplify window, saw {text:?}"
    );
}

#[then("the message offers an OK action")]
fn message_offers_ok(world: &mut ApplicationWorld) {
    let _ = world.run_in_window(SIMPLIFY_WINDOW, "OK");
    assert!(world.run_is_enabled("OK"));
}

#[then("the message closes")]
fn message_closes(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry(SIMPLIFY_WINDOW).is_none());
}

#[then("no Save As dialog is opened")]
#[then("no Save As dialog opens")]
fn no_save_as_dialog(_world: &mut ApplicationWorld) {
    assert!(diagnostics::window_geometry("Save As").is_none());
}

#[then("a Simplify properties panel opens beside the assembly workspace")]
fn simplify_panel_opens_beside_workspace(world: &mut ApplicationWorld) {
    let (panel_pos, panel_size) = diagnostics::window_geometry(SIMPLIFY_WINDOW)
        .expect("expected Simplify properties panel to be open");
    assert!(panel_size[0] >= 200.0 && panel_size[1] >= 240.0);
    if let Some((browser_pos, browser_size)) = diagnostics::window_geometry("Model") {
        assert!(panel_pos[0] >= browser_pos[0] + browser_size[0] - 8.0);
    }
    assert_eq!(world.state().document_type, Some(DOCUMENT_ASSEMBLY));
}

#[then(
    "the panel offers Input, Replace with Envelopes, Exclude Components and Remove Features sections"
)]
fn panel_offers_four_sections(world: &mut ApplicationWorld) {
    for title in [
        "Input",
        "Replace with Envelopes",
        "Exclude Components",
        "Remove Features",
    ] {
        let _ = find_run_in_simplify_scrolling(world, title);
    }
}

#[then("the Output section is expanded")]
fn output_section_is_expanded(world: &mut ApplicationWorld) {
    assert!(section_is_expanded(world, "Output"));
}

#[then("the panel offers Type, Template, Name, Location, BOM Structure and Style controls")]
fn panel_offers_output_controls(world: &mut ApplicationWorld) {
    for label in [
        "Type",
        "Template",
        "Name",
        "Location",
        "BOM Structure",
        "Style",
    ] {
        let _ = find_run_in_simplify_scrolling(world, label);
    }
}

#[then("OK and Cancel are available")]
fn ok_and_cancel_available(world: &mut ApplicationWorld) {
    let _ = world.run_in_window(SIMPLIFY_WINDOW, "OK");
    let _ = world.run_in_window(SIMPLIFY_WINDOW, "Cancel");
    assert!(world.run_is_enabled("OK"));
    assert!(world.run_is_enabled("Cancel"));
}

#[then("the saved probe assembly remains active and unchanged")]
#[then("the disposable probe assembly remains active and unchanged")]
#[then("the disposable probe assembly remains unchanged")]
fn probe_assembly_remains_active_and_unchanged(world: &mut ApplicationWorld) {
    assert_assembly_unchanged(world);
}

#[when(
    "the user expands Input, Replace with Envelopes, Exclude Components, Remove Features, Output and Advanced Properties"
)]
fn expand_all_six_sections(world: &mut ApplicationWorld) {
    for title in [
        "Input",
        "Replace with Envelopes",
        "Exclude Components",
        "Remove Features",
        "Output",
        "Advanced Properties",
    ] {
        expand_section(world, title);
    }
}

#[then("all six Simplify sections are expanded")]
#[then("all six Simplify sections remain expanded")]
fn all_six_sections_expanded(world: &mut ApplicationWorld) {
    for title in [
        "Input",
        "Replace with Envelopes",
        "Exclude Components",
        "Remove Features",
        "Output",
        "Advanced Properties",
    ] {
        assert!(
            section_is_expanded(world, title),
            "expected section {title:?} to be expanded"
        );
    }
}
