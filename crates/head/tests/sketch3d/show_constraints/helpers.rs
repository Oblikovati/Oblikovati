// SPDX-License-Identifier: GPL-2.0-only
//! Helpers for 3D Sketch Show Constraints canonical BDD scenarios (`sketch3d/show-constraints`).
use super::super::*;
use oblikovati_gui::{
    GuiConstraintVisibilityFilters, GuiSpatialConstraintFilter, GuiSpatialLineState,
    GuiSpatialSketchAction,
};
use oblikovati_model::spatial_sketch::SpatialSketch;
use oblikovati_viewport::{
    ViewportButton, ViewportEvent, ViewportInput, ViewportModifiers, ViewportPhysicalKey,
};

pub(super) const LINE_A_START: [f64; 3] = [0.0, 0.0, 0.0];
pub(super) const LINE_A_END: [f64; 3] = [3.0, 0.0, 0.0];
pub(super) const LINE_B_START: [f64; 3] = [0.0, 2.5, 0.0];
pub(super) const LINE_B_END: [f64; 3] = [2.5, 3.8, 0.0];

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

pub(super) fn dispatch_spatial(world: &mut ApplicationWorld, action: GuiSpatialSketchAction) {
    world.app().owner.dispatch_spatial_action_for_test(action);
    world.pump(Vec::new());
}

pub(super) fn create_and_edit_sketch3(world: &mut ApplicationWorld) {
    for _ in 0..2 {
        dispatch_spatial(world, GuiSpatialSketchAction::Start);
        dispatch_spatial(world, GuiSpatialSketchAction::Finish);
    }
    dispatch_spatial(world, GuiSpatialSketchAction::Start);
    frame_view(world);
}

pub(super) fn frame_view(world: &mut ApplicationWorld) {
    let mut cam = crate::HeadWindow::view_camera(&world.app().window.native).unwrap();
    cam.target = [1.5, 1.2, 0.5];
    cam.eye = [1.5, 5.0, 14.0];
    cam.up = [0.0, 1.0, 0.0];
    crate::HeadWindow::set_view_camera(&mut world.app().window.native, cam).unwrap();
    world.pump(Vec::new());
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
    world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
        position: pixel,
        modifiers,
    })]);
    world.pump(vec![ViewportEvent::Input(ViewportInput::Button {
        position: pixel,
        button: ViewportButton::Left,
        pressed: true,
        modifiers,
    })]);
    world.pump(vec![ViewportEvent::Input(ViewportInput::Button {
        position: pixel,
        button: ViewportButton::Left,
        pressed: false,
        modifiers,
    })]);
    world.pump(Vec::new());
}

pub(super) fn hover_pixel(world: &mut ApplicationWorld, pixel: [i32; 2]) {
    let modifiers = ViewportModifiers::default();
    for _ in 0..4 {
        world.pump(vec![ViewportEvent::Input(ViewportInput::Motion {
            position: pixel,
            modifiers,
        })]);
    }
}

pub(super) fn click_model_point(world: &mut ApplicationWorld, point: [f64; 3]) {
    let px = project_model_pixel(world, point);
    click_pixel(world, px);
}

pub(super) fn press_key(world: &mut ApplicationWorld, key: ViewportPhysicalKey) {
    let modifiers = ViewportModifiers::default();
    world.pump(vec![ViewportEvent::Input(ViewportInput::PhysicalKey {
        key,
        layout_key: key,
        pressed: true,
        modifiers,
        command: None,
    })]);
    world.pump(vec![ViewportEvent::Input(ViewportInput::PhysicalKey {
        key,
        layout_key: key,
        pressed: false,
        modifiers,
        command: None,
    })]);
    world.pump(Vec::new());
}

pub(super) fn midpoint(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [
        (a[0] + b[0]) * 0.5,
        (a[1] + b[1]) * 0.5,
        (a[2] + b[2]) * 0.5,
    ]
}

pub(super) fn draw_line(world: &mut ApplicationWorld, a: [f64; 3], b: [f64; 3]) {
    dispatch_spatial(world, GuiSpatialSketchAction::StartLine);
    click_model_point(world, a);
    click_model_point(world, b);
    press_key(world, ViewportPhysicalKey::Escape);
}

pub(super) fn click_command_search_and_type(world: &mut ApplicationWorld, text: &str) {
    let (pos, size) = diagnostics::window_geometry("##application-ribbon")
        .expect("expected ##application-ribbon geometry");
    let title_y = world
        .frame
        .runs
        .iter()
        .find(|run| run.text.contains("Oblikovati"))
        .map(|run| run.center()[1])
        .unwrap_or(pos[1] + 14.0);
    let button = diagnostics::pointer_pixels([pos[0] + size[0] - 168.0, title_y]);
    click_pixel(world, button);
    let events: Vec<_> = text
        .chars()
        .map(|ch| ViewportEvent::Input(ViewportInput::Text(ch)))
        .collect();
    world.pump(events);
    world.pump(Vec::new());
}

pub(super) fn locate_show_constraints_button(world: &mut ApplicationWorld) -> [f32; 2] {
    world.pump(Vec::new());
    if !world
        .frame
        .runs
        .iter()
        .any(|run| run.text.contains("ShowConstraints"))
    {
        let constrain = world
            .run_in_window("##application-ribbon", "Constrain")
            .center();
        click_pixel(world, diagnostics::pointer_pixels(constrain));
    }
    world.run("ShowConstraints").center()
}

pub(super) fn parse_filter(name: &str) -> GuiSpatialConstraintFilter {
    match name {
        "Perpendicular" => GuiSpatialConstraintFilter::Perpendicular,
        "Tangent" => GuiSpatialConstraintFilter::Tangent,
        "Coincident" => GuiSpatialConstraintFilter::Coincident,
        "Collinear" => GuiSpatialConstraintFilter::Collinear,
        "Parallel" => GuiSpatialConstraintFilter::Parallel,
        "Smooth (G2)" => GuiSpatialConstraintFilter::SmoothG2,
        "Equal" => GuiSpatialConstraintFilter::Equal,
        "Symmetric" => GuiSpatialConstraintFilter::Symmetric,
        "Fix" => GuiSpatialConstraintFilter::Fix,
        "Reference" => GuiSpatialConstraintFilter::Reference,
        other => panic!("unknown Constraint Visibility filter: {other}"),
    }
}

pub(super) const ALL_ENABLED_FILTERS: [GuiSpatialConstraintFilter; 10] = [
    GuiSpatialConstraintFilter::Perpendicular,
    GuiSpatialConstraintFilter::Tangent,
    GuiSpatialConstraintFilter::Coincident,
    GuiSpatialConstraintFilter::Collinear,
    GuiSpatialConstraintFilter::Parallel,
    GuiSpatialConstraintFilter::SmoothG2,
    GuiSpatialConstraintFilter::Equal,
    GuiSpatialConstraintFilter::Symmetric,
    GuiSpatialConstraintFilter::Fix,
    GuiSpatialConstraintFilter::Reference,
];

pub(super) fn is_only_checked(
    filters: GuiConstraintVisibilityFilters,
    expected: GuiSpatialConstraintFilter,
) -> bool {
    ALL_ENABLED_FILTERS
        .iter()
        .all(|&f| filters.is_checked(f) == (f == expected))
}

pub(super) fn total_visible_glyphs(st: &GuiSpatialLineState) -> usize {
    st.visible_fix_glyphs.len()
        + st.visible_parallel_glyphs.len()
        + st.visible_perpendicular_glyphs.len()
        + st.visible_tangent_glyphs.len()
        + st.visible_coincident_glyphs.len()
        + st.visible_axis_glyphs.len()
        + st.visible_on_face_glyphs.len()
}
