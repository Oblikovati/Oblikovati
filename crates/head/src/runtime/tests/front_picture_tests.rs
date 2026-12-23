// SPDX-License-Identifier: GPL-2.0-only
//! The picture of the front document reaches the next save (#4308).

use super::*;
use oblikovati_gui::{GuiPreviewImage, GuiShellAction};
use std::sync::Arc;

fn keep(document: u64) -> GuiShellAction {
    let picture = GuiPreviewImage {
        extent: [2, 1],
        rgb: Arc::new(vec![[1, 2, 3], [4, 5, 6]]),
    };
    GuiShellAction::KeepDocumentPicture {
        document,
        picture: Some(picture),
    }
}

#[test]
fn the_window_keeps_the_picture_of_an_open_document() {
    let _gui = super::lock_gui_runtime();
    let files = MemoryDocumentFiles::default();
    let mut desktop = DesktopRuntime::new(files, "0.171.0").expect("runtime");
    desktop.run_action(&GuiShellAction::NewPart).unwrap();
    let document = desktop.active_document_number().expect("a new part");
    assert_eq!(desktop.run_action(&keep(document)), Ok(()));
    let refused = desktop.run_action(&keep(document + 50)).unwrap_err();
    assert!(refused.contains(&(document + 50).to_string()), "{refused}");
}

#[cfg(target_os = "linux")]
#[test]
fn only_a_press_or_a_close_can_replace_the_front_document() {
    use crate::runtime::native_loop::previews::can_replace_front;
    use oblikovati_viewport::ViewportEvent;
    assert!(can_replace_front(&ViewportEvent::CloseRequested));
    assert!(!can_replace_front(&ViewportEvent::Focus(true)));
    assert!(!can_replace_front(&ViewportEvent::Expose));
}
