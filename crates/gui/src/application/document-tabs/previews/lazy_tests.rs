// SPDX-License-Identifier: GPL-2.0-only
//! Lazy preview capture policy tests for interactive frames, hover, and tab switches (#4032).
use super::*;

fn sample_rgba() -> Vec<u8> {
    vec![
        120, 40, 200, 255, 120, 40, 200, 255, 40, 180, 90, 255, 40, 180, 90, 255,
    ]
}

#[test]
fn pointer_interactive_frames_skip_immediate_capture_until_hover_or_front_change() {
    let mut context = crate::test_context::create();
    context.set_ini_filename(None);
    context.io_mut().display_size = [800., 600.];
    context.fonts().build_rgba32_texture();
    let ui = context.frame();
    let mut previews = TabPreviews {
        showing: Some((PreviewKey::Window(1), [[0., 0.], [2., 2.]])),
        showing_document: Some(1),
        ..Default::default()
    };
    // Initial uncaptured front requires an immediate clean sample.
    assert!(previews.needs_immediate_capture(None));
    previews.note_frame_at([2, 2], &sample_rgba(), Some([1, 1, 1, 1]));
    assert!(!previews.needs_immediate_capture(Some([1, 1, 1, 1])));
    assert!(!previews.needs_immediate_capture(None));
    // Subsequent pointer/overlay frames present lazily and mark the front preview stale.
    previews.note_presented_without_preview(Some([1, 1, 1, 2]));
    assert!(!previews.needs_immediate_capture(Some([1, 1, 1, 2])));
    assert!(previews.needs_frame_pixels_at(Some([1, 1, 1, 2])));
    // Hovering a tab defers the popup for one frame so the stale front refreshes cleanly.
    let tab = HoveredTab {
        key: PreviewKey::Window(1),
        bounds: [[50., 300.], [150., 325.]],
        labels: vec!["Part1".into()],
    };
    previews.panel(ui, Some(&tab), Some(PreviewKey::Window(1)));
    assert!(previews.needs_frame());
    assert!(!previews.preview_visible);
    assert!(previews.needs_immediate_capture(Some([1, 1, 1, 2])));
    previews.note_frame_at([2, 2], &sample_rgba(), Some([1, 1, 1, 3]));
    assert!(!previews.front_preview_stale);
    previews.synchronize(&crate::GuiCommandState {
        documents: vec![oblikovati_api::wire::DocumentInfo {
            id: 1,
            visible: true,
            ..Default::default()
        }],
        ..Default::default()
    });
    previews.panel(ui, Some(&tab), Some(PreviewKey::Window(1)));
    assert!(!previews.needs_frame());
    assert!(previews.preview_visible);
    // While the hover preview is visible, lazy presents must not mark the front stale.
    previews.note_presented_without_preview(Some([1, 1, 1, 4]));
    assert!(!previews.front_preview_stale);
}

#[test]
fn front_changes_for_detects_document_window_and_home_switches() {
    let previews = TabPreviews {
        showing: Some((PreviewKey::Window(1), [[0., 0.], [2., 2.]])),
        showing_document: Some(1),
        ..Default::default()
    };
    let same = crate::GuiCommandState {
        document: Some(1),
        ..Default::default()
    };
    assert!(!previews.front_changes_for(&same, false));
    assert!(previews.front_changes_for(&same, true));
    let other_document = crate::GuiCommandState {
        document: Some(2),
        ..Default::default()
    };
    assert!(previews.front_changes_for(&other_document, false));
    let other_window = crate::GuiCommandState {
        document: Some(1),
        active_window: Some(90),
        ..Default::default()
    };
    assert!(previews.front_changes_for(&other_window, false));
}
