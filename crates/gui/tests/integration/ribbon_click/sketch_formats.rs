// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use GuiShellAction::{PlaceSketchTool as Place, ToggleSketchFormat as Toggle};
use GuiSketchTool as Tool;
use oblikovati_gui::declarative::view_models::sketch::GuiSketchCurveFormat::{
    Centerline, Construction,
};
fn format_ribbon_fixture(scale: f32) -> (GuiFrameEngine, GuiFrameRequest) {
    let (mut engine, mut request) = expanded_sketch_ribbon(scale);
    request.commands.sketch_format_available = true;
    settle_ribbon(&mut engine, &mut request);
    (engine, request)
}
#[test]
fn curve_formats_dispatch_at_both_scales_and_refuse_caller_transactions() {
    for scale in [1., 2.] {
        let (mut engine, mut request) = format_ribbon_fixture(scale);
        for (format, caption) in [(Construction, "Construction"), (Centerline, "Centerline")] {
            let point = ribbon_caption(&mut engine, &mut request, caption, false);
            expect_ribbon(&mut engine, &mut request, point, Toggle(format));
            request.commands.transaction_open = true;
            assert!(click_ribbon(&mut engine, &mut request, point).is_empty());
            request.commands.transaction_open = false;
        }
    }
}
#[test]
fn format_capability_and_construction_point_admission_are_owner_derived() {
    let (mut engine, mut request) = format_ribbon_fixture(1.);
    let construction = ribbon_caption(&mut engine, &mut request, "Construction", false);
    let circle = ribbon_caption(&mut engine, &mut request, "Circle", false);
    let point = ribbon_caption(&mut engine, &mut request, "Point", false);
    request.commands.sketch_format_available = false;
    assert!(click_ribbon(&mut engine, &mut request, construction).is_empty());
    request.commands.sketch_formats.construction = true;
    assert!(click_ribbon(&mut engine, &mut request, point).is_empty());
    expect_ribbon(&mut engine, &mut request, circle, Place(Tool::Circle));
    request.commands.sketch_formats.construction = false;
    request.commands.sketch_formats.centerline = true;
    expect_ribbon(&mut engine, &mut request, point, Place(Tool::Point));
}
#[test]
fn precise_input_opens_its_window_from_the_additional_commands_of_create() {
    let (mut engine, mut request) = format_ribbon_fixture(1.);
    request.commands.active_sketch = Some(oblikovati_foundation::DocumentSketchId(0));
    // The command has one place only: a second button in Format was not there in a narrow window.
    assert!(command_menu::widget(&mut engine, &mut request, "Precise Input").is_none());
    let left = GuiPointerButton::Left;
    command_menu::press(&mut engine, &mut request, "More Create commands", left);
    let button = ribbon_caption(&mut engine, &mut request, "Precise Input", false);
    // The window is a part of the GUI, thus the host gets no action.
    assert!(click_ribbon(&mut engine, &mut request, button).is_empty());
    settle_ribbon(&mut engine, &mut request);
    ribbon_caption(&mut engine, &mut request, "Enter Point", false);
}
#[test]
fn the_arrow_of_the_format_panel_shows_the_other_commands() {
    for (caption, command) in [
        ("Show Format", "Sketch.ShowFormat"),
        ("Geometry Format", "Sketch.Format"),
        ("Region Properties", "Sketch.RegionProperties"),
        ("Sketch Doctor", "Sketch.Doctor"),
    ] {
        let (mut engine, mut request) = format_ribbon_fixture(1.);
        request.commands.active_sketch = Some(oblikovati_foundation::DocumentSketchId(0));
        open_collapsed_panel(&mut engine, &mut request, "Format");
        let command = GuiShellAction::Command(command);
        expect_caption(&mut engine, &mut request, caption, false, command);
    }
}
fn format_button_colors(
    engine: &mut GuiFrameEngine,
    request: &mut GuiFrameRequest,
    caption: &str,
) -> Vec<[u8; 4]> {
    request.events = vec![GuiInputEvent::PointerMoved([1300., 800.])];
    engine.frame(request).unwrap();
    let [x, y] = ribbon_caption(engine, request, caption, false);
    engine
        .frame(request)
        .unwrap()
        .draws
        .batches
        .iter()
        .flat_map(|batch| &batch.vertices)
        .filter(|vertex| {
            (vertex.position[0] - x).abs() <= 54. && (vertex.position[1] - y).abs() <= 10.
        })
        .map(|vertex| vertex.srgb)
        .collect()
}
#[test]
fn an_armed_format_changes_only_its_button_color_and_style_is_restored() {
    let (mut engine, mut request) = format_ribbon_fixture(1.);
    let original = format_button_colors(&mut engine, &mut request, "Construction");
    let other = format_button_colors(&mut engine, &mut request, "Centerline");
    request.commands.sketch_formats.construction = true;
    assert_ne!(
        format_button_colors(&mut engine, &mut request, "Construction"),
        original
    );
    assert_eq!(
        format_button_colors(&mut engine, &mut request, "Centerline"),
        other
    );
    request.commands.sketch_formats.construction = false;
    assert_eq!(
        format_button_colors(&mut engine, &mut request, "Construction"),
        original
    );
}
