// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn clicked_ribbon_tab_moves_its_underline_with_its_command_body() {
    let mut engine = GuiFrameEngine::new().unwrap();
    let mut request = ribbon_request();
    request.extent = [1920, 900];
    enter_part(&mut request);
    request.commands.color_scheme =
        Some(GuiColorSchemeState::from_registry(&Default::default()).unwrap());
    let model = ribbon_caption(&mut engine, &mut request, "3D Model", false);
    let view = ribbon_caption(&mut engine, &mut request, "View", false);
    let initial = engine.frame(&request).unwrap();
    assert!(underline_at(&initial.draws, model));
    request.events = vec![GuiInputEvent::PointerMoved(view)];
    engine.frame(&request).unwrap();

    for event in [Some(true), Some(false), None, None] {
        request.events = event
            .map(|pressed| GuiInputEvent::PointerButton {
                button: GuiPointerButton::Left,
                pressed,
            })
            .into_iter()
            .collect();
        let frame = engine.frame(&request).unwrap();
        let body = drawn_text::rendered_frame();
        if body
            .runs
            .iter()
            .any(|run| run.text.replace(' ', "").contains("Colourscheme"))
        {
            assert!(underline_at(&frame.draws, view));
            assert!(!underline_at(&frame.draws, model));
            return;
        }
    }
    panic!("View commands did not appear after clicking the tab");
}

/// A new document restores its ribbon tab for some frames; a click in them was lost (#4308).
#[test]
fn a_click_on_a_tab_counts_while_a_new_document_settles() {
    let mut engine = GuiFrameEngine::new().unwrap();
    let mut request = ribbon_request();
    request.extent = [1920, 900];
    enter_part(&mut request);
    let view = ribbon_caption(&mut engine, &mut request, "View", false);
    drop(engine);
    for frames_after_open in 1..5 {
        let shown = view_after_early_click(view, frames_after_open);
        assert!(shown, "click {frames_after_open} frames after the open");
    }
}

fn view_after_early_click(view: [f32; 2], frames_after_open: usize) -> bool {
    let mut engine = GuiFrameEngine::new().unwrap();
    let mut request = ribbon_request();
    request.extent = [1920, 900];
    settle_ribbon(&mut engine, &mut request);
    enter_part(&mut request);
    request.events = vec![GuiInputEvent::PointerMoved(view)];
    for _ in 0..frames_after_open {
        engine.frame(&request).unwrap();
        request.events.clear();
    }
    for pressed in [true, false] {
        request.events = vec![GuiInputEvent::PointerButton {
            button: GuiPointerButton::Left,
            pressed,
        }];
        engine.frame(&request).unwrap();
    }
    settle_ribbon(&mut engine, &mut request);
    let shown = engine.frame(&request).unwrap();
    underline_at(&shown.draws, view)
}

fn underline_at(frame: &GuiFrame, tab: [f32; 2]) -> bool {
    let color = [129, 114, 250, 255];
    let [x, y] = tab;
    frame.batches.iter().any(|batch| {
        batch.vertices.windows(4).any(|quad| {
            if quad.iter().any(|vertex| vertex.srgb != color) {
                return false;
            }
            let bound = |axis, order: fn(&f32, &f32) -> std::cmp::Ordering| {
                quad.iter()
                    .map(|vertex| vertex.position[axis])
                    .min_by(order)
                    .unwrap()
            };
            let left = bound(0, f32::total_cmp);
            let right = bound(0, |a, b| b.total_cmp(a));
            let top = bound(1, f32::total_cmp);
            let bottom = bound(1, |a, b| b.total_cmp(a));
            // Text ink is centered in the 28 px tab strip, above the two-pixel underline.
            (left..right).contains(&x) && (y..y + 14.).contains(&top) && bottom - top == 2.
        })
    })
}

/// A screen reader must know which ribbon tab is in front (#4308).
#[test]
fn the_ribbon_reports_the_tab_in_front() {
    let mut engine = GuiFrameEngine::new().unwrap();
    let mut request = ribbon_request();
    request.extent = [1920, 900];
    enter_part(&mut request);
    settle_ribbon(&mut engine, &mut request);
    let shown = engine.frame(&request).unwrap();
    let in_front = |name: &str| {
        let mut widgets = shown.accessible_widgets.iter();
        let tab = widgets.find(|widget| widget.label == name);
        tab.unwrap_or_else(|| panic!("tab {name:?}: expected it in the window"))
            .checked
    };
    assert_eq!(in_front("3D Model"), Some(true));
    assert_eq!(in_front("View"), Some(false));
}
