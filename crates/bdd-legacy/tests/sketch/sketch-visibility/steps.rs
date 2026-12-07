// SPDX-License-Identifier: GPL-2.0-only
//! Native sketch visibility against a solid and its active sketch profile.
use super::super::workspace_layout::browser_feature::{
    choose_menu_row, click_branch_arrow, open_extruded_part_for_second_sketch, right_click_row,
};
use super::super::{ApplicationWorld, diagnostics, scenario_root, solid_visibility};
use cucumber::{given, then, when};
use oblikovati_gui::GuiAuthoringContext;

const BODY_PROPERTIES_FIXTURE: &str = "fixtures/cad/body-properties-start.opd";

#[test]
fn finishing_an_isolated_sketch_restores_the_model_without_a_visibility_edit() {
    let mut world = ApplicationWorld::new();
    active_sketch_with_solid(&mut world);
    let generation = world.state().document_generation;
    hide_available(&mut world);
    hide_others(&mut world);
    assert_eq!(world.state().document_generation, generation);
    assert_solid(&mut world, false);
    world.click_text("Finish Sketch");
    assert_solid(&mut world, true);
    assert!(!world.state().sketch_isolated);
    world.close();
}

#[given("`fixtures/cad/body-properties-start.opd` is open with Sketch1 being edited")]
fn open_fixture_with_sketch1_edited(world: &mut ApplicationWorld) {
    let source = scenario_root().join(BODY_PROPERTIES_FIXTURE);
    let copy = world.scratch_folder().join("body-properties-start.opd");
    std::fs::copy(&source, &copy).unwrap_or_else(|error| {
        panic!(
            "copy fixture {} -> {}: {error}",
            source.display(),
            copy.display()
        )
    });
    let document = world
        .app()
        .owner
        .document_host()
        .open_path(&copy, true)
        .unwrap();
    world.pump(Vec::new());
    world.activate_through_tab(document);
    world.pump(Vec::new());
    click_branch_arrow(world, "Solid Bodies");
    let run = world.run("Solid1");
    world.observed_row_plain = Some([run.color[0], run.color[1], run.color[2], run.alpha]);
    right_click_row(world, "Sketch1");
    choose_menu_row(world, "Edit Sketch");
    assert_eq!(world.state().authoring, GuiAuthoringContext::Sketch);
    world.record_initial_sketch();
}

#[given("the solid body's shading is visible around the active sketch")]
fn solid_shading_visible_around_sketch(world: &mut ApplicationWorld) {
    assert_solid(world, true);
}

#[given("a sketch is active with surrounding model shading visible")]
fn active_sketch_with_solid(world: &mut ApplicationWorld) {
    open_extruded_part_for_second_sketch(world);
    world.start_sketch();
    world.draw_rectangle();
    world.escape();
    world.pump(Vec::new());
    click_branch_arrow(world, "Solid Bodies");
    let run = world.run("Solid1");
    world.observed_row_plain = Some([run.color[0], run.color[1], run.color[2], run.alpha]);
    world.record_initial_sketch();
    assert_solid(world, true);
}

#[given("Hide Others is available in the empty-canvas context menu")]
fn hide_available(world: &mut ApplicationWorld) {
    open_menu(world);
    assert!(world.run_is_enabled("Hide Others"));
    assert!(!world.run_is_enabled("Show All"));
}

#[when("the user chooses Hide Others")]
fn hide_others(world: &mut ApplicationWorld) {
    world.click_text("Hide Others");
    world.pump(Vec::new());
}

#[given("the user chooses Hide Others from the active sketch context menu")]
fn hide_others_from_context_menu(world: &mut ApplicationWorld) {
    hide_available(world);
    hide_others(world);
    assert_solid(world, false);
}

#[then("the surrounding model shading disappears")]
fn shading_hidden(world: &mut ApplicationWorld) {
    assert_solid(world, false);
}

#[then("the active sketch outlines remain visible")]
fn sketch_remains(world: &mut ApplicationWorld) {
    let geometry = world.edited_geometry();
    let original = &world.observed_sketch.as_ref().unwrap().geometry;
    assert_eq!(geometry.lines(), original.lines());
    assert!(
        visible_sketch_outline(world),
        "expected the active sketch outline on the canvas"
    );
}

#[then("the surrounding model browser entries appear dim")]
#[given("the surrounding model browser entries appear dim")]
fn body_dim(world: &mut ApplicationWorld) {
    let prior = world.observed_row_plain.unwrap();
    let prior_luma = row_luma(&prior);
    for label in surrounding_browser_labels(world) {
        let row = world.run(&label);
        let color = [row.color[0], row.color[1], row.color[2], row.alpha];
        assert!(
            row_luma(&color) < prior_luma,
            "{label} row {:?} alpha {}: expected dimmer than {prior:?}",
            row.color,
            row.alpha
        );
    }
}

#[when("the user reopens the context menu")]
fn reopen_menu(world: &mut ApplicationWorld) {
    if super::super::assembly_constraint_dialog::handle_reopen_context_menu(world) {
        return;
    }
    open_menu(world);
}

#[then("Show All is available and Hide Others is disabled")]
fn restore_available(world: &mut ApplicationWorld) {
    assert!(world.run_is_enabled("Show All"));
    assert!(!world.run_is_enabled("Hide Others"));
}

#[given("Hide Others has been applied in the fixture sketch")]
fn isolated_sketch(world: &mut ApplicationWorld) {
    active_sketch_with_solid(world);
    hide_available(world);
    hide_others(world);
    assert_solid(world, false);
}

#[when("the user opens the empty-canvas context menu and choose Show All")]
fn show_all(world: &mut ApplicationWorld) {
    open_menu(world);
    world.click_text("Show All");
    world.pump(Vec::new());
}

#[then("surrounding model shading is visible again")]
fn shading_restored(world: &mut ApplicationWorld) {
    assert_solid(world, true);
}

#[then("the browser entries return to their earlier appearance")]
fn body_restored(world: &mut ApplicationWorld) {
    for label in surrounding_browser_labels(world) {
        let row = world.run(&label);
        let color = [row.color[0], row.color[1], row.color[2], row.alpha];
        assert_eq!(
            Some(color),
            world.observed_row_plain,
            "{label} row did not return to normal appearance"
        );
    }
}

#[then("Show All is disabled and Hide Others is available")]
fn hide_available_again(world: &mut ApplicationWorld) {
    assert!(!world.run_is_enabled("Show All"));
    assert!(world.run_is_enabled("Hide Others"));
}

#[then("the menu closes and restored visibility remains")]
fn menu_closed(world: &mut ApplicationWorld) {
    world.expect_no_text("Hide Others");
    assert_solid(world, true);
}

fn surrounding_browser_labels(world: &mut ApplicationWorld) -> Vec<String> {
    let mut labels = vec!["Solid1".to_string()];
    if let Some(browser) = world.state().browser
        && let Some(feature) = browser.features.first()
    {
        labels.push(feature.name.clone());
    }
    labels
}

fn row_luma(rgba: &[u8; 4]) -> u32 {
    rgba[..3].iter().map(|value| u32::from(*value)).sum::<u32>() * u32::from(rgba[3])
}

fn open_menu(world: &mut ApplicationWorld) {
    let [left, _, _, bottom] = world.viewport_bounds();
    world.right_click([left as i32 + 60, bottom as i32 - 60]);
    world.pump(Vec::new());
}

fn assert_solid(world: &mut ApplicationWorld, expected: bool) {
    let visible_bodies = world
        .app()
        .window
        .native
        .scene_status()
        .map(|status| status.visible_bodies);
    assert_eq!(
        visible_bodies,
        Some(usize::from(expected)),
        "expected visible_bodies={} when solid expected={expected}",
        usize::from(expected)
    );
    let capture = super::super::super::capture_framebuffer(&mut world.app().window.native);
    let windows = diagnostics::window_occlusions();
    let shaded_pixels = bright_solid_pixel_count(&capture, &windows);
    assert_eq!(
        shaded_pixels >= 1000,
        expected,
        "expected solid shading visible={expected}, found {shaded_pixels} shaded solid pixels"
    );
}

fn bright_solid_pixel_count(
    capture: &oblikovati_viewport::ViewportCapture,
    windows: &[[f32; 4]],
) -> usize {
    let width = capture.extent[0] as usize;
    capture
        .rgba
        .as_chunks::<4>()
        .0
        .iter()
        .enumerate()
        .filter(|(index, pixel)| {
            pixel[0] >= 120
                && solid_visibility::neutral_fixture_hue(*pixel)
                && !windows.iter().any(|window| {
                    let x = (index % width) as f32;
                    let y = (index / width) as f32;
                    x >= window[0] && x < window[2] && y >= window[1] && y < window[3]
                })
        })
        .count()
}

fn visible_sketch_outline(world: &mut ApplicationWorld) -> bool {
    let geometry = world.edited_geometry();
    let segments: Vec<([i32; 2], [i32; 2])> = geometry
        .lines()
        .iter()
        .filter_map(|line| {
            let start = geometry.point(line.endpoints[0]).ok()?.position;
            let end = geometry.point(line.endpoints[1]).ok()?.position;
            Some((world.sketch_pixel_of(start), world.sketch_pixel_of(end)))
        })
        .collect();
    let capture = super::super::super::capture_framebuffer(&mut world.app().window.native);
    let width = capture.extent[0] as i32;
    let height = capture.extent[1] as i32;
    segments.iter().any(|&(a, b)| {
        let dx = (b[0] - a[0]) as f64;
        let dy = (b[1] - a[1]) as f64;
        let len = dx.hypot(dy);
        if len < 10.0 {
            return false;
        }
        let nx = (-dy / len * 10.0).round() as i32;
        let ny = (dx / len * 10.0).round() as i32;
        let samples = 24;
        let hits = (2..samples - 2)
            .filter(|&i| {
                let t = i as f64 / samples as f64;
                let cx = a[0] + (dx * t).round() as i32;
                let cy = a[1] + (dy * t).round() as i32;
                let bx = cx + nx;
                let by = cy + ny;
                if bx < 0 || by < 0 || bx >= width || by >= height {
                    return false;
                }
                let bg_at = ((by * width + bx) * 4) as usize;
                let bg = &capture.rgba[bg_at..bg_at + 3];
                (-2..=2).any(|oy| {
                    (-2..=2).any(|ox| {
                        let px = cx + ox;
                        let py = cy + oy;
                        if px < 0 || py < 0 || px >= width || py >= height {
                            return false;
                        }
                        let at = ((py * width + px) * 4) as usize;
                        let contrast: u32 = capture.rgba[at..at + 3]
                            .iter()
                            .zip(bg)
                            .map(|(line, background)| u32::from(line.abs_diff(*background)))
                            .sum();
                        contrast > 45
                    })
                })
            })
            .count();
        hits >= 8
    })
}
