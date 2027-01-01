// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::runtime::tests::part_panel_picks_tests::{change, runtime_over_box};
use crate::runtime::tests::{decode_png_rgba_bytes, model_pictures_tests::viewport_options};
use oblikovati_command_core::PanelValue;
use oblikovati_viewport::ViewportRuntime;

const FILE: &str = "/pictures/box.png";

#[test]
fn the_file_has_a_clear_background_and_an_opaque_model() {
    let _lease = crate::test_context::acquire();
    let mut rt = runtime_over_box();
    rt.start_command(COMMAND).unwrap();
    change(&mut rt, FILE_NAME, PanelValue::Text("/pictures/box".into()));
    change(&mut rt, BACKGROUND, PanelValue::Choice(TRANSPARENT.into()));
    assert!(rt.commit_file_panel() && rt.file_panel_is_open());
    assert!(
        rt.status_message()
            .contains("expected a window with a renderer")
    );
    rt.frame.takes_pictures = true;
    assert!(rt.commit_file_panel() && !rt.file_panel_is_open());
    let renderer = ViewportRuntime::new(viewport_options()).unwrap();
    rt.write_window_images(&renderer);
    assert_eq!(rt.status_message(), format!("Exported {FILE}"));
    let bytes = rt.workspace.files_mut().get(FILE).unwrap();
    let (width, height, rgba) = decode_png_rgba_bytes(&bytes);
    let alpha = |x: u32, y: u32| rgba[((y * width + x) * 4 + 3) as usize];
    assert_eq!(alpha(1, 1), 0, "the corner is background");
    let opaque = rgba
        .iter()
        .skip(3)
        .step_by(4)
        .filter(|it| **it == 255)
        .count();
    // The box is small in this view, and its sides have no clear pixel.
    let least = (width * height / 1000) as usize;
    assert!(opaque > least, "{opaque} opaque pixels, expected {least}");
}

#[test]
fn only_png_files_are_written() {
    let mut panel = panel();
    panel.sections[0].controls[0] = text_field(FILE_NAME, "/pictures/box.jpg".into(), true);
    let refused = wanted_image(&panel).unwrap_err();
    assert!(refused.contains("expected a PNG file"), "{refused}");
}
