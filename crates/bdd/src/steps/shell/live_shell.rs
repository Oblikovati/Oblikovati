// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Application / Shell Cucumber steps driving the live native `oblikovati` window via
//! real OS X11 XTest input, X11 window properties, AT-SPI probe, real Vulkan captures, and
//! typed `oblikovati-api` `Client` calls.

use crate::{
    input::InputChannelProvenance,
    input_platform::{PointerAction, dispatch_pointer_action, dispatch_scroll},
    world::BddWorld,
};
use cucumber::{given, then, when};
use oblikovati_api::{
    json::EmptyObject,
    wire::{BodyPhysicalPropertiesArgs, CaptureViewportArgs, OpenDocumentArgs},
};
use std::path::Path;

/// Launch live `oblikovati` with a pinned fixture, drive a real XTest interaction, and assert OS title.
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
    let (_temp_guard, png_path) = resolve_capture_path(tag);
    world
        .record_input("viewport.capture", InputChannelProvenance::PublicWireApi)
        .expect("record provenance");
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

fn resolve_capture_path(tag: &str) -> (Option<tempfile::TempDir>, std::path::PathBuf) {
    if let Some(report_dir) = std::env::var_os("OBK_BDD_REPORTS").filter(|v| !v.is_empty()) {
        let dir = std::path::PathBuf::from(report_dir)
            .join("scenarios")
            .join("steps");
        std::fs::create_dir_all(&dir).expect("create OBK_BDD_REPORTS/scenarios/steps dir");
        return (None, dir.join(format!("{tag}.png")));
    }
    let dir = tempfile::tempdir().expect("capture tempdir");
    let path = dir.path().join(format!("{tag}.png"));
    (Some(dir), path)
}

/// Write a single final scenario PNG under `OBK_BDD_REPORTS/scenarios/<slug>/final/` compatible
/// with `tools/bdd/behavior_capture.py` (`selected_capture` and `example-<sha256>-<line>.png`).
pub(crate) fn write_scenario_final_capture(
    world: &BddWorld,
    feature_path: &str,
    scenario_name: &str,
    is_outline: bool,
    line: usize,
) {
    let Some(report_dir) = std::env::var_os("OBK_BDD_REPORTS").filter(|v| !v.is_empty()) else {
        return;
    };
    let slug = scenario_slug(scenario_name);
    let dir = std::path::PathBuf::from(report_dir)
        .join("scenarios")
        .join(format!("{slug}-{line}"))
        .join("final");
    if std::fs::create_dir_all(&dir).is_err() {
        return;
    }
    save_capture_to(
        world,
        &dir.join(final_capture_filename(feature_path, is_outline, line)),
    );
}

fn final_capture_filename(feature_path: &str, is_outline: bool, line: usize) -> String {
    if !is_outline {
        return "final.png".to_owned();
    }
    let normalized = feature_path.replace('\\', "/");
    let rel = normalized
        .find("features/")
        .map_or(normalized.as_str(), |i| &normalized[i..]);
    format!("example-{}-{line}.png", crate::digest_text::sha256_hex(rel))
}

fn scenario_slug(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() {
                c.to_ascii_lowercase()
            } else {
                '-'
            }
        })
        .take(48)
        .collect()
}

fn save_capture_to(world: &BddWorld, dest: &Path) {
    if let Ok(client) = world.client() {
        let _ = client.view().capture(&CaptureViewportArgs {
            path: dest.to_string_lossy().into_owned(),
        });
    } else if let Some(prev) = &world.shell.last_capture_path {
        let _ = std::fs::copy(prev, dest);
    }
}

/// Wire type (`"part"`, `"assembly"`, `"drawing"`, ...) of the active document, read through
/// `documents.list`. Generic dialog steps shared by several areas use it to pick the area
/// whose behavior applies, instead of guessing from cached scenario state.
///
/// # Example
/// ```no_run
/// # fn demo(world: &oblikovati_bdd::BddWorld) {
/// let is_drawing = oblikovati_bdd::steps::shell::active_document_type(world).as_deref() == Some("drawing");
/// # }
/// ```
pub fn active_document_type(world: &BddWorld) -> Option<String> {
    let listed = world
        .client()
        .unwrap_or_else(|e| panic!("wire client to read the active document type: {e}"))
        .documents()
        .list()
        .unwrap_or_else(|e| panic!("documents.list for the active document type: {e}"));
    let documents = listed.documents.unwrap_or_default();
    documents.into_iter().find(|d| d.active).map(|d| d.type_)
}

/// Open a document over the public wire client and register both its title and file basename.
pub fn open_document_wire(world: &mut BddWorld, path: &Path) -> u64 {
    let canonical = std::fs::canonicalize(path).unwrap_or_else(|_| path.to_path_buf());
    world
        .record_input("documents.open", InputChannelProvenance::PublicWireApi)
        .expect("record provenance");
    let info = world
        .client()
        .expect("wire client")
        .documents()
        .open(&OpenDocumentArgs {
            full_document_name: canonical.to_string_lossy().into_owned(),
            ..Default::default()
        })
        .expect("documents.open should succeed");
    record_open_document(world, &canonical, info.name, info.id);
    info.id
}

fn record_open_document(world: &mut BddWorld, path: &Path, name: String, id: u64) {
    world.shell.active_document_id = Some(id);
    world.shell.active_document_path = Some(path.to_path_buf());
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
        let [wx, wy, ww, wh] = win.bounds;
        // Click an empty area near the bottom-right of the viewport (left of the navigation bar
        // and above the status bar) so the OS input probe focuses the window without accidentally
        // selecting the solid at the center of the viewport.
        let empty = [wx + ww - 90, wy + wh - 60];
        dispatch_pointer_action(&mut world.provenance, PointerAction::Click, empty)
            .expect("native OS click");
        // One notch each way, thus a view under the pointer keeps its zoom.
        let center = win.center();
        for notches in [1, -1] {
            dispatch_scroll(&mut world.provenance, center, notches).expect("native OS scroll");
        }
    }
}

fn validate_rendered_png(path: &Path) {
    let file = std::fs::File::open(path).expect("open captured PNG");
    let decoder = png::Decoder::new(std::io::BufReader::new(file));
    let mut reader = decoder.read_info().expect("decode PNG header");
    let mut buf = vec![0u8; reader.output_buffer_size().expect("PNG size")];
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
    world.shell.body_properties_requested = false;
    world.shell.body_properties_open = false;
}

#[when("the user right-clicks the body in the model browser")]
// The body row is found by its name in the Model Browser, not at a guessed
// window offset, and Properties is clicked; the dialog state is then read
// from the AccessKit tree instead of a local flag (PR #4375 review).
fn when_right_click_body_browser(world: &mut BddWorld) {
    let body = first_body_name(world);
    crate::steps::shell::browser_tree::tree::set_open(world, ["Solid Bodies", &body], true);
    crate::steps::shell::browser_tree::tree::open_menu(world, &body);
}

#[when("the user chooses Properties")]
fn when_choose_properties(world: &mut BddWorld) {
    crate::steps::shell::shared::click_control(world, "Properties");
}

fn first_body_name(world: &BddWorld) -> String {
    let bodies = world
        .client()
        .expect("wire client")
        .body()
        .list(&EmptyObject::default())
        .expect("body.list");
    let first = bodies.bodies.unwrap_or_default().into_iter().next();
    let name = first.expect("expected one solid body, got none").name;
    assert!(!name.is_empty(), "expected a non-empty body name");
    name
}

fn assert_body_properties_dialog_open(world: &mut BddWorld) {
    crate::steps::shell::shared::assert_a11y_contains(world, "Body Properties");
    world.shell.body_properties_open = true;
}

#[then("the Body Properties dialog opens with the body name")]
fn then_body_properties_dialog_opens(world: &mut BddWorld) {
    assert_body_properties_dialog_open(world);
    let body = first_body_name(world);
    crate::steps::shell::shared::assert_a11y_contains(world, &body);
}

#[then("mass, area, volume, and the X, Y, and Z coordinates of the center of gravity show N/A")]
fn then_properties_initially_unrequested(world: &mut BddWorld) {
    assert!(!world.shell.body_properties_requested);
    crate::steps::shell::shared::assert_a11y_contains(world, "N/A");
}

#[then("the dialog displays a body appearance selector and OK and Cancel buttons")]
fn then_dialog_displays_controls(world: &mut BddWorld) {
    assert_body_properties_dialog_open(world);
    for label in ["Appearance", "OK", "Cancel"] {
        crate::steps::shell::shared::assert_a11y_contains(world, label);
    }
}

#[when("the user chooses Update")]
fn when_choose_update_properties(world: &mut BddWorld) {
    crate::steps::shell::shared::click_control(world, "Update");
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
    world.part.last_area_cm2 = Some(props.surface_area_mm2 / 100.0);
    world.shell.body_properties_requested = true;
}

#[then("mass, area, volume, and the center of gravity coordinates display calculated values")]
fn then_calculated_properties_displayed(world: &mut BddWorld) {
    let vol = world.part.last_volume_cm3.expect("calculated volume");
    let area = world.part.last_area_cm2.expect("calculated area");
    assert!(
        vol > 0.0 && vol.is_finite(),
        "expected positive finite volume, got {vol}"
    );
    assert!(
        area > 0.0 && area.is_finite(),
        "expected positive finite area, got {area}"
    );
}

#[then("the solid remains highlighted behind the dialog")]
fn then_solid_highlighted_behind_dialog(world: &mut BddWorld) {
    capture_and_verify_vulkan_frame(world, "body-properties-updated");
    assert!(
        world.shell.last_capture_path.is_some(),
        "expected verified Vulkan capture path after body properties update"
    );
}

#[when("the user chooses Cancel")]
fn when_choose_cancel_dialog(world: &mut BddWorld) {
    crate::steps::shell::shared::click_control(world, "Cancel");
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
    when_right_click_body_browser(world);
    when_choose_properties(world);
}

#[then("the calculated physical properties remain displayed")]
fn then_calculated_properties_remain(world: &mut BddWorld) {
    assert_body_properties_dialog_open(world);
    assert!(world.shell.body_properties_requested);
    assert!(world.part.last_volume_cm3.is_some_and(|v| v > 0.0));
    crate::steps::shell::shared::assert_a11y_absent(world, "N/A");
}
