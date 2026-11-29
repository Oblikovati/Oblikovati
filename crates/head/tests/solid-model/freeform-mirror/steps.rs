// SPDX-License-Identifier: GPL-2.0-only
//! Desktop Wayland BDD bindings for Part Freeform Mirror scenarios (#3918).
use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiAuthoringContext, GuiFreeformMirrorPreview};

const MIRROR_WINDOW: &str = "Freeform Mirror";
const MIRROR_PREVIEW_RGBA: [f32; 4] = [0.22, 0.72, 0.88, 0.62];
const MIRROR_PLANE_RGBA: [f32; 4] = [0.96, 0.62, 0.04, 0.38];
const MIRROR_COMMITTED_RGBA: [f32; 4] = [0.46, 0.42, 0.86, 1.0];

fn count_approx_rgba(world: &mut ApplicationWorld, target: [f32; 4]) -> usize {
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

fn orient_isometric_for_picking(world: &mut ApplicationWorld) {
    world
        .app()
        .window
        .native
        .view
        .set_camera(oblikovati_viewport::ViewportCamera {
            eye: [16.0, -18.0, 14.0],
            target: [0.0, 0.0, 1.25],
            up: [0.0, 0.0, 1.0],
            ..Default::default()
        })
        .expect("expected valid isometric camera");
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn click_model_point(world: &mut ApplicationWorld, point_cm: [f64; 3]) {
    let pixel = crate::HeadWindow::model_pixel(&world.app().window.native, point_cm)
        .unwrap_or_else(|e| panic!("model_pixel({point_cm:?}): {e}"));
    world.click(pixel);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[when("Mirror is chosen from the Symmetry menu")]
fn when_mirror_chosen_from_symmetry_menu(world: &mut ApplicationWorld) {
    orient_isometric_for_picking(world);
    let ribbon_btn = world.run("Symmetry").center();
    world.click(super::super::diagnostics::pointer_pixels(ribbon_btn));
    world.pump(Vec::new());
    world.pump(Vec::new());
    let mirror_item = world
        .frame
        .runs
        .iter()
        .filter(|r| super::super::world::squeezed(&r.text) == "Mirror")
        .max_by(|a, b| a.center()[1].total_cmp(&b.center()[1]))
        .unwrap_or_else(|| {
            panic!(
                "expected Mirror menu item in Symmetry popup, saw {}",
                world.text()
            )
        })
        .center();
    world.click(super::super::diagnostics::pointer_pixels(mirror_item));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the dialog shows Body and Mirror Plane selectors and Weld settings")]
fn then_dialog_shows_body_plane_and_weld(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(MIRROR_WINDOW).is_some(),
        "expected Freeform Mirror dialog to open, saw {}",
        world.text()
    );
    let text = super::super::world::squeezed(&world.window_text(MIRROR_WINDOW));
    assert!(
        text.contains("Body:")
            && text.contains("MirrorPlane:")
            && text.contains("Weld")
            && text.contains("WeldTolerance")
            && text.contains("0.010mm"),
        "expected Body, Mirror Plane, Weld, and Weld Tolerance in dialog, saw {text}"
    );
}

#[then("OK is disabled before selection")]
fn then_ok_disabled_before_selection(world: &mut ApplicationWorld) {
    assert!(
        !world.run_is_enabled("OK"),
        "expected OK disabled before selecting body and mirror plane"
    );
}

#[given("the Mirror dialog is open")]
fn given_mirror_dialog_open(world: &mut ApplicationWorld) {
    when_mirror_chosen_from_symmetry_menu(world);
    then_dialog_shows_body_plane_and_weld(world);
}

#[when("a freeform body is selected")]
fn when_freeform_body_selected(world: &mut ApplicationWorld) {
    click_model_point(world, [0.0, 0.0, 2.5]);
}

#[then("Mirror Plane becomes active")]
fn then_mirror_plane_becomes_active(world: &mut ApplicationWorld) {
    let text = super::super::world::squeezed(&world.window_text(MIRROR_WINDOW));
    assert!(
        text.contains("Body:FreeformBody1")
            && text.contains("MirrorPlane:SelectMirrorPlane(Active)"),
        "expected Body populated and Mirror Plane active, saw {text}"
    );
}

#[when("the YZ origin plane is selected")]
fn when_yz_origin_plane_selected(world: &mut ApplicationWorld) {
    if !world.frame.runs.iter().any(|r| r.text == "YZPlane") {
        let origin = world.run("Origin").center();
        world.click(super::super::diagnostics::pointer_pixels(origin));
        world.pump(Vec::new());
        world.pump(Vec::new());
    }
    let yz = world.run("YZPlane").center();
    world.click(super::super::diagnostics::pointer_pixels(yz));
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("a mirrored preview appears and OK becomes available")]
fn then_mirrored_preview_and_ok_available(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .freeform_mirror_preview
        .expect("expected freeform_mirror_preview state");
    assert!(
        matches!(
            preview.result,
            GuiFreeformMirrorPreview::Ready {
                mirrored_triangles
            } if mirrored_triangles > 0
        ),
        "expected Ready mirrored preview, saw {:?}",
        preview.result
    );
    assert!(
        count_approx_rgba(world, MIRROR_PREVIEW_RGBA) > 0,
        "expected mirrored preview triangles in viewport"
    );
    assert!(
        count_approx_rgba(world, MIRROR_PLANE_RGBA) >= 2,
        "expected mirror plane indicator triangles in viewport"
    );
    assert!(
        world.run_is_enabled("OK"),
        "expected OK enabled after selecting body and YZ plane"
    );
}

#[given("the Mirror dialog is open with Weld checked and a tolerance displayed")]
fn given_mirror_dialog_open_with_weld_checked(world: &mut ApplicationWorld) {
    given_mirror_dialog_open(world);
    assert!(
        world.run_is_enabled("WeldTolerance"),
        "expected Weld Tolerance enabled while Weld is checked"
    );
}

#[given("Weld is cleared")]
#[when("Weld is cleared")]
fn clear_weld_checkbox(world: &mut ApplicationWorld) {
    let weld = world.run_in_window(MIRROR_WINDOW, "Weld").center();
    world.click(super::super::diagnostics::pointer_pixels(weld));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the Weld Tolerance field becomes disabled")]
fn then_weld_tolerance_disabled(world: &mut ApplicationWorld) {
    assert!(
        !world.run_is_enabled("WeldTolerance"),
        "expected Weld Tolerance field disabled after clearing Weld"
    );
}

#[given("the Mirror dialog is open with a freeform body and YZ origin plane selected")]
fn given_mirror_dialog_with_body_and_yz_plane(world: &mut ApplicationWorld) {
    given_mirror_dialog_open(world);
    when_freeform_body_selected(world);
    then_mirror_plane_becomes_active(world);
    when_yz_origin_plane_selected(world);
    then_mirrored_preview_and_ok_available(world);
}

#[then("the dialog closes and mirrored geometry remains visible")]
fn then_dialog_closes_and_mirrored_geometry_visible(world: &mut ApplicationWorld) {
    assert!(
        super::super::diagnostics::window_geometry(MIRROR_WINDOW).is_none(),
        "expected Freeform Mirror dialog closed after OK"
    );
    assert_eq!(
        world.state().authoring,
        GuiAuthoringContext::Freeform,
        "expected Freeform workspace active after accepting Mirror"
    );
    assert!(
        count_approx_rgba(world, MIRROR_COMMITTED_RGBA) > 0,
        "expected committed mirrored geometry visible in Freeform viewport"
    );
}
