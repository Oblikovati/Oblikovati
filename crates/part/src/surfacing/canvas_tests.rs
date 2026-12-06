// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn airbrush_builds_up_with_soft_falloff() {
    let mut canvas = SketchCanvasLayer::new_transparent(64, 64);
    canvas.stamp_soft_dab(32, 32, 12.0, [0.1, 0.1, 0.1], 0.25);
    let a1 = canvas.pixel(32, 32)[3];
    canvas.stamp_soft_dab(32, 32, 12.0, [0.1, 0.1, 0.1], 0.25);
    let a2 = canvas.pixel(32, 32)[3];
    assert!(a2 > a1);
    assert!(canvas.pixel(42, 32)[3] > 0.0 && canvas.pixel(42, 32)[3] < a2);
}

#[test]
fn hard_and_soft_eraser_modify_alpha() {
    let mut canvas = SketchCanvasLayer::new_transparent(64, 64);
    let (w, edge) = canvas.paint_antialiased_brush_stroke(10..=50, 32, 8, [0.2, 0.2, 0.2]);
    assert_eq!((w, edge), (16, 1));
    assert!((canvas.pixel(30, 32)[3] - 1.0).abs() < 1e-6);
    assert!((canvas.pixel(30, 40)[3] - 0.5).abs() < 1e-6);

    canvas.erase_rect(20..=25, 28..=36, 0.35);
    let faded = canvas.pixel(22, 32)[3];
    assert!(faded > 0.5 && faded < 0.7);

    canvas.erase_rect(30..=35, 28..=36, 1.0);
    assert_eq!(canvas.pixel(32, 32), [0.0, 0.0, 0.0, 0.0]);
}

#[test]
fn text_and_transform_reset() {
    let mut canvas = SketchCanvasLayer::new_transparent(32, 32);
    assert!(!canvas.add_text(CanvasTextItem {
        text: "   ".into(),
        position: [5.0, 5.0],
        font: "Sans".into(),
        color_rgba: [0.0, 0.0, 0.0, 1.0],
        style: "Bold".into(),
        editable: true,
    }));
    assert!(canvas.add_text(CanvasTextItem {
        text: "Rev A".into(),
        position: [5.0, 5.0],
        font: "Sans".into(),
        color_rgba: [0.0, 0.0, 0.0, 1.0],
        style: "Bold".into(),
        editable: true,
    }));
    canvas.transform.translate_x = 12.0;
    canvas.transform.rotate_deg = 45.0;
    assert!(!canvas.transform.is_identity(1e-9));
    canvas.reset_transform();
    assert!(canvas.transform.is_identity(1e-9));
}
