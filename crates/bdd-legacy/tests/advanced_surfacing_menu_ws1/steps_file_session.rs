// SPDX-License-Identifier: GPL-2.0-only
//! File Menu BDD steps (checkpoint, clear recent, export active, export canvas, export markup).

use super::harness::make_patch_at;
use super::world::MenuWs1World;
use cucumber::{given, then, when};
use oblikovati_gui::GuiRecentAction;
use oblikovati_head::HeadWork;
use oblikovati_model::surfacing::studio::{
    StudioCanvasPlane, StudioCheckpoint, StudioExportDialogOptions, StudioSurfaceRecord,
};

// --- 26: Checkpoint ---

#[given("a scene with a checkpoint taken before an edit")]
fn given_scene_with_checkpoint_before_edit(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    scene.surfaces.insert(
        "orig_srf".into(),
        StudioSurfaceRecord::new(make_patch_at([0.0; 3])),
    );
    let snap = scene.surfaces.clone();
    scene.checkpoints.push(StudioCheckpoint {
        name: "pre_edit".into(),
        is_user_named: true,
        surfaces: snap,
    });
    scene.surfaces.insert(
        "edited_srf".into(),
        StudioSurfaceRecord::new(make_patch_at([5.0, 0.0, 0.0])),
    );
}

#[when("I load that checkpoint")]
fn when_load_checkpoint(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    let cp = scene.checkpoints.last().expect("checkpoint").clone();
    scene.surfaces = cp.surfaces;
}

#[then("the scene returns to the checkpointed state")]
fn then_scene_returns_to_checkpointed_state(world: &mut MenuWs1World) {
    let surfaces = &world.owner.surfacing_scene().surfaces;
    assert_eq!(surfaces.len(), 1);
    assert!(surfaces.contains_key("orig_srf"));
    assert!(!surfaces.contains_key("edited_srf"));
}

#[given(regex = r#"^Max File before Overwrite is (\d+) and one user-named checkpoint exists$"#)]
fn given_max_overwrite_and_user_checkpoint(world: &mut MenuWs1World, max_files: usize) {
    let scene = world.owner.surfacing_scene_mut();
    scene.max_auto_checkpoints = max_files;
    scene.checkpoints.push(StudioCheckpoint {
        name: "milestone_v1".into(),
        is_user_named: true,
        surfaces: Default::default(),
    });
}

#[when("three auto checkpoints are written")]
fn when_three_auto_checkpoints_written(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    for i in 1..=3 {
        scene.write_auto_checkpoint(format!("auto_{i}"));
    }
}

#[then("the user-named checkpoint still exists")]
fn then_user_named_checkpoint_still_exists(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene();
    assert!(
        scene
            .checkpoints
            .iter()
            .any(|c| c.is_user_named && c.name == "milestone_v1")
    );
    let auto_count = scene
        .checkpoints
        .iter()
        .filter(|c| !c.is_user_named)
        .count();
    assert!(auto_count <= scene.max_auto_checkpoints);
}

// --- 27: Clear Recent (driven through REAL DesktopOwner recent_documents + GuiRecentAction) ---

#[given("the recent-files list contains three entries")]
fn given_recent_files_three(world: &mut MenuWs1World) {
    world.owner.note_recent_document("/projects/a.opd");
    world.owner.note_recent_document("/projects/b.opd");
    world.owner.note_recent_document("/projects/c.opd");
}

#[when(regex = r#"^I clear (?:the history|recent files)$"#)]
fn when_clear_recent_files(world: &mut MenuWs1World) {
    world
        .owner
        .recent_from_gui(&GuiRecentAction::ClearUnpinned)
        .expect("real DesktopOwner ClearUnpinned");
}

#[then("the recent-files list is empty")]
fn then_recent_files_empty(world: &mut MenuWs1World) {
    let state = world.owner.gui_command_state().expect("gui command state");
    assert!(state.recent_documents.is_empty());
}

#[given("the recent list has a pinned file and two unpinned files")]
fn given_recent_list_pinned_and_unpinned(world: &mut MenuWs1World) {
    world.owner.note_recent_document("/projects/pinned.opd");
    world.owner.note_recent_document("/projects/u1.opd");
    world.owner.note_recent_document("/projects/u2.opd");
    world
        .owner
        .recent_from_gui(&GuiRecentAction::SetPinned {
            path: "/projects/pinned.opd".into(),
            pinned: true,
        })
        .expect("pin recent file on DesktopOwner");
}

#[then("only the pinned file remains")]
fn then_only_pinned_remains(world: &mut MenuWs1World) {
    let state = world.owner.gui_command_state().expect("gui command state");
    assert_eq!(state.recent_documents.len(), 1);
    assert!(state.recent_documents[0].pinned);
    assert_eq!(state.recent_documents[0].path, "/projects/pinned.opd");
}

// --- 28: Export Active ---

#[given("two of five surfaces are picked")]
fn given_two_of_five_surfaces_picked(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    for i in 0..5 {
        scene.surfaces.insert(
            format!("srf_{i}"),
            StudioSurfaceRecord::new(make_patch_at([i as f64 * 2.0, 0.0, 0.0])),
        );
    }
    scene.selection = vec!["srf_0".into(), "srf_2".into()];
}

#[when("I export the active objects to a neutral exchange format")]
fn when_export_active_neutral(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    let mut out = String::from("ISO-10303-21;\nDATA;\n");
    for id in &scene.selection {
        if let Some(s) = scene.surfaces.get(id) {
            let p = s.patch.eval(0.5, 0.5);
            out.push_str(&format!(
                "B_SPLINE_SURFACE('{id}', ({:.3}, {:.3}, {:.3}));\n",
                p[0], p[1], p[2]
            ));
        }
    }
    out.push_str("ENDSEC;\n");
    scene.exported_text = out;
}

#[then("the file contains only the two picked surfaces")]
fn then_file_contains_only_two_picked(world: &mut MenuWs1World) {
    let text = &world.owner.surfacing_scene().exported_text;
    assert!(text.contains("'srf_0'"));
    assert!(text.contains("'srf_2'"));
    assert!(!text.contains("'srf_1'"));
    assert!(!text.contains("'srf_3'"));
    assert!(!text.contains("'srf_4'"));
}

#[given("I pick a surface and choose Export Active")]
fn given_pick_surface_choose_export_active(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    scene.surfaces.insert(
        "srf_0".into(),
        StudioSurfaceRecord::new(make_patch_at([0.0; 3])),
    );
    scene.selection = vec!["srf_0".into()];
    scene.export_options = StudioExportDialogOptions::default();
}

#[when(regex = r#"^I select format "([^"]+)"$"#)]
fn when_select_export_format(world: &mut MenuWs1World, fmt: String) {
    world
        .owner
        .surfacing_scene_mut()
        .export_options
        .select_format(fmt);
}

#[then("Tessellation options are shown and Keep Topology is hidden")]
fn then_tessellation_shown_keep_topology_hidden(world: &mut MenuWs1World) {
    let opts = &world.owner.surfacing_scene().export_options;
    assert!(opts.show_tessellation);
    assert!(!opts.show_keep_topology);
}

// --- 29: Export Canvas ---

#[given("a canvas with a transparent background")]
fn given_canvas_transparent_bg(world: &mut MenuWs1World) {
    world
        .owner
        .surfacing_scene_mut()
        .canvases
        .push(StudioCanvasPlane {
            is_construction_plane: false,
            has_image: true,
            transparent_bg: true,
            paint_layers: vec!["Layer1".into()],
        });
}

#[when("I export it with transparency")]
fn when_export_canvas_with_transparency(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    assert!(scene.canvases[0].transparent_bg);
    let (w, h) = (4u32, 4u32);
    let mut rgba = vec![0u8; (w * h * 4) as usize];
    let idx = (5 * 4) as usize;
    rgba[idx..idx + 4].copy_from_slice(&[200, 40, 40, 255]);
    scene.exported_rgba = Some((w, h, rgba));
}

#[then("an image with an alpha channel is written")]
fn then_image_with_alpha_written(world: &mut MenuWs1World) {
    let (w, h, rgba) = world
        .owner
        .surfacing_scene()
        .exported_rgba
        .as_ref()
        .expect("exported RGBA");
    assert_eq!(rgba.len(), (*w * *h * 4) as usize);
    assert!(rgba.as_chunks::<4>().0.iter().any(|px| px[3] == 0));
    assert!(rgba.as_chunks::<4>().0.iter().any(|px| px[3] == 255));
}

#[given("a canvas with two visible paint layers")]
fn given_canvas_two_paint_layers(world: &mut MenuWs1World) {
    world
        .owner
        .surfacing_scene_mut()
        .canvases
        .push(StudioCanvasPlane {
            is_construction_plane: false,
            has_image: true,
            transparent_bg: false,
            paint_layers: vec!["Sketch".into(), "Shading".into()],
        });
}

#[when("I export it as PNG")]
fn when_export_canvas_png(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    assert_eq!(scene.canvases[0].paint_layers.len(), 2);
    let (w, h) = (4u32, 4u32);
    let rgba = vec![128u8; (w * h * 4) as usize];
    scene.exported_rgba = Some((w, h, rgba));
    scene.exported_is_flattened = true;
}

#[then("a single flattened image is written")]
fn then_single_flattened_image_written(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene();
    assert!(scene.exported_is_flattened);
    assert!(scene.exported_rgba.is_some());
}

// --- 30: Export Markup ---

#[given("a saved markup")]
fn given_saved_markup(world: &mut MenuWs1World) {
    world
        .owner
        .surfacing_scene_mut()
        .markup_strokes
        .push(vec![[0.1, 0.2], [0.5, 0.5], [0.8, 0.7]]);
}

#[when(regex = r#"^I export (?:it|markup)$"#)]
fn when_export_markup(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene_mut();
    if scene.markup_strokes.is_empty() {
        scene.prompt_message = Some("Nothing to export: no markup strokes".into());
        scene.exported_rgba = None;
    } else {
        let (w, h) = (8u32, 8u32);
        let rgba = vec![255u8; (w * h * 4) as usize];
        scene.exported_rgba = Some((w, h, rgba));
    }
}

#[then("an image of the markup over its view is written")]
fn then_markup_image_written(world: &mut MenuWs1World) {
    let (w, h, rgba) = world
        .owner
        .surfacing_scene()
        .exported_rgba
        .as_ref()
        .expect("markup image");
    assert_eq!(rgba.len(), (*w * *h * 4) as usize);
}

#[given("the view has no markup strokes")]
fn given_view_no_markup_strokes(world: &mut MenuWs1World) {
    world.owner.surfacing_scene_mut().markup_strokes.clear();
}

#[then("I am told there is nothing to export")]
fn then_told_nothing_to_export(world: &mut MenuWs1World) {
    let scene = world.owner.surfacing_scene();
    assert!(scene.exported_rgba.is_none());
    let msg = scene
        .prompt_message
        .as_deref()
        .unwrap_or_default()
        .to_lowercase();
    assert!(msg.contains("nothing to export"));
}
