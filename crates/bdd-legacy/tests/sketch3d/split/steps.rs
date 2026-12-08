// SPDX-License-Identifier: GPL-2.0-only
//! Canonical BDD steps for 3D Sketch -> Split (`sketch3d/split`).
use super::*;
use cucumber::{then, when};
use oblikovati_viewport::{ViewportEvent, ViewportInput, ViewportModifiers};

fn hover_pixel(world: &mut ApplicationWorld, pixel: [i32; 2]) {
    let motion = ViewportEvent::Input(ViewportInput::Motion {
        position: pixel,
        modifiers: ViewportModifiers::default(),
    });
    world.pump(vec![motion]);
    world.pump(vec![motion]);
}

#[when("the user hovers over Split in the 3D Sketch ribbon's Modify panel")]
fn hover_split_in_modify_panel(world: &mut ApplicationWorld) {
    world.pump(Vec::new());
    let center = world
        .run_in_window("##application-ribbon", "Split")
        .center();
    hover_pixel(world, diagnostics::pointer_pixels(center));
}

#[then("the tooltip says curve entities split into two or more sections")]
fn tooltip_says_split_into_sections(world: &mut ApplicationWorld) {
    world.expect_text("Splits curve entities into two or more sections.");
}

#[then(
    "the tooltip says that in a 3D sketch curves split to an intersection with a face, work plane, or surface"
)]
fn tooltip_says_3d_intersection_targets(world: &mut ApplicationWorld) {
    world.expect_text(
        "In a 3D sketch, curves split to an intersection with a face, work plane, or surface.",
    );
}

#[then(
    "the illustration shows a red curve crossing wireframe geometry at a highlighted split point"
)]
fn tooltip_illustration_shows_red_curve_and_split_point(world: &mut ApplicationWorld) {
    let tooltip_list =
        diagnostics::tooltip_draw_list().expect("expected active Split ribbon tooltip draw list");
    let bounds = diagnostics::draw_list_window_bounds(tooltip_list)
        .expect("expected active Split ribbon tooltip bounds");
    let min_px = diagnostics::pointer_pixels([bounds[0], bounds[1]]);
    let max_px = diagnostics::pointer_pixels([bounds[2], bounds[3]]);
    let capture = super::capture_framebuffer(&mut world.app().window.native);
    let width = capture.extent[0] as usize;
    let height = capture.extent[1] as usize;
    let x0 = (min_px[0].max(0) as usize).min(width);
    let y0 = (min_px[1].max(0) as usize).min(height);
    let x1 = (max_px[0].max(0) as usize).min(width);
    let y1 = (max_px[1].max(0) as usize).min(height);
    let mut red_curve_pixels = 0usize;
    let mut yellow_wire_or_highlight_pixels = 0usize;
    let mut slate_wireframe_pixels = 0usize;
    for y in y0..y1 {
        for x in x0..x1 {
            let idx = (y * width + x) * 4;
            let r = capture.rgba[idx];
            let g = capture.rgba[idx + 1];
            let b = capture.rgba[idx + 2];
            if r > 180 && g < 85 && b < 85 {
                red_curve_pixels += 1;
            }
            if r > 180 && g > 145 && b < 90 {
                yellow_wire_or_highlight_pixels += 1;
            }
            if (35..=95).contains(&r) && (50..=115).contains(&g) && (70..=140).contains(&b) {
                slate_wireframe_pixels += 1;
            }
        }
    }
    assert!(
        red_curve_pixels > 20,
        "expected red curve pixels in Split tooltip illustration, found {red_curve_pixels}"
    );
    assert!(
        yellow_wire_or_highlight_pixels > 20,
        "expected yellow wireframe/split-point highlight pixels in Split tooltip illustration, found {yellow_wire_or_highlight_pixels}"
    );
    assert!(
        slate_wireframe_pixels > 20,
        "expected slate wireframe geometry pixels in Split tooltip illustration, found {slate_wireframe_pixels}"
    );
}

#[then(expr = "the tooltip footer says {string}")]
fn tooltip_footer_says(world: &mut ApplicationWorld, footer: String) {
    if world
        .state()
        .assembly_joint
        .is_some_and(|s| s.tooltip_hovered)
    {
        assert_eq!(oblikovati_gui::JOINT_TOOLTIP_FOOTER, footer);
        return;
    }
    world.expect_text(&footer);
}
