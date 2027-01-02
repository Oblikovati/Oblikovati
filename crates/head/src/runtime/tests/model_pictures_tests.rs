// SPDX-License-Identifier: GPL-2.0-only
//! The Save As window gets a picture of the model without the controls (#4422).

use super::*;
use crate::runtime::shell_actions::pictures::ModelPicture;
use oblikovati_gui::{GuiPreviewImage, GuiShellAction};
use oblikovati_viewport::{ViewportOptions, ViewportRuntime};

type Runtime = DesktopRuntime<MemoryDocumentFiles>;

/// Homebrew has no Vulkan validation layer for macOS, thus only the other systems use it.
pub(in crate::runtime) fn viewport_options() -> ViewportOptions {
    ViewportOptions {
        validation: !cfg!(target_os = "macos"),
        ..ViewportOptions::default()
    }
}

fn part() -> (Runtime, u64) {
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").unwrap();
    author_extruded_part(&mut rt, "Pictures", "10 mm");
    rt.sync_display_from_workspace().unwrap();
    let document = rt.active_document_number().unwrap();
    (rt, document)
}

/// The number of pixels that are not the color of the corner, which is background.
fn model_pixels(image: &GuiPreviewImage) -> usize {
    let width = image.extent[0] as usize;
    let rows = image.rgb.chunks(width);
    rows.map(|row| row.iter().filter(|pixel| **pixel != row[0]).count())
        .sum()
}

#[test]
fn the_isometric_picture_shows_the_model_of_the_active_document() {
    let _guard = lock_gui_runtime();
    let (mut rt, document) = part();
    let renderer = ViewportRuntime::new(viewport_options()).unwrap();
    let isometric = ModelPicture::Isometric { document };
    let image = rt.draw_picture(&renderer, isometric).unwrap();
    assert_eq!(image.extent, [256, 144]);
    let shown = model_pixels(&image);
    assert!(shown > 256 * 144 / 10, "{shown} pixels of the model");
    let other = ModelPicture::Isometric {
        document: document + 7,
    };
    let refused = rt.draw_picture(&renderer, other).unwrap_err();
    assert!(
        refused.contains("expected the active document"),
        "{refused}"
    );
    let current = rt.draw_picture(&renderer, ModelPicture::Current).unwrap();
    assert_eq!(current.extent, image.extent);
}

#[test]
fn a_window_with_a_renderer_takes_requests_and_another_host_refuses_them() {
    let _guard = lock_gui_runtime();
    let (mut rt, document) = part();
    assert!(!rt.build_frame_commands().document_pictures_available);
    let isometric = GuiShellAction::CaptureIsometricPreview { document };
    let refused = rt.run_action(&isometric).unwrap_err();
    assert!(refused.contains("renderer"), "{refused}");
    rt.frame.takes_pictures = true;
    assert!(rt.build_frame_commands().document_pictures_available);
    rt.run_action(&isometric).unwrap();
    rt.run_action(&GuiShellAction::CaptureWindowPreview)
        .unwrap();
    let wanted = [ModelPicture::Isometric { document }, ModelPicture::Current];
    assert_eq!(rt.frame.picture_requests, wanted);
}
