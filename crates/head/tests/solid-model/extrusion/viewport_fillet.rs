// SPDX-License-Identifier: GPL-2.0-only
//! Native Fillet selection and creation for viewport scenarios (#4045).
use super::acceptance::feature_count;
use super::viewport_interaction::committed_extrusion;
use super::*;

#[given("a valid solid model is open and a feature tool has a viewport selection field active")]
#[given("a solid feature tool is requesting model geometry")]
fn fillet_waits_for_edge(world: &mut ApplicationWorld) {
    committed_extrusion(world);
    super::viewport_interaction::click_text_native(world, "Fillet");
    world.expect_text("Select Edges");
    assert_eq!(world.state().selected_edge_count, 0);
    assert!(!world.state().extrude_preview_active);
}

#[given("its required eligible model entities are available in the viewport")]
fn solid_is_available(world: &mut ApplicationWorld) {
    assert_eq!(world.state().browser.unwrap().bodies.len(), 1);
}

#[when("the user clicks an eligible model entity requested by that field")]
#[when("the user picks the required entities")]
pub(super) fn pick_fillet_edge(world: &mut ApplicationWorld) {
    let point = first_top_edge_midpoint(world);
    let pixel = world.app().window.native.view.model_pixel(point).unwrap();
    super::viewport_interaction::click_at(world, pixel);
    world.pump(Vec::new());
    assert_eq!(
        world.state().selected_edge_count,
        1,
        "edge at {point:?}, pixel {pixel:?}"
    );
}

fn first_top_edge_midpoint(world: &mut ApplicationWorld) -> [f64; 3] {
    let max_z = world
        .app()
        .window
        .scene_triangles
        .iter()
        .flat_map(|tri| tri.positions)
        .map(|p| f64::from(p[2]))
        .fold(f64::NEG_INFINITY, f64::max);
    let z = if max_z.is_finite() { max_z } else { 1. };
    let document = world.active_id();
    let session = world
        .app()
        .owner
        .documents()
        .workspace()
        .session(document)
        .unwrap();
    let sketch = session.snapshot().sketches.sketches().first().unwrap();
    let geometry = sketch.geometry();
    let [a, b] = geometry.lines()[0]
        .endpoints
        .map(|id| geometry.point(id).unwrap().position);
    [(a[0] + b[0]) / 2., (a[1] + b[1]) / 2., z]
}

#[then("the field identifies the selected entity and its type")]
fn selected_edge_is_identified(world: &mut ApplicationWorld) {
    world.expect_text("1 Edge");
    assert_eq!(world.state().selected_edge_count, 1);
}

pub(in super::super) fn selected_edge_is_visible(world: &mut ApplicationWorld) {
    let point = first_top_edge_midpoint(world);
    let pixel = world.app().window.native.view.model_pixel(point).unwrap();
    let capture = super::super::capture_framebuffer(&mut world.app().window.native);
    let [width, height] = capture.extent.map(|side| side as i32);
    let found = (pixel[1] - 3..=pixel[1] + 3)
        .filter(|row| (0..height).contains(row))
        .any(|row| {
            (pixel[0] - 3..=pixel[0] + 3)
                .filter(|col| (0..width).contains(col))
                .any(|col| {
                    let offset = ((row * width + col) * 4) as usize;
                    let color = &capture.rgba[offset..offset + 4];
                    color[1] > color[0] && color[1] > color[2]
                })
        });
    assert!(
        found,
        "edge pixel {:?}",
        world.pixel_at(pixel.map(|value| usize::try_from(value).unwrap()))
    );
}

#[then("the feature preview reflects the selected geometry and current parameters")]
fn selected_fillet_is_previewed(world: &mut ApplicationWorld) {
    assert!(world.state().extrude_preview_active);
    world.expect_text("2 mm");
    assert_eq!(feature_count(world), 1);
    let capture = super::super::capture_framebuffer(&mut world.app().window.native);
    let windows = super::super::diagnostics::window_occlusions();
    assert!(
        super::super::solid_visibility::visible_preview_fill(&capture, &windows)
            || super::super::solid_visibility::visible_replacement_preview_fill(&capture, &windows)
    );
    change_fillet_radius(world, "3");
    let updated = super::super::capture_framebuffer(&mut world.app().window.native);
    assert!(
        super::viewport_interaction::preview_changed_outside_windows(&capture, &updated, &windows)
    );
    assert!(world.state().extrude_preview_active);
}

fn change_fillet_radius(world: &mut ApplicationWorld, radius: &str) {
    let label = world.run_in_window("Fillet", "Radius").clone();
    if world.app().window.native.view.uses_wayland() {
        let (origin, size) = super::super::diagnostics::window_geometry("Fillet").unwrap();
        let position = super::super::diagnostics::pointer_pixels([
            origin[0] + size[0] * 0.72,
            label.center()[1],
        ]);
        world.pump(vec![oblikovati_viewport::ViewportEvent::Input(
            oblikovati_viewport::ViewportInput::Motion {
                position,
                modifiers: Default::default(),
            },
        )]);
        world.click(position);
        world.pump(Vec::new());
        world.key(ViewportPhysicalKey::A, true);
        world.pump(Vec::new());
        world.key(ViewportPhysicalKey::Backspace, false);
        world.pump(Vec::new());
        world.type_text(radius);
        world.pump(Vec::new());
        world.key(ViewportPhysicalKey::Tab, false);
        world.pump(Vec::new());
        world.pump(Vec::new());
    } else {
        let position = [label.minimum[0] as i32 - 30, label.center()[1] as i32];
        super::super::x11_input::click(position);
        world.pump(Vec::new());
        super::super::x11_input::press_control_a();
        super::super::x11_input::type_digits(radius);
        world.pump(Vec::new());
    }
    world.expect_text(radius);
}

#[then("the tool's confirmation state reflects whether its required inputs are complete")]
fn fillet_can_commit(world: &mut ApplicationWorld) {
    let state = world.state();
    let (generation, edges) = state.fillet_selection.clone().unwrap();
    let action = oblikovati_gui::GuiShellAction::CreateFillet(oblikovati_gui::GuiFilletRequest {
        document: state.document.unwrap(),
        generation,
        edges,
        radius: "3 mm".into(),
    });
    assert!(action.enabled(&state));
}

#[given("a solid feature tool displays a valid preview after viewport selection")]
fn fillet_preview_is_ready(world: &mut ApplicationWorld) {
    fillet_waits_for_edge(world);
    pick_fillet_edge(world);
    selected_fillet_is_previewed(world);
}

#[when("the user confirms the feature")]
fn confirm_fillet(world: &mut ApplicationWorld) {
    if world.app().window.native.view.uses_wayland()
        && super::super::diagnostics::window_geometry("Fillet").is_some()
    {
        let position =
            super::super::diagnostics::pointer_pixels(world.run_in_window("Fillet", "OK").center());
        world.pump(vec![oblikovati_viewport::ViewportEvent::Input(
            oblikovati_viewport::ViewportInput::Motion {
                position,
                modifiers: Default::default(),
            },
        )]);
        world.click(position);
        world.pump(Vec::new());
        world.pump(Vec::new());
    } else {
        super::viewport_interaction::click_text_native(world, "OK");
    }
}

#[then("the preview is committed to the model")]
fn fillet_is_committed(world: &mut ApplicationWorld) {
    assert!(!world.state().extrude_preview_active);
    assert_eq!(feature_count(world), 2);
}

#[then("a feature entry appears in the model browser")]
fn fillet_is_in_browser(world: &mut ApplicationWorld) {
    let browser = world.state().browser.unwrap();
    assert!(
        browser
            .features
            .iter()
            .any(|feature| feature.name == "Fillet1" && feature.kind == "Fillet")
    );
    world.expect_text("Fillet1");
}
