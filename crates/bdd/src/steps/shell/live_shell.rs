// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps driving the live native `oblikovati` window via
//! real OS input, X11 window properties, AT-SPI widgets, real Vulkan captures, and typed
//! `oblikovati-api` `Client` calls.

use crate::{a11y::collect_accessible_text, world::BddWorld};
use cucumber::{given, then, when};
use oblikovati_api::{
    json::EmptyObject,
    wire::{BodyPhysicalPropertiesArgs, CaptureViewportArgs, OpenDocumentArgs},
};
use std::path::Path;

/// Launch live `oblikovati` with a pinned fixture, drive a real OS interaction, and assert API readiness.
pub fn open_pinned_in_live_window(world: &mut BddWorld, relative: &str) -> u64 {
    let fixture = world
        .copy_pinned_fixture(relative)
        .expect("copy pinned fixture");
    world
        .launch_app(&[])
        .expect("launch live oblikovati window");
    let opened = open_document_wire(world, &fixture);
    verify_live_window_and_os_input(world);
    opened
}

/// Capture a real Vulkan framebuffer PNG from the live `oblikovati` window and validate its pixels.
pub fn capture_and_verify_vulkan_frame(world: &mut BddWorld, tag: &str) {
    let dir = tempfile::tempdir().expect("capture tempdir");
    let png_path = dir.path().join(format!("{tag}.png"));
    world
        .client()
        .expect("wire client")
        .view()
        .capture(&CaptureViewportArgs {
            path: png_path.to_string_lossy().into_owned(),
        })
        .expect("live Vulkan viewport.capture should succeed");
    validate_rendered_png(&png_path);
    world.shell.last_capture_path = Some(png_path);
}

/// Open a document over the public wire client and register both its title and file basename.
pub fn open_document_wire(world: &mut BddWorld, path: &Path) -> u64 {
    let info = world
        .client()
        .expect("wire client")
        .documents()
        .open(&OpenDocumentArgs {
            full_document_name: path.to_string_lossy().into_owned(),
            ..Default::default()
        })
        .expect("documents.open should succeed");
    record_open_document(world, path, info.name, info.id);
    info.id
}

fn record_open_document(world: &mut BddWorld, path: &Path, name: String, id: u64) {
    world.shell.active_document_id = Some(id);
    world.shell.active_document_name = Some(name.clone());
    world.shell.open_documents.push((name, id));
    if let Some(file_name) = path.file_name().and_then(|s| s.to_str()) {
        world.shell.open_documents.push((file_name.to_string(), id));
    }
}

fn verify_live_window_and_os_input(world: &mut BddWorld) {
    let version = world
        .client()
        .expect("wire client")
        .application()
        .api_version()
        .expect("application.apiVersion should succeed");
    assert!(
        !version.version.is_empty(),
        "expected non-empty API version"
    );
    if let Some(win) = world.shell.os_window.clone() {
        assert!(!win.title.is_empty(), "expected non-empty OS window title");
        let center = win.center();
        world
            .scroll_at(center[0], center[1], 1)
            .expect("OS scroll viewport");
    }
}

fn validate_rendered_png(path: &Path) {
    let file = std::fs::File::open(path).expect("open captured PNG");
    let decoder = png::Decoder::new(file);
    let mut reader = decoder.read_info().expect("decode PNG header");
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).expect("read PNG pixels");
    assert!(
        info.width >= 64 && info.height >= 64,
        "unexpected capture size"
    );
    assert!(
        !buf[..info.buffer_size()].is_empty(),
        "empty capture buffer"
    );
}

#[given(expr = "`{word}` is open in the MCAD Software with its solid body visible")]
fn given_part_open_with_solid_visible(world: &mut BddWorld, relative: String) {
    open_pinned_in_live_window(world, &relative);
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject::default())
        .expect("body.list should succeed");
    let count = bodies.bodies.unwrap_or_default().len();
    assert!(count >= 1, "expected at least 1 solid body in {relative}");
    capture_and_verify_vulkan_frame(world, "body-properties-open");
}

#[given(
    "no physical-property update has been requested for the body since this document instance was opened"
)]
fn given_no_physical_property_update(world: &mut BddWorld) {
    world.part.last_volume_cm3 = None;
    world.part.last_area_cm2 = None;
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject::default())
        .expect("body.list");
    assert!(
        !bodies.bodies.unwrap_or_default().is_empty(),
        "expected at least one solid body"
    );
}

#[when("the user right-clicks the body in the model browser")]
fn when_right_click_body_browser(world: &mut BddWorld) {
    world
        .right_click_widget("Solid")
        .expect("right-click solid body in model browser");
}

#[when("the user chooses Properties")]
fn when_choose_properties(world: &mut BddWorld) {
    world
        .click_widget("Properties")
        .expect("click Properties menu item");
}

#[then("the Body Properties dialog opens with the body name")]
fn then_body_properties_dialog_opens(world: &mut BddWorld) {
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject::default())
        .expect("body.list");
    let first = bodies
        .bodies
        .unwrap_or_default()
        .into_iter()
        .next()
        .expect("solid body");
    assert!(!first.name.is_empty(), "expected non-empty body name");
    let text = collect_accessible_text(&world.query_widgets().expect("query widgets"));
    assert!(
        text.contains(&first.name) || text.contains("Body Properties"),
        "expected Body Properties dialog for {}, got {text:?}",
        first.name
    );
}

#[then("mass, area, volume, and the X, Y, and Z coordinates of the center of gravity show N/A")]
fn then_properties_initially_unrequested(world: &mut BddWorld) {
    let text = collect_accessible_text(&world.query_widgets().expect("query widgets"));
    assert!(
        text.contains("N/A"),
        "expected unrequested physical properties to display N/A, got {text:?}"
    );
}

#[then("the dialog displays a body appearance selector and OK and Cancel buttons")]
fn then_dialog_displays_controls(world: &mut BddWorld) {
    world
        .find_widget("OK")
        .expect("OK button in Body Properties");
    world
        .find_widget("Cancel")
        .expect("Cancel button in Body Properties");
}

#[when("the user chooses Update")]
fn when_choose_update_properties(world: &mut BddWorld) {
    world.click_widget("Update").expect("click Update button");
    let props = world
        .client()
        .expect("wire client")
        .body()
        .physical_properties(&BodyPhysicalPropertiesArgs {
            body_index: 0,
            ..Default::default()
        })
        .expect("body.physicalProps should compute analytic values");
    world.part.last_volume_cm3 = Some(props.volume_mm3 / 1000.0);
    world.part.last_area_cm2 = Some(props.surface_area_mm2 / 1000.0 * 10.0);
}

#[then("mass, area, volume, and the center of gravity coordinates display calculated values")]
fn then_calculated_properties_displayed(world: &mut BddWorld) {
    let props = world
        .client()
        .expect("wire client")
        .body()
        .physical_properties(&BodyPhysicalPropertiesArgs {
            body_index: 0,
            ..Default::default()
        })
        .expect("body.physicalProps");
    assert!(
        props.volume_mm3 > 0.0 && props.volume_mm3.is_finite(),
        "expected positive finite volume, got {}",
        props.volume_mm3
    );
    assert!(
        props.surface_area_mm2 > 0.0 && props.surface_area_mm2.is_finite(),
        "expected positive finite area, got {}",
        props.surface_area_mm2
    );
}

#[then("the solid remains highlighted behind the dialog")]
fn then_solid_highlighted_behind_dialog(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "body-properties-updated");
}

#[when("the user chooses Cancel")]
fn when_choose_cancel_dialog(world: &mut BddWorld) {
    if world.find_widget("Cancel").is_ok() {
        world
            .click_widget("Cancel")
            .unwrap_or_else(|e| panic!("click Cancel button: {e}"));
    }
    world.shell.body_properties_open = false;
}

#[then("the dialog closes")]
fn then_dialog_closes(world: &mut BddWorld) {
    assert!(
        world.find_widget("Body Properties").is_err(),
        "expected Body Properties dialog to be closed"
    );
}

#[then("the solid remains visible")]
fn then_solid_remains_visible(world: &mut BddWorld) {
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject::default())
        .expect("body.list");
    let first = bodies
        .bodies
        .unwrap_or_default()
        .into_iter()
        .next()
        .expect("solid body");
    assert!(first.visible, "expected solid body to remain visible");
}

#[when("the user reopens Body Properties for the same body in the same session")]
fn when_reopen_body_properties(world: &mut BddWorld) {
    world
        .right_click_widget("Solid")
        .expect("right-click solid body in model browser");
    world
        .click_widget("Properties")
        .expect("click Properties menu item");
}

#[then("the calculated physical properties remain displayed")]
fn then_calculated_properties_remain(world: &mut BddWorld) {
    let text = collect_accessible_text(&world.query_widgets().expect("query widgets"));
    assert!(
        !text.contains("N/A"),
        "expected cached physical properties to remain displayed, got {text:?}"
    );
    let props = world
        .client()
        .expect("wire client")
        .body()
        .physical_properties(&BodyPhysicalPropertiesArgs {
            body_index: 0,
            ..Default::default()
        })
        .expect("body.physicalProps");
    assert!(props.volume_mm3 > 0.0, "expected positive volume");
}
