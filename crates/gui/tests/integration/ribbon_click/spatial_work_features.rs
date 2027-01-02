// SPDX-License-Identifier: GPL-2.0-only
//! The Work Features panel of the 3D Sketch tab, which the command search names (#4430).
use super::*;
use oblikovati_foundation::DocumentSketchId;

/// The width of the ribbon in a usual window.
const USUAL: u32 = 1440;

fn spatial_ribbon(width: u32) -> (GuiFrameEngine, GuiFrameRequest) {
    let mut engine = GuiFrameEngine::new().unwrap();
    let mut request = ribbon_request();
    request.extent = [width, 900];
    enter_part(&mut request);
    request.commands.active_spatial_sketch = Some(DocumentSketchId(1));
    settle_ribbon(&mut engine, &mut request);
    (engine, request)
}

fn drawn_texts(engine: &mut GuiFrameEngine, request: &mut GuiFrameRequest) -> Vec<String> {
    settle_ribbon(engine, request);
    let frame = drawn_text::rendered_frame();
    frame.runs.into_iter().map(|run| run.text).collect()
}

/// The Draw panel has a Point too, and each of the two buttons must get its own click.
#[test]
fn the_work_features_of_an_open_3d_sketch_dispatch_their_commands() {
    let (mut engine, mut request) = spatial_ribbon(2600);
    for (caption, command) in [
        ("Axis", "Work.Axis"),
        ("Point", "Work.Point"),
        ("UCS", "Work.UCS"),
    ] {
        let action = GuiShellAction::Command(command);
        expect_caption(&mut engine, &mut request, caption, false, action);
    }
}

/// A long caption widened each button, thus the row lost all of its commands.
#[test]
fn a_usual_window_keeps_the_drawing_commands_beside_the_work_features() {
    let (mut engine, mut request) = spatial_ribbon(USUAL);
    let texts = drawn_texts(&mut engine, &mut request);
    let has = |wanted: &str| texts.iter().any(|text| text.starts_with(wanted));
    assert!(
        has("Line") && has("Work"),
        "expected Line and Work Features in {texts:?}"
    );
}

#[test]
fn each_panel_of_a_narrow_3d_sketch_row_is_inside_the_window() {
    for width in [900, 1024, 1280, USUAL] {
        let (mut engine, mut request) = spatial_ribbon(width);
        let finish = ribbon_caption(&mut engine, &mut request, "Finish 3D Sketch", false);
        assert!(
            finish[0] < width as f32,
            "{width}: Finish 3D Sketch at {finish:?}"
        );
    }
}
