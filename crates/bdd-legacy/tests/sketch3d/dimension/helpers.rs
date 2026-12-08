// SPDX-License-Identifier: GPL-2.0-only
//! Helpers for 3D Sketch Dimension canonical BDD scenarios (`sketch3d/dimension`).
use super::super::*;
use oblikovati_gui::{GuiSpatialLineState, GuiSpatialSketchAction};
use oblikovati_model::spatial_sketch::{SpatialSketch, connected_lines_shared_vertex, included_angle_deg};
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};

// DimensionChain coordinates in cm (10 mm = 1 cm).
pub(super) const LINE1_START: [f64; 3] = [-5.0, 4.0, 8.0];
pub(super) const LINE1_END: [f64; 3] = [-2.0, 4.0, 8.0];
pub(super) const LINE2_END: [f64; 3] = [-1.0, 7.0, 9.0];
pub(super) const ARC_START: [f64; 3] = [2.0, 4.0, 8.0];
pub(super) const ARC_THROUGH: [f64; 3] = [4.0, 6.0, 8.0];
pub(super) const ARC_END: [f64; 3] = [6.0, 4.0, 8.0];

pub(super) const LINE1_MID: [f64; 3] = [-3.5, 4.0, 8.0];
pub(super) const LINE2_MID: [f64; 3] = [-1.5, 5.5, 8.5];
pub(super) const LENGTH_ANNOTATION_POS: [f64; 3] = [-3.5, 5.4, 8.0];
pub(super) const ANGLE_ANNOTATION_POS: [f64; 3] = [-2.6, 5.6, 8.3];
pub(super) const RADIUS_ANNOTATION_POS: [f64; 3] = [4.0, 7.2, 8.0];

pub(super) fn active_doc(world: &mut ApplicationWorld) -> u64 {
    world.state().document.expect("expected an active document")
}

pub(super) fn spatial_state(world: &mut ApplicationWorld) -> GuiSpatialLineState {
    world
        .state()
        .spatial_line
        .expect("expected active 3D Sketch state")
}

pub(super) fn active_spatial_sketch(world: &mut ApplicationWorld) -> SpatialSketch {
    let doc = active_doc(world);
    world
        .app()
        .owner
        .active_spatial_sketch_snapshot_for_test(doc)
        .expect("expected active 3D sketch in document")
}

pub(super) fn project_model_pixel(world: &mut ApplicationWorld, point: [f64; 3]) -> [i32; 2] {
    world
        .app()
        .window
        .native
        .view
        .model_pixel(point)
        .unwrap_or_else(|cause| panic!("failed to project {point:?}: {cause}"))
}

pub(super) fn click_pixel(world: &mut ApplicationWorld, pixel: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::Motion {
            position: pixel,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position: pixel,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: false,
            position: pixel,
            modifiers,
        }),
    ]);
    world.pump(Vec::new());
}

pub(super) fn click_model_point(world: &mut ApplicationWorld, point: [f64; 3]) {
    let pixel = project_model_pixel(world, point);
    click_pixel(world, pixel);
}

pub(super) fn type_text(world: &mut ApplicationWorld, text: &str) {
    let events: Vec<_> = text
        .chars()
        .map(|ch| ViewportEvent::Input(ViewportInput::Text(ch)))
        .collect();
    world.pump(events);
    world.pump(Vec::new());
}

pub(super) fn click_ribbon_button(world: &mut ApplicationWorld, panel: &str, label: &str) {
    world.pump(Vec::new());
    if !world.window_text("##application-ribbon").contains(label) {
        let panel_center = world.run_in_window("##application-ribbon", panel).center();
        click_pixel(world, diagnostics::pointer_pixels(panel_center));
        world.pump(Vec::new());
    }
    let btn_center = if world.window_text("##application-ribbon").contains(label) {
        world.run_in_window("##application-ribbon", label).center()
    } else {
        world.run(label).center()
    };
    click_pixel(world, diagnostics::pointer_pixels(btn_center));
    world.pump(Vec::new());
}

pub(super) fn seed_dimension_chain_geometry(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    world
        .app()
        .owner
        .add_spatial_line_for_test(doc, LINE1_START, LINE1_END);
    let end_id = active_spatial_sketch(world).lines()[0].endpoints[1];
    world
        .app()
        .owner
        .add_spatial_connected_line_for_test(doc, end_id, LINE2_END);
    world
        .app()
        .owner
        .add_spatial_three_point_arc_for_test(doc, ARC_START, ARC_THROUGH, ARC_END);
    world.pump(Vec::new());
}

pub(super) fn ensure_dimension_chain_active(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let already_named = world
        .app()
        .owner
        .active_spatial_sketch_snapshot_for_test(doc)
        .and_then(|s| s.name().map(str::to_owned))
        .is_some_and(|n| n == "DimensionChain");
    if !already_named {
        world
            .app()
            .owner
            .dispatch_spatial_action_for_test(GuiSpatialSketchAction::Finish);
        world
            .app()
            .owner
            .dispatch_spatial_action_for_test(GuiSpatialSketchAction::Start);
        world
            .app()
            .owner
            .rename_active_spatial_sketch_for_test(doc, "DimensionChain");
    }
    if active_spatial_sketch(world).lines().is_empty() {
        seed_dimension_chain_geometry(world);
    }
    world.pump(Vec::new());
}

pub(super) fn segment_length_mm(sketch: &SpatialSketch, index: usize) -> f64 {
    let line = sketch
        .lines()
        .get(index)
        .unwrap_or_else(|| panic!("expected line at index {index}"));
    let (a, b) = sketch
        .line_endpoints(line)
        .expect("expected line endpoints");
    let dx = b[0] - a[0];
    let dy = b[1] - a[1];
    let dz = b[2] - a[2];
    (dx * dx + dy * dy + dz * dz).sqrt() * 10.0
}

pub(super) fn connected_angle_deg(sketch: &SpatialSketch) -> f64 {
    let l1 = sketch.lines().first().expect("expected first line");
    let l2 = sketch.lines().get(1).expect("expected second line");
    let (v_id, p1_id, p2_id) =
        connected_lines_shared_vertex(*l1, *l2).expect("expected connected lines");
    let v = sketch.point(v_id).expect("vertex").position;
    let p1 = sketch.point(p1_id).expect("p1").position;
    let p2 = sketch.point(p2_id).expect("p2").position;
    included_angle_deg(v, p1, p2).expect("included angle")
}

pub(super) fn active_editor_window_title(world: &mut ApplicationWorld) -> String {
    let title = spatial_state(world).dimension.editor.title;
    assert!(
        !title.is_empty(),
        "expected inline dimension editor title to be non-empty"
    );
    title
}

pub(super) fn click_editor_button(world: &mut ApplicationWorld, label: &str) {
    let title = active_editor_window_title(world);
    let window_key = format!("{title}###spatial-dimension-editor");
    let center = world.run_in_window(&window_key, label).center();
    click_pixel(world, diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
}

pub(super) fn clear_and_type_in_editor(world: &mut ApplicationWorld, text: &str) {
    let modifiers = ViewportModifiers {
        control: true,
        ..ViewportModifiers::default()
    };
    let key_a = ViewportPhysicalKey::A;
    let key_bs = ViewportPhysicalKey::Backspace;
    world.pump(vec![
        ViewportEvent::Input(ViewportInput::PhysicalKey {
            key: key_a,
            layout_key: key_a,
            pressed: true,
            command: None,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::PhysicalKey {
            key: key_a,
            layout_key: key_a,
            pressed: false,
            command: None,
            modifiers,
        }),
        ViewportEvent::Input(ViewportInput::PhysicalKey {
            key: key_bs,
            layout_key: key_bs,
            pressed: true,
            command: None,
            modifiers: ViewportModifiers::default(),
        }),
        ViewportEvent::Input(ViewportInput::PhysicalKey {
            key: key_bs,
            layout_key: key_bs,
            pressed: false,
            command: None,
            modifiers: ViewportModifiers::default(),
        }),
    ]);
    type_text(world, text);
}
