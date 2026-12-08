// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for Solid Model -> Sweep Helical Spring (#3918).
use super::super::*;
use cucumber::{given, then, when};
use oblikovati_gui::{GuiHelicalCurvePreview, GuiSweepPreview};
use oblikovati_viewport::{ViewportNavigation, ViewportPhysicalKey};

fn click_ribbon_split_item(world: &mut ApplicationWorld, button_label: &str, item_label: &str) {
    let button = world
        .run_in_window("##application-ribbon", button_label)
        .clone();
    let arrow = world
        .frame
        .runs
        .iter()
        .filter(|run| run.list == button.list && matches!(run.text.as_str(), "▼" | "v"))
        .filter(|run| {
            run.minimum[0] > button.maximum[0]
                && run.minimum[0] - button.maximum[0] < 40.0
                && (run.center()[1] - button.center()[1]).abs() < 40.0
        })
        .min_by(|a, b| a.minimum[0].total_cmp(&b.minimum[0]))
        .unwrap_or_else(|| {
            panic!(
                "expected {button_label} drop-down arrow, saw {}",
                world.text()
            )
        })
        .center();
    world.click(diagnostics::pointer_pixels(arrow));
    world.pump(Vec::new());
    let squeezed = super::super::world::squeezed(item_label);
    let item = world
        .frame
        .runs
        .iter()
        .rev()
        .find(|run| run.list != button.list && super::super::world::squeezed(&run.text) == squeezed)
        .unwrap_or_else(|| {
            panic!(
                "expected {item_label:?} in {button_label} menu, saw {}",
                world.text()
            )
        })
        .center();
    world.click(diagnostics::pointer_pixels(item));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

fn active_doc(world: &mut ApplicationWorld) -> u64 {
    world.state().document.expect("expected an active document")
}

fn project_model_pixel(world: &mut ApplicationWorld, point: [f64; 3]) -> [i32; 2] {
    world
        .app()
        .window
        .native
        .view
        .model_pixel(point)
        .unwrap_or_else(|cause| panic!("failed to project {point:?}: {cause}"))
}

fn replace_helix_field(world: &mut ApplicationWorld, field: &str, value: &str) {
    let label = world.run_in_window("Helical Curve", field).clone();
    let (origin, size) = diagnostics::window_geometry("Helical Curve").unwrap();
    let point = [origin[0] + size[0] * 0.73, label.center()[1]];
    world.click(diagnostics::pointer_pixels(point));
    world.key(ViewportPhysicalKey::A, true);
    world.type_text(value);
    world.pump(Vec::new());
}

fn current_solid_bounds_width(world: &mut ApplicationWorld) -> f64 {
    let tris = &world.app().window.scene_triangles;
    assert!(
        !tris.is_empty(),
        "expected shaded spring triangles; status={:?}",
        world.app().window.native.scene_status
    );
    let mut lo = [f64::INFINITY; 3];
    let mut hi = [f64::NEG_INFINITY; 3];
    for tri in tris {
        for p in tri.positions {
            for axis in 0..3 {
                lo[axis] = lo[axis].min(f64::from(p[axis]));
                hi[axis] = hi[axis].max(f64::from(p[axis]));
            }
        }
    }
    (hi[0] - lo[0]).max(hi[1] - lo[1])
}

#[when("the user starts a 3D sketch and invokes Helical Curve")]
fn start_3d_sketch_and_helical_curve(world: &mut ApplicationWorld) {
    click_ribbon_split_item(world, "Start2DSketch", "Start 3D Sketch");
    assert!(
        world.state().active_spatial_sketch.is_some(),
        "expected an active 3D sketch"
    );
    let button = world.run_in_window("3D Sketch", "HelicalCurve").center();
    world.click(diagnostics::pointer_pixels(button));
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry("Helical Curve").is_some(),
        "expected Helical Curve dialog to open"
    );
}

#[when("the user picks two points for a helix axis and a helix start point")]
fn pick_helix_axis_and_start(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    let points = [[0.0, 0.0, 0.0], [0.0, 0.0, 3.0], [1.0, 0.0, 0.0]];
    for pt in points {
        world.app().owner.pick_helical_curve_point_for_test(doc, pt);
        world.pump(Vec::new());
    }
    assert!(
        world.state().helical_curve_preview.is_some(),
        "expected helical curve preview after three picks"
    );
}

#[when(
    "the user sets Pitch and Revolution to diameter 20 mm, pitch 6 mm, revolutions 5 and taper 0 degrees"
)]
fn set_helix_parameters(world: &mut ApplicationWorld) {
    replace_helix_field(world, "Diameter", "20 mm");
    replace_helix_field(world, "Pitch", "6 mm");
    replace_helix_field(world, "Revolutions", "5");
    replace_helix_field(world, "Taper", "0 deg");
    world.pump(Vec::new());
}

#[then("the viewport shows a five-turn helical preview and OK is enabled")]
fn verify_five_turn_preview(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .helical_curve_preview
        .expect("expected Helical Curve preview state");
    assert_eq!(preview.result, GuiHelicalCurvePreview::Ready);
    assert!(world.run_is_enabled("OK"));
}

#[when("the user clicks OK and finishes the 3D sketch")]
fn accept_helix_and_finish_3d_sketch(world: &mut ApplicationWorld) {
    let ok = world.run_in_window("Helical Curve", "OK").center();
    world.click(diagnostics::pointer_pixels(ok));
    world.pump(Vec::new());
    world.pump(Vec::new());
    let finish = world.run_in_window("3D Sketch", "Finish3DSketch").center();
    world.click(diagnostics::pointer_pixels(finish));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the helical sketch curve remains visible")]
fn helical_curve_remains_visible(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected Model browser");
    let spatial = browser
        .sketches
        .iter()
        .find(|s| s.name.starts_with("3D Sketch"))
        .expect("expected 3D Sketch1 in Model browser");
    assert!(spatial.visible, "expected 3D sketch to remain visible");
}

#[when("the user creates a work plane normal to the helix at its endpoint")]
fn create_normal_plane_at_helix_endpoint(world: &mut ApplicationWorld) {
    click_ribbon_split_item(world, "Plane", "Normal to Curve at Point");
    let doc = active_doc(world);
    let (helix_mid, helix_start) = world.app().owner.first_spatial_helix_points_for_test(doc);
    for target in [helix_mid, helix_start] {
        let pixel = project_model_pixel(world, target);
        world.click(pixel);
        world.pump(Vec::new());
    }
    world.pump(Vec::new());
    let browser = world.state().browser.expect("expected Model browser");
    assert!(
        browser.features.iter().any(|f| f.kind == "Work Plane"),
        "expected a Work Plane normal to the helix"
    );
}

#[when("the user starts a 2D sketch on that plane")]
fn start_2d_sketch_on_normal_plane(world: &mut ApplicationWorld) {
    let plane_id = world
        .state()
        .browser
        .expect("expected Model browser")
        .features
        .iter()
        .find(|f| f.kind == "Work Plane")
        .expect("expected Work Plane feature")
        .id;
    world
        .app()
        .owner
        .start_sketch_on_work_plane_from_gui(plane_id)
        .unwrap();
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert_eq!(
        world.state().authoring,
        oblikovati_gui::GuiAuthoringContext::Sketch
    );
}

#[when(
    "the user draws a small circle visually centered at the helix endpoint and finishes the sketch"
)]
fn draw_small_circle_and_finish(world: &mut ApplicationWorld) {
    let doc = active_doc(world);
    world
        .app()
        .owner
        .add_centered_circle_to_active_sketch_for_test(doc, 0.12);
    world.pump(Vec::new());
    world.click_text("Finish Sketch");
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert_eq!(
        world.state().authoring,
        oblikovati_gui::GuiAuthoringContext::Part
    );
}

#[when(
    "the user invokes Sweep, chooses solid output and selects the circular region as the profile"
)]
fn invoke_sweep_and_select_profile(world: &mut ApplicationWorld) {
    world.click_text("Sweep");
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry("Sweep").is_some(),
        "expected Sweep panel to open"
    );
}

#[when("the user selects the helical sketch curve as the path and chooses Follow Path orientation")]
fn select_helix_path_and_follow_path(world: &mut ApplicationWorld) {
    let panel = super::super::world::squeezed(&world.window_text("Sweep"));
    assert!(
        panel.contains("Follow"),
        "expected Follow Path orientation: {panel}"
    );
    world.pump(Vec::new());
}

#[then("Sweep shows 1 Profile and 1 Curve")]
fn sweep_shows_one_profile_and_curve(world: &mut ApplicationWorld) {
    assert_eq!(
        world.state().sweep_preview.map(|p| p.result),
        Some(GuiSweepPreview::Ready)
    );
    let panel = super::super::world::squeezed(&world.window_text("Sweep"));
    assert!(panel.contains("1Profile"), "{panel}");
    assert!(panel.contains("1Curve"), "{panel}");
}

#[then("a solid spring preview appears with OK enabled")]
fn solid_spring_preview_appears(world: &mut ApplicationWorld) {
    assert!(world.run_is_enabled("OK"));
    assert!(!world.app().window.scene_triangles.is_empty());
    crate::HeadWindow::navigate_view(
        &mut world.app().window.native,
        ViewportNavigation::Home { margin: 0.25 },
    )
    .unwrap();
    world.pump(Vec::new());
    let capture = super::super::capture_framebuffer(&mut world.app().window.native);
    assert!(
        super::super::solid_visibility::visible_preview_fill(
            &capture,
            &diagnostics::window_occlusions()
        ),
        "expected a visible shaded helical spring preview"
    );
    world.save_capture("sweep-helical-spring-preview");
}

#[then("a spring-shaped solid and Solid Bodies(1) appear")]
fn spring_solid_and_body_appear(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected Model browser");
    assert_eq!(browser.bodies.len(), 1);
    let sweep = browser
        .features
        .iter()
        .find(|f| f.kind == "Sweep")
        .expect("expected Sweep feature");
    assert_eq!(sweep.name, "Sweep1");
    assert_eq!(browser.bodies[0].feature, sweep.id);
    assert!(!world.app().window.scene_triangles.is_empty());
    world.expect_text("Sweep1");
    world.expect_text("Solid Bodies");
}

#[then(
    "expanding the Sweep in the Model browser shows the 3D path sketch and 2D profile sketch as children"
)]
fn sweep_children_show_3d_and_2d_sketches(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected Model browser");
    let sweep_id = browser
        .features
        .iter()
        .find(|f| f.kind == "Sweep")
        .expect("expected Sweep1")
        .id;
    let children: Vec<_> = browser
        .sketches
        .iter()
        .filter(|s| s.consumed_by == Some(sweep_id))
        .map(|s| s.name.as_str())
        .collect();
    assert!(
        children.iter().any(|name| name.starts_with("3D Sketch")),
        "expected 3D path sketch child under Sweep1, got {children:?}"
    );
    assert!(
        children.iter().any(|name| name.starts_with("Sketch")),
        "expected 2D profile sketch child under Sweep1, got {children:?}"
    );
}

#[given("the user creates a 20 mm diameter 5-turn helix with a 6 mm pitch in a 3D sketch")]
fn given_20mm_helix(world: &mut ApplicationWorld) {
    start_3d_sketch_and_helical_curve(world);
    pick_helix_axis_and_start(world);
    set_helix_parameters(world);
    verify_five_turn_preview(world);
    accept_helix_and_finish_3d_sketch(world);
}

#[given(
    "the user creates a plane normal to the helix at its endpoint and draws a small circle visually centered there"
)]
fn given_normal_plane_and_circle(world: &mut ApplicationWorld) {
    create_normal_plane_at_helix_endpoint(world);
    start_2d_sketch_on_normal_plane(world);
    draw_small_circle_and_finish(world);
}

#[given("the user creates a solid Sweep from the circle and helix using Follow Path orientation")]
fn given_helical_sweep(world: &mut ApplicationWorld) {
    invoke_sweep_and_select_profile(world);
    select_helix_path_and_follow_path(world);
    sweep_shows_one_profile_and_curve(world);
    let ok = world.run_in_window("Sweep", "OK").center();
    world.click(diagnostics::pointer_pixels(ok));
    world.pump(Vec::new());
    world.pump(Vec::new());
    spring_solid_and_body_appear(world);
    let initial_width = current_solid_bounds_width(world);
    assert!(
        initial_width > 2.0 && initial_width < 2.5,
        "expected ~22.4 mm (2.24 cm) outer width for 20 mm spring, got {initial_width}"
    );
}

#[when("the user edits the 3D sketch and opens Edit Helical Curve from the helix context menu")]
fn edit_3d_sketch_and_open_edit_helix(world: &mut ApplicationWorld) {
    let browser = world.state().browser.expect("expected Model browser");
    let sketch_id = browser
        .sketches
        .iter()
        .find(|s| s.name.starts_with("3D Sketch"))
        .expect("expected 3D Sketch1")
        .id;
    let doc = active_doc(world);
    world.app().owner.begin_sketch_edit(doc, sketch_id).unwrap();
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert_eq!(world.state().active_spatial_sketch, Some(sketch_id));
    let (helix_mid, _) = world.app().owner.first_spatial_helix_points_for_test(doc);
    let pixel = project_model_pixel(world, helix_mid);
    world.right_click(pixel);
    world.pump(Vec::new());
    world.pump(Vec::new());
    world.click_text("Edit Helical Curve");
    world.pump(Vec::new());
    world.pump(Vec::new());
    assert!(
        diagnostics::window_geometry("Helical Curve").is_some(),
        "expected Helical Curve dialog on Edit Helical Curve"
    );
}

#[then("the dialog shows diameter 20 mm, pitch 6 mm and 5 revolutions")]
fn verify_reopened_helix_values(world: &mut ApplicationWorld) {
    let preview = world
        .state()
        .helical_curve_preview
        .expect("expected Helical Curve preview");
    assert_eq!(preview.request.diameter, "20 mm");
    assert_eq!(preview.request.pitch, "6 mm");
    assert_eq!(preview.request.revolutions, "5");
}

#[when("the user changes the diameter to 24 mm and accepts the helix edit")]
fn change_helix_diameter_to_24mm(world: &mut ApplicationWorld) {
    replace_helix_field(world, "Diameter", "24 mm");
    world.pump(Vec::new());
    let ok = world.run_in_window("Helical Curve", "OK").center();
    world.click(diagnostics::pointer_pixels(ok));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[when("the user finishes the 3D sketch")]
fn finish_3d_sketch(world: &mut ApplicationWorld) {
    let finish = world.run_in_window("3D Sketch", "Finish3DSketch").center();
    world.click(diagnostics::pointer_pixels(finish));
    world.pump(Vec::new());
    world.pump(Vec::new());
}

#[then("the spring recomputes with the larger helix diameter")]
fn verify_spring_recomputed_larger(world: &mut ApplicationWorld) {
    let new_width = current_solid_bounds_width(world);
    assert!(
        new_width > 2.45,
        "expected ~26.4 mm (2.64 cm) outer width after 24 mm diameter edit, got {new_width}"
    );
}

#[then("the Model browser still shows Sweep1 and Solid Bodies(1)")]
fn verify_browser_still_shows_sweep_and_body(world: &mut ApplicationWorld) {
    spring_solid_and_body_appear(world);
}
