// SPDX-License-Identifier: GPL-2.0-only
//! Unit & headless integration tests for `DesktopRuntime`, `DisplayHost`, scene upload,
//! keyboard routing, Model Browser unified edit, `AccessKit`, and zero-Martensite isolation.

mod accessibility_node_tests;
mod accessibility_tests;
mod addin_ui_state_tests;
mod alias_key_tests;
mod angle_field_tests;
mod api_inventory_tests;
mod appearance_windows_tests;
mod application_options_tests;
mod assembly_feature_panels_tests;
mod assembly_panel_helper_tests;
mod assembly_panel_picks_tests;
mod assembly_panels_tests;
mod assembly_simplify_tests;
mod assembly_surface_pick_tests;
mod assembly_work_planes_tests;
mod auto_dimension_tests;
mod bill_window_tests;
mod body_visibility_tests;
mod camera_tests;
mod center_of_gravity_tests;
mod client_graphics_tests;
mod client_leftovers_tests;
mod close_loop_tests;
mod close_prompt_tests;
mod closed_sketch_pick_tests;
mod color_scheme_tests;
mod command_words_tests;
mod component_copies_tests;
mod component_creation_tests;
mod component_pattern_tests;
mod component_properties_tests;
mod constraint_notice_tests;
mod constraint_settings_tests;
mod created_mark_tests;
mod curve_overlay_tests;
mod cut_edges_tests;
mod datum_item_sort_tests;
mod deferred_drawing_tests;
mod design_view_tests;
mod dimension_pick_tests;
mod dimension_placement_tests;
mod dimension_properties_tests;
mod dimension_visibility_tests;
mod document_loading_tests;
mod document_projection_tests;
mod document_settings_tests;
mod document_window_tests;
mod drawing_canvas_tests;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
mod drawing_window_tests;
mod event_branch_tests;
mod express_producer_tests;
mod extrude_side_tests;
mod face_profile_tests;
mod feature_dimensions_tests;
mod feature_preview_tests;
mod finish_history_tests;
mod format_text_tests;
mod frame_command_guard_tests;
mod free_move_tests;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
mod front_picture_tests;
mod gizmo_tests;
mod hidden_datums_tests;
mod in_place_edit_tests;
mod joint_corner_tests;
mod joint_manipulator_tests;
mod keymap_tests;
mod line_menu_tests;
mod live_clipping_tests;
mod marking_menu_tests;
mod model_pictures_tests;
mod model_selection_tests;
mod native_loop_tests;
mod navigation_tests;
mod object_looks_tests;
mod offset_menu_tests;
mod origin_items_tests;
mod panel_parameter_tests;
mod panel_patch_tests;
mod panel_presets_tests;
mod parameter_editor_tests;
mod parameter_window_tests;
mod part_analysis_tests;
pub(super) mod part_panel_picks_tests;
mod part_panels_tests;
mod pattern_menu_tests;
mod place_component_tests;
mod placement_guides_tests;
mod point_cloud_tests;
mod project_files_tests;
mod project_geometry_tests;
mod prompt_modals_tests;
mod relationship_motion_tests;
mod relationship_window_tests;
mod ribbon_area_tests;
mod ribbon_command_guard_tests;
mod runtime_source_tests;
mod section_preview_tests;
mod selected_item_menu_tests;
mod shape_primitives_tests;
pub(super) mod sheet_view_tests;
mod shell_actions_tests;
mod shell_panels_failure_tests;
mod shell_panels_tests;
mod shell_properties;
mod sketch3d_equation_tests;
mod sketch3d_line_arc_tests;
mod sketch3d_panels_tests;
mod sketch3d_picks_tests;
mod sketch3d_selector_tests;
mod sketch3d_sync_tests;
mod sketch_annotation_tests;
mod sketch_blocks_tests;
mod sketch_bridge_tests;
mod sketch_chamfer_tests;
mod sketch_dimension_menu_tests;
mod sketch_equation_tests;
mod sketch_format_rows_tests;
mod sketch_grid_tests;
mod sketch_hover_tests;
mod sketch_item_menu_tests;
mod sketch_marks_tests;
mod sketch_measure_tests;
mod sketch_move_tests;
mod sketch_overlay_tests;
mod sketch_patterns_tests;
mod sketch_pick_cue_tests;
mod sketch_polygon_tests;
mod sketch_relax_drag_tests;
mod sketch_report_tests;
mod sketch_rotate_tests;
mod sketch_stretch_tests;
pub(super) mod sketch_tool_input_tests;
mod sketch_transform_tests;
mod sketch_typed_size_tests;
mod sketch_window_tests;
mod slow_frame_click_tests;
mod spatial_delete_tests;
mod spatial_mark_tests;
mod spatial_relation_tests;
mod spatial_sketch_tests;
mod spline_insert_tests;
mod spline_part_tests;
mod spline_tension_tests;
mod surface_output_tests;
mod surface_shading_tests;
mod sweep_selection_tests;
mod template_catalog_tests;
mod theme_files_tests;
mod updater_wire_tests;
mod view_look_tests;
mod view_mirror_tests;
mod view_projection_tests;
mod viewport_menu_tests;
#[cfg(any(target_os = "linux", target_os = "windows", target_os = "macos"))]
mod viewport_pick_tests;
mod window_chrome_tests;
mod window_tile_tests;
mod wire_server_tests;
mod workflow_tests;

use oblikovati_viewport::ViewportEvent;

use super::*;
use oblikovati_api::wire::{
    METHOD_DOCUMENTS_CREATE, METHOD_DOCUMENTS_LIST, METHOD_FEATURES_ADD, METHOD_SKETCH_ADD_ENTITY,
    METHOD_SKETCH_CREATE, METHOD_UI_SEARCH, METHOD_VIEWPORT_CAPTURE,
    METHOD_VIEWPORT_CAPTURE_WINDOW, METHOD_VIEWPORT_CLICK, METHOD_VIEWPORT_KEY,
    METHOD_VIEWPORT_SCROLL, METHOD_VIEWPORT_SET_MESH_COLORS, METHOD_VIEWPORT_SET_NORMAL_DEBUG,
};
use oblikovati_gui::{DeclarativeGuiEvent, PropertyPanelEvent};
use oblikovati_viewport::ViewportCapture;
use oblikovati_viewport::{ViewportInput, ViewportModifiers, ViewportPhysicalKey};
use oblikovati_workspace::MemoryDocumentFiles;
use serde_json::{Value, json};
use std::path::Path;
use std::sync::{Mutex, MutexGuard};

static GUI_CONTEXT_LOCK: Mutex<()> = Mutex::new(());

/// The name under which a document in memory keeps `path`; on Windows these files are on `C:`.
pub(super) fn kept_path(path: &str) -> String {
    if cfg!(windows) {
        format!("C:{}", path.replace('/', r"\"))
    } else {
        path.to_owned()
    }
}

pub(super) fn lock_gui_runtime() -> MutexGuard<'static, ()> {
    GUI_CONTEXT_LOCK.lock().unwrap_or_else(|e| e.into_inner())
}

pub(super) fn dummy_capture() -> Result<ViewportCapture, String> {
    Ok(ViewportCapture {
        view_id: 1,
        scene_generation: 1,
        camera_generation: 1,
        surface_generation: 1,
        overlay_generation: 1,
        extent: [4, 4],
        rgba: vec![200u8; 4 * 4 * 4],
    })
}

pub(in crate::runtime) fn call_wire<F: oblikovati_workspace::DocumentFiles>(
    rt: &mut DesktopRuntime<F>,
    method: &str,
    args: Value,
) -> Value {
    let mut cap = dummy_capture;
    let raw = rt
        .dispatch_wire(
            method,
            serde_json::to_string(&args).unwrap().as_bytes(),
            &mut cap,
        )
        .unwrap_or_else(|e| panic!("wire {method} failed: {e}"));
    serde_json::from_slice(&raw).unwrap()
}

pub(super) fn author_extruded_part(
    rt: &mut DesktopRuntime<MemoryDocumentFiles>,
    name: &str,
    distance: &str,
) {
    let _ = call_wire(
        rt,
        METHOD_DOCUMENTS_CREATE,
        json!({"type": "part", "name": name}),
    );
    let sk = call_wire(rt, METHOD_SKETCH_CREATE, json!({"plane": "xy"}));
    let sid = sk["sketchIndex"].as_i64().unwrap();
    for [a, b] in [
        [[0.0, 0.0], [2.0, 0.0]],
        [[2.0, 0.0], [2.0, 1.0]],
        [[2.0, 1.0], [0.0, 1.0]],
        [[0.0, 1.0], [0.0, 0.0]],
    ] {
        call_wire(
            rt,
            METHOD_SKETCH_ADD_ENTITY,
            json!({"sketchIndex": sid, "kind": "line", "points": [a, b]}),
        );
    }
    call_wire(
        rt,
        METHOD_FEATURES_ADD,
        json!({"kind": "extrude", "args": {"sketchIndex": sid, "distance": distance}}),
    );
}

#[test]
fn desktop_runtime_routes_keyboard_commands_display_host_wire_and_accesskit() {
    let _lease = crate::test_context::acquire();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.1.0").unwrap();

    // Unmodified printable key 'e' routes via KeyboardRouter -> BeginCommandTyping into Command Window.
    rt.push_viewport_event(ViewportEvent::Input(ViewportInput::PhysicalKey {
        key: ViewportPhysicalKey::E,
        layout_key: ViewportPhysicalKey::E,
        command: None,
        pressed: true,
        modifiers: ViewportModifiers::default(),
    }));
    let _ = rt.step_frame([1024, 640], [1.0, 1.0], 1.0 / 60.0).unwrap();
    assert_eq!(rt.shell().command_window().input(), "e");

    // Start interactive commands across Part, Datum, Sketch, Assembly, and Drawing slices.
    for cmd_id in [
        "Create.Revolve",
        "Modify.Fillet",
        "Modify.Chamfer",
        "Modify.Hole",
        "Modify.Shell",
        "WorkPlane.Offset",
        "Sketch.Line",
        "Assembly.Replace",
        "Drawing.BaseView",
    ] {
        rt.start_command(cmd_id).unwrap();
        assert!(rt.shell().property_panel().is_open());
        assert_eq!(
            rt.shell()
                .property_panel()
                .active_spec()
                .unwrap()
                .command_id,
            cmd_id
        );
    }
    rt.handle_gui_event(&DeclarativeGuiEvent::EscapeCommandLine);
    assert!(!rt.shell().property_panel().is_open());

    // DisplayHost covers full WorkspaceHost + all 7 viewport capture/input wire methods.
    let methods = DisplayHost::<MemoryDocumentFiles, DummySurface>::supported_methods();
    for m in DISPLAY_WIRE_METHODS {
        assert!(methods.iter().any(|known| known == m), "missing {m}");
    }
    assert!(methods.iter().any(|known| known == METHOD_DOCUMENTS_LIST));
    assert!(methods.iter().any(|known| known == METHOD_UI_SEARCH));

    let tmp = tempfile::tempdir().unwrap();
    let vp_png = tmp.path().join("vp.png");
    let win_png = tmp.path().join("win.png");
    let vp_res = call_wire(
        &mut rt,
        METHOD_VIEWPORT_CAPTURE,
        json!({"path": vp_png.to_string_lossy()}),
    );
    assert_eq!(vp_res["width"], 4);
    assert!(vp_png.exists());
    let win_res = call_wire(
        &mut rt,
        METHOD_VIEWPORT_CAPTURE_WINDOW,
        json!({"path": win_png.to_string_lossy()}),
    );
    assert_eq!(win_res["height"], 4);
    assert!(win_png.exists());

    // When document_area is known, viewport.capture crops to the 3D view while captureWindow keeps full window (#4443).
    rt.frame.navigation.document_area = Some([1, 1, 3, 4]);
    let crop_vp = tmp.path().join("vp_crop.png");
    let crop_win = tmp.path().join("win_full.png");
    let crop_vp_res = call_wire(
        &mut rt,
        METHOD_VIEWPORT_CAPTURE,
        json!({"path": crop_vp.to_string_lossy()}),
    );
    let crop_win_res = call_wire(
        &mut rt,
        METHOD_VIEWPORT_CAPTURE_WINDOW,
        json!({"path": crop_win.to_string_lossy()}),
    );
    assert_eq!(crop_vp_res["width"], 2);
    assert_eq!(crop_vp_res["height"], 3);
    assert_eq!(crop_win_res["width"], 4);
    assert_eq!(crop_win_res["height"], 4);
    rt.frame.navigation.document_area = None;

    // When ui.setWorkspaceLayout was not called, ui.getWorkspaceLayout derives live dock widths
    // from document_area and window extent, while preserving explicit overrides (#4429).
    rt.sync_window_extent([1440, 900]);
    rt.frame.navigation.document_area = Some([280, 120, 1120, 860]);
    let derived = call_wire(
        &mut rt,
        oblikovati_api::wire::METHOD_UI_GET_WORKSPACE_LAYOUT,
        json!({}),
    );
    assert_eq!(derived["leftWidthPx"], 280);
    assert_eq!(derived["rightWidthPx"], 320);
    call_wire(
        &mut rt,
        oblikovati_api::wire::METHOD_UI_SET_WORKSPACE_LAYOUT,
        serde_json::to_value(oblikovati_api::wire::SetWorkspaceLayoutArgs {
            layout: oblikovati_api::wire::WorkspaceLayoutSpec {
                left_width_px: 380,
                right_width_px: 260,
                ..Default::default()
            },
        })
        .unwrap(),
    );
    let explicit = call_wire(
        &mut rt,
        oblikovati_api::wire::METHOD_UI_GET_WORKSPACE_LAYOUT,
        json!({}),
    );
    assert_eq!(explicit["leftWidthPx"], 380);
    assert_eq!(explicit["rightWidthPx"], 260);
    rt.frame.navigation.document_area = None;

    call_wire(
        &mut rt,
        METHOD_VIEWPORT_CLICK,
        json!({"x": 50.0, "y": 60.0, "button": "left"}),
    );
    call_wire(&mut rt, METHOD_VIEWPORT_KEY, json!({"key": "Escape"}));
    call_wire(
        &mut rt,
        METHOD_VIEWPORT_SCROLL,
        json!({"x": 50.0, "y": 60.0, "dy": 2.0}),
    );
    call_wire(
        &mut rt,
        METHOD_VIEWPORT_SET_NORMAL_DEBUG,
        json!({"on": true}),
    );
    call_wire(
        &mut rt,
        METHOD_VIEWPORT_SET_MESH_COLORS,
        json!({"on": true, "perTriangle": true}),
    );
    assert!(rt.normal_debug());
    assert_eq!(rt.mesh_colors(), (true, true));

    let tree = rt.accessibility_tree([1024, 640]);
    assert!(
        tree.nodes.len() >= 4,
        "expected frame controls plus UI nodes, got {}",
        tree.nodes.len()
    );

    let project_path = Path::new("/mem/demo.opj");
    rt.workspace_mut()
        .files_mut()
        .insert(
            project_path,
            b"schemaVersion: 1\nname: DemoProject\n".to_vec(),
        )
        .unwrap();
    rt.open_initial_paths(&[project_path.to_path_buf()])
        .unwrap();
    assert_eq!(rt.workspace().project().name(), "DemoProject");

    rt.push_viewport_event(ViewportEvent::CloseRequested);
    // The close comes after the click and the key above, and the key waits for the click (#4429).
    let closed_after = (1..=6).find(|_| {
        rt.step_frame([1024, 640], [1.0, 1.0], 1.0 / 60.0).unwrap();
        rt.exit_requested()
    });
    assert!(closed_after.is_some(), "the window did not close");
}

struct DummySurface;
impl DisplaySurface for DummySurface {
    fn capture_framebuffer(&mut self) -> Result<ViewportCapture, String> {
        dummy_capture()
    }
    fn push_event(&mut self, _: ViewportEvent) {}
    fn set_normal_debug(&mut self, _: bool) {}
    fn set_mesh_colors(&mut self, _: bool, _: bool) {}
}

fn decode_png_rgba(path: &Path) -> (u32, u32, Vec<u8>) {
    let file = std::fs::File::open(path).expect("open captured png");
    let mut reader = png::Decoder::new(std::io::BufReader::new(file))
        .read_info()
        .expect("read png header");
    let mut buf = vec![0; reader.output_buffer_size().expect("png buffer size")];
    let info = reader.next_frame(&mut buf).expect("decode png frame");
    buf.truncate(info.buffer_size());
    (info.width, info.height, buf)
}

#[test]
fn viewport_capture_crops_to_3d_view_and_capture_window_keeps_full_window() {
    let _lease = crate::test_context::acquire();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.1.0").unwrap();
    let (fw, fh) = (16_u32, 12_u32);
    let mut rgba = Vec::with_capacity((fw * fh * 4) as usize);
    for y in 0..fh {
        for x in 0..fw {
            rgba.extend_from_slice(&[(x * 10) as u8, (y * 15) as u8, 128, 255]);
        }
    }
    let mut make_cap = || {
        Ok(ViewportCapture {
            extent: [fw, fh],
            rgba: rgba.clone(),
            ..dummy_capture().unwrap()
        })
    };
    let area = [3_u32, 2, 13, 10];
    rt.frame.navigation.document_area = Some(area);
    let tmp = tempfile::tempdir().unwrap();
    let vp_png = tmp.path().join("viewport_3d.png");
    let win_png = tmp.path().join("full_window.png");

    let vp_req = serde_json::to_vec(&json!({"path": vp_png.to_string_lossy()})).unwrap();
    let win_req = serde_json::to_vec(&json!({"path": win_png.to_string_lossy()})).unwrap();
    let vp_reply: serde_json::Value = serde_json::from_slice(
        &rt.dispatch_wire(METHOD_VIEWPORT_CAPTURE, &vp_req, &mut make_cap)
            .unwrap(),
    )
    .unwrap();
    let win_reply: serde_json::Value = serde_json::from_slice(
        &rt.dispatch_wire(METHOD_VIEWPORT_CAPTURE_WINDOW, &win_req, &mut make_cap)
            .unwrap(),
    )
    .unwrap();

    let (vp_w, vp_h, vp_px) = decode_png_rgba(&vp_png);
    let (win_w, win_h, win_px) = decode_png_rgba(&win_png);
    assert_eq!((vp_w, vp_h), (area[2] - area[0], area[3] - area[1]));
    assert_eq!((win_w, win_h), (fw, fh));
    assert!(vp_w < win_w && vp_h < win_h);
    assert_eq!(vp_reply["width"], json!(vp_w));
    assert_eq!(vp_reply["height"], json!(vp_h));
    assert_eq!(win_reply["width"], json!(win_w));
    assert_eq!(win_reply["height"], json!(win_h));
    // Top-left pixel of the cropped 3D view must match (area[0], area[1]) in the full window.
    let expected_origin = ((area[1] * fw + area[0]) * 4) as usize;
    assert_eq!(&vp_px[0..4], &win_px[expected_origin..expected_origin + 4]);
}
