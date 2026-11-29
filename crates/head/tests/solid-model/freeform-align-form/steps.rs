// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Part Freeform Align Form scenarios (#3918).
use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAuthoringContext, GuiFreeformAlignMode, GuiFreeformAlignSelector};

const ALIGN_WINDOW: &str = "Align Form";
const SYMMETRY_PLANE_COLOR: [f32; 4] = [0.16, 0.78, 0.62, 0.52];
const TARGET_PLANE_COLOR: [f32; 4] = [0.24, 0.65, 0.98, 0.42];
const PURPLE_SURFACE: [f32; 4] = [0.54, 0.34, 0.72, 1.0];

/// Corner vertex (cm) on the default 75x50x25 mm Box with non-zero X (-3.75 cm).
const TARGET_VERTEX_WORLD_CM: [f64; 3] = [-3.75, -2.5, 2.5];
/// Center point (cm) of the displayed Length Symmetry plane (x = 0, y in [-3.25, 3.25], z in [-0.375, 2.875]).
const LENGTH_SYMMETRY_WORLD_CM: [f64; 3] = [0.0, 0.0, 1.25];

fn count_rgba(world: &mut ApplicationWorld, target: [f32; 4]) -> usize {
    world
        .app()
        .window
        .scene_triangles
        .iter()
        .filter(|tri| {
            (tri.color[0] - target[0]).abs() < 0.04
                && (tri.color[1] - target[1]).abs() < 0.04
                && (tri.color[2] - target[2]).abs() < 0.04
        })
        .count()
}

fn purple_centroid_x(world: &mut ApplicationWorld) -> f64 {
    let mut sum = 0.0_f64;
    let mut count = 0usize;
    for tri in &world.app().window.scene_triangles {
        if (tri.color[0] - PURPLE_SURFACE[0]).abs() < 0.05
            && (tri.color[1] - PURPLE_SURFACE[1]).abs() < 0.05
            && (tri.color[2] - PURPLE_SURFACE[2]).abs() < 0.05
        {
            for p in tri.positions {
                sum += p[0] as f64;
                count += 1;
            }
        }
    }
    assert!(
        count > 0,
        "expected visible purple freeform surface triangles"
    );
    sum / count as f64
}

fn ensure_align_button_visible(world: &mut ApplicationWorld) {
    if world.frame.runs.iter().any(|r| r.text == "AlignForm") {
        return;
    }
    if world.frame.runs.iter().any(|r| r.text == "Edit") {
        let panel = world.run("Edit").center();
        world.click(super::super::diagnostics::pointer_pixels(panel));
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
}

fn open_align_form_dialog(world: &mut ApplicationWorld) {
    if super::super::diagnostics::window_geometry(ALIGN_WINDOW).is_some() {
        return;
    }
    ensure_align_button_visible(world);
    let center = world.run("AlignForm").center();
    world.click(super::super::diagnostics::pointer_pixels(center));
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        super::super::diagnostics::window_geometry(ALIGN_WINDOW).is_some(),
        "expected Align Form dialog to open, saw {}",
        world.text()
    );
}

fn click_origin_plane(world: &mut ApplicationWorld, squeezed_name: &str) {
    let text = super::super::world::squeezed(&world.window_text("Model"));
    if !text.contains(squeezed_name) {
        let center = world.run_in_window("Model", "Origin").center();
        world.click(super::super::diagnostics::pointer_pixels(center));
        world.pump(Vec::new());
        world.pump(Vec::new());
        let text = super::super::world::squeezed(&world.window_text("Model"));
        if !text.contains(squeezed_name) {
            let center = world.run_in_window("Model", "Origin").center();
            world.double_click(super::super::diagnostics::pointer_pixels(center));
            world.pump(Vec::new());
            world.pump(Vec::new());
        }
    }
    let plane_row = world.run_in_window("Model", squeezed_name).center();
    world.click(super::super::diagnostics::pointer_pixels(plane_row));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn select_symmetry_mode_and_click_plane(world: &mut ApplicationWorld) {
    let mode_btn = world.run_in_window(ALIGN_WINDOW, "SymmetryPlane").center();
    world.click(super::super::diagnostics::pointer_pixels(mode_btn));
    world.pump(Vec::new());
    world.pump(Vec::new());
    let pixel =
        crate::HeadWindow::model_pixel(&world.app().window.native, LENGTH_SYMMETRY_WORLD_CM)
            .unwrap_or_else(|e| panic!("model_pixel(length symmetry plane): {e}"));
    world.click(pixel);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[given("the user creates a default freeform Box with Length Symmetry enabled")]
fn given_creates_default_box_with_length_symmetry(world: &mut ApplicationWorld) {
    super::solid_freeform_box::setup::open_box_command(world);
    super::solid_freeform_box::setup::expand_origin_and_click_xy_plane(world);
    super::solid_freeform_box::setup::click_viewport_center(world);
    super::solid_freeform_box::setup::click_box_control(world, "Length Symmetry");
    super::solid_freeform_box::setup::assert_box_preview_ready(world);
    super::solid_freeform_box::setup::click_box_control(world, "OK");
    assert_eq!(
        world.state().authoring,
        GuiAuthoringContext::Freeform,
        "expected Freeform editing after creating Box with Length Symmetry"
    );
}

#[given("the freeform is being edited with its symmetry plane visible")]
fn given_freeform_edited_with_symmetry_plane_visible(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().authoring,
        GuiAuthoringContext::Freeform,
        "expected Freeform editing context"
    );
    assert!(
        count_rgba(world, SYMMETRY_PLANE_COLOR) >= 2,
        "expected visible Length Symmetry plane triangles in viewport"
    );
}

#[when("Align Form is opened")]
fn when_align_form_opened(world: &mut ApplicationWorld) {
    open_align_form_dialog(world);
}

#[then("Geometry, Target Plane, Flip, and mode controls appear")]
fn then_align_controls_appear(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(ALIGN_WINDOW));
    for expected in ["Geometry", "TargetPlane", "Flip", "Vertex", "SymmetryPlane"] {
        assert!(
            text.contains(expected),
            "expected {expected} control in Align Form dialog, saw {text}"
        );
    }
}

#[then("OK is disabled before selections")]
fn then_ok_disabled_before_selections(world: &mut ApplicationWorld) {
    assert!(
        !world.run_is_enabled("OK"),
        "expected OK disabled before selections"
    );
    let align = world
        .state()
        .freeform_align
        .expect("expected freeform_align state");
    assert!(align.active);
    assert!(!align.preview_valid);
}

#[given("Vertex mode is active")]
fn given_vertex_mode_active(world: &mut ApplicationWorld) {
    open_align_form_dialog(world);
    let align = world
        .state()
        .freeform_align
        .expect("expected freeform_align state");
    assert_eq!(align.mode, GuiFreeformAlignMode::Vertex);
    assert!(
        purple_centroid_x(world).abs() < 0.25,
        "expected initial box centered near x=0 before alignment"
    );
}

#[when("a freeform vertex is selected")]
fn when_freeform_vertex_selected(world: &mut ApplicationWorld) {
    let pixel = crate::HeadWindow::model_pixel(&world.app().window.native, TARGET_VERTEX_WORLD_CM)
        .unwrap_or_else(|e| panic!("model_pixel(freeform vertex): {e}"));
    world.click(pixel);
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("Target Plane becomes active")]
fn then_target_plane_becomes_active(world: &mut ApplicationWorld) {
    let align = world
        .state()
        .freeform_align
        .expect("expected freeform_align state");
    assert!(
        align.geometry_selected,
        "expected source geometry selected before Target Plane activates"
    );
    assert_eq!(
        align.active_selector,
        GuiFreeformAlignSelector::TargetPlane,
        "expected Target Plane selector to become active"
    );
}

#[when("YZ Plane is selected")]
fn when_yz_plane_selected(world: &mut ApplicationWorld) {
    click_origin_plane(world, "YZPlane");
}

#[then("a preview appears and OK becomes available")]
fn then_preview_appears_and_ok_available(world: &mut ApplicationWorld) {
    let align = world
        .state()
        .freeform_align
        .expect("expected freeform_align state");
    assert!(align.preview_valid, "expected valid alignment preview");
    assert!(world.run_is_enabled("OK"), "expected OK enabled");
    assert!(
        count_rgba(world, TARGET_PLANE_COLOR) >= 2,
        "expected target plane preview indicator in viewport"
    );
    let shifted_x = purple_centroid_x(world);
    assert!(
        shifted_x > 2.5,
        "expected form preview visibly shifted along +X toward YZ Plane, saw centroid x={shifted_x}"
    );
}

#[then("the dialog closes and the form is visibly repositioned")]
fn then_dialog_closes_and_form_repositioned(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(ALIGN_WINDOW).is_none(),
        "expected Align Form dialog to close after OK"
    );
    let align = world
        .state()
        .freeform_align
        .expect("expected freeform_align state after OK");
    assert!(!align.active);
    assert_eq!(align.committed_alignment_count, 1);
    let shifted_x = purple_centroid_x(world);
    assert!(
        shifted_x > 2.5,
        "expected committed form visibly repositioned along +X, saw centroid x={shifted_x}"
    );
}

#[given("Align Form is open")]
fn given_align_form_open(world: &mut ApplicationWorld) {
    open_align_form_dialog(world);
}

#[when("Symmetry Plane mode is selected and the displayed symmetry plane is clicked")]
fn when_symmetry_plane_mode_and_clicked(world: &mut ApplicationWorld) {
    select_symmetry_mode_and_click_plane(world);
}

#[when("XZ Plane is selected")]
fn when_xz_plane_selected(world: &mut ApplicationWorld) {
    click_origin_plane(world, "XZPlane");
}

#[given("Align Form is open with the symmetry plane and target selected")]
fn given_align_form_open_with_symmetry_and_target(world: &mut ApplicationWorld) {
    open_align_form_dialog(world);
    select_symmetry_mode_and_click_plane(world);
    click_origin_plane(world, "XZPlane");
    let align = world
        .state()
        .freeform_align
        .expect("expected freeform_align state");
    assert!(
        align.preview_valid,
        "expected valid symmetry-plane alignment preview before Cancel"
    );
}

#[then("the dialog closes without accepting that alignment")]
fn then_dialog_closes_without_accepting_alignment(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(ALIGN_WINDOW).is_none(),
        "expected Align Form dialog closed after Cancel"
    );
    let align = world
        .state()
        .freeform_align
        .expect("expected freeform_align state after Cancel");
    assert!(!align.active);
    assert_eq!(
        align.committed_alignment_count, 0,
        "expected Cancel to leave committed_alignment_count at 0"
    );
    let centroid_x = purple_centroid_x(world);
    assert!(
        centroid_x.abs() < 0.5,
        "expected unaligned form near x=0 after Cancel, saw centroid x={centroid_x}"
    );
}
