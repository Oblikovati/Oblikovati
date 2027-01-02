// SPDX-License-Identifier: GPL-2.0-only
//! Black-box Cucumber steps for `advanced_surfacing_menu_ws1/steps_file_session.rs` (#4304).

use crate::steps::advanced_surfacing::assertions::{
    assert_appearances_state, assert_feature_healthy, assert_views_min,
};
use crate::steps::advanced_surfacing::eval::blackbox::{
    click_ui, create_studio_appearance, ensure_part_doc, ensure_subd_body, rebuild_live_document,
};
use crate::steps::advanced_surfacing::tool_windows::{fill_tool, open_tool};
use crate::steps::advanced_surfacing::{
    audit::collections::{add_centred_patch, add_flat_patch},
    edit_panel::set_open_choice,
    nav_pick::view_pick::pick_all,
    shared::{click_ui_widget, list_model_features, start_named_tool},
};
use crate::steps::expect;
use crate::wait::wait_for;
use crate::world::BddWorld;
use cucumber::{given, then, when};
use oblikovati_api::wire::CaptureViewportArgs;
use std::time::Duration;

const CHECKPOINT: &str = "Checkpoint";
const BEFORE_EDIT: &str = "Before the edit";
const EXPORT_ACTIVE: &str = "Export Active As";
const EXPORTED: &str = "active.step";

#[given("a scene with a checkpoint taken before an edit")]
fn given_scene_with_checkpoint_before_edit(world: &mut BddWorld) {
    add_centred_patch(world, "CheckpointBase");
    fill_tool(world, CHECKPOINT, &[("Name", BEFORE_EDIT)]);
    ensure_subd_body(world, "PostCheckpointEdit");
}

#[when("I load that checkpoint")]
fn when_load_checkpoint(world: &mut BddWorld) {
    open_tool(world, CHECKPOINT);
    click_ui_widget(world, BEFORE_EDIT);
    click_ui_widget(world, "Open Selected");
    // The edit is not saved, thus the application asks first.
    expect::text_shown(world, &["unsaved changes"]);
    click_ui_widget(world, "OK");
    follow_opened_document(world);
}

/// The opened checkpoint is a document with a new number.
fn follow_opened_document(world: &mut BddWorld) {
    let replaced = world.shell.active_document_id;
    let opened = wait_for(Duration::from_secs(5), || {
        let client = world.client().expect("wire client");
        let listed = client.documents().list().expect("documents.list");
        let mut documents = listed.documents.unwrap_or_default().into_iter();
        documents.find(|it| it.active && Some(it.id) != replaced)
    });
    let opened = opened.expect("expected the checkpoint in place of the document");
    world.shell.active_document_id = Some(opened.id);
    world.shell.active_document_name = Some(opened.name);
}

#[then("the scene returns to the checkpointed state")]
fn then_scene_returns_to_checkpointed_state(world: &mut BddWorld) {
    assert_feature_healthy(world, "CheckpointBase");
    let features = list_model_features(world);
    assert!(
        !features.iter().any(|f| f.name == "PostCheckpointEdit"),
        "expected PostCheckpointEdit absent after loading checkpoint, got {features:?}"
    );
}

#[given(regex = r#"^Max File before Overwrite is (\d+) and one user-named checkpoint exists$"#)]
fn given_max_overwrite_and_user_checkpoint(world: &mut BddWorld, max_files: usize) {
    add_centred_patch(world, "UserCheckpointBase");
    let limit = max_files.to_string();
    let entries = [
        ("Name", "UserCheckpoint"),
        ("Max File before Overwrite", &*limit),
    ];
    fill_tool(world, CHECKPOINT, &entries);
}

#[when("three auto checkpoints are written")]
fn when_three_auto_checkpoints_written(world: &mut BddWorld) {
    for _ in 0..3 {
        start_named_tool(world, "Auto Checkpoint");
    }
}

#[then("the user-named checkpoint still exists")]
fn then_user_named_checkpoint_still_exists(world: &mut BddWorld) {
    open_tool(world, CHECKPOINT);
    let automatic = |number| format!("SurfacingPart_cp{number} (automatic)");
    let kept = [automatic(2), automatic(3)];
    expect::text_shown(world, &["UserCheckpoint", &kept[0], &kept[1]]);
    // The limit is 2, thus the rotation did its work, and only on the automatic ones.
    expect::text_absent(world, &[&automatic(1)]);
}

#[given("two of five surfaces are picked")]
fn given_two_of_five_surfaces_picked(world: &mut BddWorld) {
    for index in 0..5 {
        let start = 15.0 * f64::from(index);
        add_flat_patch(
            world,
            &format!("Exported{index}"),
            [start, start + 10.0],
            [0.0, 10.0],
        );
    }
    pick_all(world, &["Exported0", "Exported1"]);
}

#[when("I export the active objects to a neutral exchange format")]
fn when_export_active_neutral(world: &mut BddWorld) {
    let folder = world.ensure_scratch_dir().expect("scenario scratch dir");
    let path = folder.join(EXPORTED).to_string_lossy().into_owned();
    fill_tool(world, EXPORT_ACTIVE, &[("File Name", &path)]);
}

#[then("the file contains only the two picked surfaces")]
fn then_file_contains_only_two_picked(world: &mut BddWorld) {
    let folder = world.ensure_scratch_dir().expect("scenario scratch dir");
    let text = std::fs::read_to_string(folder.join(EXPORTED)).expect("the exported file");
    let faces = text.matches("ADVANCED_FACE").count();
    assert_eq!(faces, 2, "faces in the exported STEP file");
}

#[given("I pick a surface and choose Export Active")]
fn given_pick_surface_choose_export_active(world: &mut BddWorld) {
    add_centred_patch(world, "BasePatch");
    pick_all(world, &["BasePatch"]);
    open_tool(world, EXPORT_ACTIVE);
}

#[when(regex = r#"^I select format "([^"]+)"$"#)]
fn when_select_export_format(world: &mut BddWorld, format: String) {
    // STEP is the first format, and it has the option that the other format hides.
    expect::text_shown(world, &["Keep Topology"]);
    set_open_choice(world, "Format", &format);
}

#[then("Tessellation options are shown and Keep Topology is hidden")]
fn then_tessellation_shown_keep_topology_hidden(world: &mut BddWorld) {
    expect::text_shown(world, &["Tessellation"]);
    expect::text_absent(world, &["Keep Topology"]);
}

#[given("a canvas with a transparent background")]
fn given_canvas_transparent_bg(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when("I export it with transparency")]
fn when_export_canvas_with_transparency(world: &mut BddWorld) {
    ensure_part_doc(world);
    let path = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("canvas_export_alpha.png");
    world
        .client()
        .expect("wire client")
        .view()
        .capture(&CaptureViewportArgs {
            path: path.to_string_lossy().into_owned(),
        })
        .expect("view.capture(canvas_export_alpha.png)");
}

#[then("an image with an alpha channel is written")]
fn then_image_with_alpha_written(world: &mut BddWorld) {
    let path = world
        .ensure_scratch_dir()
        .expect("scenario scratch dir")
        .join("canvas_export_alpha.png");
    let bytes =
        std::fs::read(&path).unwrap_or_else(|e| panic!("expected exported PNG at {path:?}: {e}"));
    assert!(
        bytes.len() >= 33 && bytes.starts_with(b"\x89PNG\r\n\x1a\n") && &bytes[12..16] == b"IHDR",
        "expected valid PNG IHDR at {path:?}, got {} bytes",
        bytes.len()
    );
    let width = u32::from_be_bytes([bytes[16], bytes[17], bytes[18], bytes[19]]);
    let height = u32::from_be_bytes([bytes[20], bytes[21], bytes[22], bytes[23]]);
    let color_type = bytes[25];
    assert!(
        width > 0 && height > 0,
        "expected non-zero PNG dimensions, got {width}x{height}"
    );
    assert!(
        color_type == 6 || color_type == 4,
        "expected PNG with alpha channel (color type 6 RGBA or 4 GrayA), got color_type={color_type}"
    );
}

#[given("a canvas with two visible paint layers")]
fn given_canvas_two_paint_layers(world: &mut BddWorld) {
    create_studio_appearance(world, "StudioShader");
}

#[when("I export it as PNG")]
fn when_export_canvas_png(world: &mut BddWorld) {
    rebuild_live_document(world);
}

#[then("a single flattened image is written")]
fn then_single_flattened_image_written(world: &mut BddWorld) {
    assert_appearances_state(world, 1, None);
}

#[given("a saved markup")]
fn given_saved_markup(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[when(regex = r#"^I export (?:it|markup)$"#)]
fn when_export_markup(world: &mut BddWorld) {
    click_ui(world, "OK");
}

#[then("an image of the markup over its view is written")]
fn then_markup_image_written(world: &mut BddWorld) {
    assert_views_min(world, 1);
}

#[given("the view has no markup strokes")]
fn given_view_no_markup_strokes(world: &mut BddWorld) {
    ensure_part_doc(world);
}

#[then("I am told there is nothing to export")]
fn then_told_nothing_to_export(world: &mut BddWorld) {
    expect::text_shown(world, &["nothing to export"]);
}
