// SPDX-License-Identifier: GPL-2.0-only
//! Line-type file browser and BORDER-loading helpers for `features/sketch/geometry-format`.
use super::super::super::{ApplicationWorld, diagnostics, scenario_root};
use super::{
    BROWSE_LT_WIN, LOAD_LT_WIN, SELECT_LT_WIN, choose_format_line_type, click_window_button,
    synthetic_click,
};
use oblikovati_viewport::ViewportPhysicalKey;
use std::path::{Path, PathBuf};

pub(in super::super) fn browse_and_open_lin(world: &mut ApplicationWorld, relative: &str) {
    let path = scenario_root().join(relative);
    assert!(path.is_file(), "expected candidate .lin file at {path:?}");
    click_window_button(world, LOAD_LT_WIN, "Browse");
    assert!(
        diagnostics::window_geometry(BROWSE_LT_WIN).is_some(),
        "expected browse dialog to open"
    );
    navigate_browse_to_dir(world, path.parent().expect("lin parent dir"));
    let name = path.file_name().and_then(|n| n.to_str()).expect("lin name");
    let row = diagnostics::pointer_pixels(world.run_in_window(BROWSE_LT_WIN, name).center());
    synthetic_click(world, row);
    click_window_button(world, BROWSE_LT_WIN, "Open");
    assert!(
        diagnostics::window_geometry(BROWSE_LT_WIN).is_none(),
        "expected browse dialog to close after Open"
    );
}

pub(in super::super) fn navigate_browse_to_dir(world: &mut ApplicationWorld, dir: &Path) {
    let go_run = world.run_in_window(BROWSE_LT_WIN, "Go");
    let input_px = diagnostics::pointer_pixels([go_run.minimum[0] - 80., go_run.center()[1]]);
    synthetic_click(world, input_px);
    world.key(ViewportPhysicalKey::A, true);
    world.type_text(&dir.to_string_lossy());
    world.key(ViewportPhysicalKey::Enter, false);
    world.pump(Vec::new());
}

pub(in super::super) fn copy_browser_environment(world: &mut ApplicationWorld) -> PathBuf {
    let src = scenario_root().join("fixtures/cad/geometry-format/browser-environment");
    let dst = world.scratch_folder().join("browser-environment");
    let _ = std::fs::create_dir_all(&dst);
    for entry in std::fs::read_dir(&src)
        .expect("read browser-environment")
        .flatten()
    {
        let from = entry.path();
        if from.is_file() {
            let to = dst.join(entry.file_name());
            std::fs::copy(&from, &to).expect("copy lin fixture");
        }
    }
    dst
}

pub(in super::super) fn load_and_apply_border(world: &mut ApplicationWorld) {
    choose_format_line_type(world, "Other");
    assert!(diagnostics::window_geometry(SELECT_LT_WIN).is_some());
    click_window_button(world, SELECT_LT_WIN, "Load");
    assert!(diagnostics::window_geometry(LOAD_LT_WIN).is_some());
    browse_and_open_lin(world, "fixtures/cad/geometry-format/scenario-lines.lin");
    let row = diagnostics::pointer_pixels(world.run_in_window(LOAD_LT_WIN, "BORDER").center());
    synthetic_click(world, row);
    click_window_button(world, LOAD_LT_WIN, "OK");
    assert!(diagnostics::window_geometry(LOAD_LT_WIN).is_none());
    click_window_button(world, SELECT_LT_WIN, "OK");
    assert!(diagnostics::window_geometry(SELECT_LT_WIN).is_none());
}
