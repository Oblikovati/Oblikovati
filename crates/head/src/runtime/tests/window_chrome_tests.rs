// SPDX-License-Identifier: GPL-2.0-only
//! The window frame of the application in a browser tab (#4308).

use crate::runtime::DesktopRuntime;
use oblikovati_gui::GuiWindowChrome;
use oblikovati_workspace::MemoryDocumentFiles;

/// The web host calls this method, and only the WASM build compiles that host.
#[test]
fn a_browser_tab_owns_the_frame_of_the_window() {
    let _gui = super::lock_gui_runtime();
    let mut rt = DesktopRuntime::new(MemoryDocumentFiles::default(), "0.171.0").expect("runtime");
    let desktop = rt.build_frame_commands().window_chrome;
    assert_eq!(desktop, GuiWindowChrome::Application);
    rt.set_window_chrome(GuiWindowChrome::Browser);
    let browser = rt.build_frame_commands().window_chrome;
    assert_eq!(browser, GuiWindowChrome::Browser);
}
