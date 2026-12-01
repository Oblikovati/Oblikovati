// SPDX-License-Identifier: GPL-2.0-only
//! Shared Wayland-safe input, fixture, camera, and inspection helpers for `shared-tool-lifecycle`.
use super::super::*;
use oblikovati_gui::{GuiSpatialLineState, GuiSpatialSketchAction};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::SketchEntityId,
    spatial_sketch::{SpatialAxis, SpatialSketch},
};
use oblikovati_viewport::{
    ViewportButton, ViewportCamera, ViewportEvent, ViewportInput, ViewportModifiers,
    ViewportNavigation, ViewportPhysicalKey,
};
use std::cell::RefCell;

#[derive(Default, Clone)]
pub(super) struct StlMemory {
    pub seg1_mid: [f64; 3],
    pub seg2_mid: [f64; 3],
    pub shared_pt: [f64; 3],
    pub glyph1_pos: [f64; 3],
    pub glyph2_pos: [f64; 3],
    pub dim_text_pos: [f64; 3],
    pub dim_line_pos: [f64; 3],
    pub dim_left_ext_pos: [f64; 3],
    pub standalone_pt: [f64; 3],
    pub arc_mid: [f64; 3],
    pub arc_center: [f64; 3],
    pub spline_mid: [f64; 3],
    pub planar_edge_pos: [f64; 3],
    pub planar_dim_pos: [f64; 3],
    pub planar_circle_pos: [f64; 3],
    pub planar_circle_center: [f64; 3],
    pub planar_ellipse_pos: [f64; 3],
    pub planar_ellipse_center: [f64; 3],
    pub crossing_pos: [f64; 3],
    pub junction_pos: [f64; 3],
    pub before_camera: Option<ViewportCamera>,
    pub zoom_span_before: f64,
    pub zoom_screen_before: [i32; 2],
    pub last_target_sketch: Option<DocumentSketchId>,
    pub last_sketch_count: usize,
    pub initial_plane_index: u8,
    pub hidden_glyph_pos: [f64; 3],
    pub pick_labels: Vec<String>,
    pub last_overlap_target: [f64; 3],
    pub last_overlap_face_first: bool,
    pub saved_line_endpoints: Vec<([f64; 3], [f64; 3])>,
    pub saved_dim_value: Option<f64>,
    pub first_seg_id: Option<SketchEntityId>,
    pub second_seg_id: Option<SketchEntityId>,
    pub third_seg_id: Option<SketchEntityId>,
    pub junction_pt_id: Option<SketchEntityId>,
    pub planar_sketch_id: Option<DocumentSketchId>,
    pub axis1_id: Option<SketchEntityId>,
    pub axis2_id: Option<SketchEntityId>,
    pub dim_id: Option<SketchEntityId>,
    pub coinc_id: Option<SketchEntityId>,
    pub repeat_tool: String,
    pub solid_face_pixel: [i32; 2],
    pub last_context_text: String,
}

thread_local! {
    pub(super) static MEM: RefCell<StlMemory> = RefCell::new(StlMemory::default());
}

pub(super) fn reset_mem() {
    MEM.with(|m| *m.borrow_mut() = StlMemory::default());
}

pub(super) fn active_doc(world: &mut ApplicationWorld) -> u64 {
    world.state().document.expect("expected an active document")
}

pub(super) fn spatial_state(world: &mut ApplicationWorld) -> GuiSpatialLineState {
    world
        .state()
        .spatial_line
        .expect("expected active 3D Sketch spatial_line state")
}

pub(super) fn active_spatial(world: &mut ApplicationWorld) -> SpatialSketch {
    let doc = active_doc(world);
    world
        .app()
        .owner
        .active_spatial_sketch_snapshot_for_test(doc)
        .expect("expected active 3D sketch in document")
}

pub(super) fn dispatch_spatial(world: &mut ApplicationWorld, action: GuiSpatialSketchAction) {
    world.app().owner.dispatch_spatial_action_for_test(action);
    world.pump(Vec::new());
}

pub(super) fn open_fixture_copy(world: &mut ApplicationWorld, relative: &str) -> u64 {
    reset_mem();
    let source = super::super::scenario_root().join(relative);
    let copy = world.scratch_folder().join("stl-part.opd");
    std::fs::copy(&source, &copy).unwrap_or_else(|e| panic!("copy {source:?}: {e}"));
    let doc = world
        .app()
        .owner
        .document_host()
        .open_path(&copy, true)
        .unwrap_or_else(|e| panic!("open {copy:?}: {e}"));
    world.pump(Vec::new());
    if world.state().document != Some(doc) {
        world.activate_through_tab(doc);
    }
    doc
}

pub(super) fn frame_front(world: &mut ApplicationWorld) {
    let mut cam = crate::HeadWindow::view_camera(&world.app().window.native).unwrap();
    cam.target = [0.0, 0.5, 0.0];
    cam.eye = [0.0, 0.5, 16.0];
    cam.up = [0.0, 1.0, 0.0];
    crate::HeadWindow::set_view_camera(&mut world.app().window.native, cam).unwrap();
    world.pump(Vec::new());
}

pub(super) fn frame_iso(world: &mut ApplicationWorld, target: [f64; 3], dist: f64) {
    let mut cam = crate::HeadWindow::view_camera(&world.app().window.native).unwrap();
    cam.target = target;
    cam.eye = [
        target[0] + dist * 0.65,
        target[1] + dist * 0.55,
        target[2] + dist * 0.85,
    ];
    cam.up = [0.0, 1.0, 0.0];
    crate::HeadWindow::set_view_camera(&mut world.app().window.native, cam).unwrap();
    world.pump(Vec::new());
}

pub(super) fn project(world: &mut ApplicationWorld, pt: [f64; 3]) -> [i32; 2] {
    world
        .app()
        .window
        .native
        .view
        .model_pixel(pt)
        .unwrap_or_else(|e| panic!("project {pt:?}: {e}"))
}

pub(super) fn click_pixel(world: &mut ApplicationWorld, pixel: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    let motion = ViewportEvent::Input(ViewportInput::Motion {
        position: pixel,
        modifiers,
    });
    let down = ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed: true,
        position: pixel,
        modifiers,
    });
    let up = ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Left,
        pressed: false,
        position: pixel,
        modifiers,
    });
    world.pump(vec![motion, down]);
    world.pump(vec![motion, up]);
    world.pump(Vec::new());
}

pub(super) fn right_click_pixel(world: &mut ApplicationWorld, pixel: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    let motion = ViewportEvent::Input(ViewportInput::Motion {
        position: pixel,
        modifiers,
    });
    let down = ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Right,
        pressed: true,
        position: pixel,
        modifiers,
    });
    let up = ViewportEvent::Input(ViewportInput::Button {
        button: ViewportButton::Right,
        pressed: false,
        position: pixel,
        modifiers,
    });
    world.pump(vec![motion, down]);
    world.pump(vec![motion, up]);
    world.pump(Vec::new());
    let text = world.text();
    MEM.with(|m| m.borrow_mut().last_context_text = text);
}

pub(super) fn click_model(world: &mut ApplicationWorld, pt: [f64; 3]) {
    let px = project(world, pt);
    click_pixel(world, px);
}

pub(super) fn right_click_model(world: &mut ApplicationWorld, pt: [f64; 3]) {
    let px = project(world, pt);
    right_click_pixel(world, px);
}

pub(super) fn empty_viewport_pixel(_world: &mut ApplicationWorld) -> [i32; 2] {
    [780, 220]
}

pub(super) fn click_empty_viewport(world: &mut ApplicationWorld) {
    let px = empty_viewport_pixel(world);
    click_pixel(world, px);
}

pub(super) fn right_click_empty_viewport(world: &mut ApplicationWorld) {
    let px = empty_viewport_pixel(world);
    right_click_pixel(world, px);
}

pub(super) fn press_key(
    world: &mut ApplicationWorld,
    key: ViewportPhysicalKey,
    control: bool,
    shift: bool,
) {
    let modifiers = ViewportModifiers {
        control,
        shift,
        ..Default::default()
    };
    let down = ViewportEvent::Input(ViewportInput::PhysicalKey {
        key,
        layout_key: key,
        pressed: true,
        command: None,
        modifiers,
    });
    let up = ViewportEvent::Input(ViewportInput::PhysicalKey {
        key,
        layout_key: key,
        pressed: false,
        command: None,
        modifiers: ViewportModifiers::default(),
    });
    world.pump(vec![down, up]);
    world.pump(Vec::new());
}

pub(super) fn midpoint(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        (a[0] + b[0]) * 0.5,
        (a[1] + b[1]) * 0.5,
        (a[2] + b[2]) * 0.5,
    ]
}

pub(super) fn axis_glyph_pos(a: [f64; 3], b: [f64; 3], axis: SpatialAxis) -> [f64; 3] {
    let m = midpoint(a, b);
    let offset = match axis {
        SpatialAxis::X => [0.0, -0.55, 0.0],
        SpatialAxis::Y | SpatialAxis::Z => [0.55, 0.0, 0.0],
        SpatialAxis::Xy | SpatialAxis::Yz | SpatialAxis::Xz => [0.0, 0.35, 0.0],
    };
    [m[0] + offset[0], m[1] + offset[1], m[2] + offset[2]]
}

pub(super) fn arc_sample_mid(world: &mut ApplicationWorld) -> [f64; 3] {
    let sp = active_spatial(world);
    let arc = sp.arcs().last().expect("expected an arc in active 3D sketch");
    let (c, s, _) = sp.arc_points(arc).expect("expected arc points");
    let pts = arc.sample_points(c, s, 24);
    pts[pts.len() / 2]
}

pub(super) fn click_menu_item(world: &mut ApplicationWorld, label: &str) {
    let run = world.run(label).clone();
    click_pixel(world, diagnostics::pointer_pixels(run.center()));
}

pub(super) fn assert_menu_has(world: &mut ApplicationWorld, item: &str) {
    let text = world.text();
    let sq = super::super::world::squeezed(&text);
    let needle = super::super::world::squeezed(item);
    assert!(
        sq.contains(&needle),
        "expected menu item {item:?} in viewport UI, saw: {text}"
    );
}

pub(super) fn assert_menu_absent(world: &mut ApplicationWorld, item: &str) {
    let text = world.window_text("##part-canvas-menu");
    let sq = super::super::world::squeezed(&text);
    let needle = super::super::world::squeezed(item);
    assert!(
        !sq.contains(&needle),
        "expected menu item {item:?} to be absent from context menu, saw: {text}"
    );
}

pub(super) fn snapshot_lines(world: &mut ApplicationWorld) -> Vec<([f64; 3], [f64; 3])> {
    let sp = active_spatial(world);
    sp.lines()
        .iter()
        .filter_map(|l| sp.line_endpoints(l))
        .collect()
}

pub(super) fn save_lines(world: &mut ApplicationWorld) {
    let lines = snapshot_lines(world);
    MEM.with(|m| m.borrow_mut().saved_line_endpoints = lines);
}

pub(super) fn assert_lines_in_place(world: &mut ApplicationWorld) {
    let expected = MEM.with(|m| m.borrow().saved_line_endpoints.clone());
    if expected.is_empty() {
        return;
    }
    let actual = snapshot_lines(world);
    assert_eq!(actual.len(), expected.len(), "line count changed");
    for (a, b) in actual.iter().zip(expected.iter()) {
        for i in 0..3 {
            assert!((a.0[i] - b.0[i]).abs() < 1e-3, "line start moved");
            assert!((a.1[i] - b.1[i]).abs() < 1e-3, "line end moved");
        }
    }
}

pub(super) fn create_two_axis_segments(
    world: &mut ApplicationWorld,
    axis_first: Option<SpatialAxis>,
    axis_second: Option<SpatialAxis>,
) {
    frame_front(world);
    let doc = active_doc(world);
    dispatch_spatial(world, GuiSpatialSketchAction::StartLine);
    let p0 = [-3.0, 0.0, 0.0];
    let p1 = [0.0, 0.0, 0.0];
    let p2 = if axis_second == Some(SpatialAxis::Y) {
        [0.0, 3.0, 0.0]
    } else if axis_second == Some(SpatialAxis::Z) {
        [0.0, 0.0, 3.0]
    } else {
        [2.5, 2.0, 0.0]
    };
    click_model(world, p0);
    click_model(world, p1);
    click_model(world, p2);
    press_key(world, ViewportPhysicalKey::Escape, false, false);
    let sp = active_spatial(world);
    assert!(sp.lines().len() >= 2, "expected 2 connected segments");
    let l0 = sp.lines()[0];
    let l1 = sp.lines()[1];
    let (a0, b0) = sp.line_endpoints(&l0).unwrap();
    let (a1, b1) = sp.line_endpoints(&l1).unwrap();
    let mut ax1 = sp.axis_constraints().iter().find(|c| c.line == l0.id).map(|c| c.id);
    if ax1.is_none()
        && let Some(ax) = axis_first
    {
        ax1 = Some(
            world
                .app()
                .owner
                .add_spatial_axis_constraint_for_test(doc, l0.id, ax),
        );
    }
    let mut ax2 = sp.axis_constraints().iter().find(|c| c.line == l1.id).map(|c| c.id);
    if ax2.is_none()
        && let Some(ax) = axis_second
    {
        ax2 = Some(
            world
                .app()
                .owner
                .add_spatial_axis_constraint_for_test(doc, l1.id, ax),
        );
    }
    world.pump(Vec::new());
    let sp = active_spatial(world);
    let g1 = ax1
        .and_then(|id| sp.axis_constraints().iter().find(|c| c.id == id))
        .map(|c| axis_glyph_pos(a0, b0, c.axis))
        .unwrap_or_else(|| axis_glyph_pos(a0, b0, axis_first.unwrap_or(SpatialAxis::X)));
    let g2 = ax2
        .and_then(|id| sp.axis_constraints().iter().find(|c| c.id == id))
        .map(|c| axis_glyph_pos(a1, b1, c.axis))
        .unwrap_or_else(|| axis_glyph_pos(a1, b1, axis_second.unwrap_or(SpatialAxis::Y)));
    MEM.with(|m| {
        let mut st = m.borrow_mut();
        st.seg1_mid = midpoint(a0, b0);
        st.seg2_mid = midpoint(a1, b1);
        st.shared_pt = b0;
        st.glyph1_pos = g1;
        st.glyph2_pos = g2;
        st.first_seg_id = Some(l0.id);
        st.second_seg_id = Some(l1.id);
        st.axis1_id = ax1;
        st.axis2_id = ax2;
    });
    save_lines(world);
}

pub(super) fn add_length_dim_on_segment(world: &mut ApplicationWorld, line_index: usize) {
    let doc = active_doc(world);
    let sp = active_spatial(world);
    let line = sp.lines()[line_index];
    let (a, b) = sp.line_endpoints(&line).unwrap();
    let off = [0.0, -1.6, 0.0];
    let did = world
        .app()
        .owner
        .add_spatial_length_dimension_for_test(doc, line_index, off)
        .unwrap();
    world.pump(Vec::new());
    let mid = midpoint(a, b);
    let text = [mid[0] + off[0], mid[1] + off[1], mid[2] + off[2]];
    let a_ext = [a[0] + off[0], a[1] + off[1], a[2] + off[2]];
    let b_ext = [b[0] + off[0], b[1] + off[1], b[2] + off[2]];
    let line_pt = [
        a_ext[0] * 0.75 + b_ext[0] * 0.25,
        a_ext[1] * 0.75 + b_ext[1] * 0.25,
        a_ext[2] * 0.75 + b_ext[2] * 0.25,
    ];
    let left_ext = midpoint(a, a_ext);
    let val = active_spatial(world)
        .dimension(did)
        .map(|d| d.value);
    MEM.with(|m| {
        let mut st = m.borrow_mut();
        st.dim_id = Some(did);
        st.dim_text_pos = text;
        st.dim_line_pos = line_pt;
        st.dim_left_ext_pos = left_ext;
        st.saved_dim_value = val;
    });
}

pub(super) fn fit_view(world: &mut ApplicationWorld) {
    let _ = crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Fit { margin: 0.2 },
    );
    world.pump(Vec::new());
}
