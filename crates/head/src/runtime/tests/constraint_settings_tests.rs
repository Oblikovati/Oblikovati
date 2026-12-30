// SPDX-License-Identifier: GPL-2.0-only
//! The Constraint Settings panel changes the document only with Apply or OK (#4430).

use super::sketch_tool_input_tests::{Runtime, open_sketch};
use oblikovati_api::types::SketchSettings;
use oblikovati_command_core::PanelValue;
use oblikovati_gui::ShellPanelKind;

fn settings(rt: &mut Runtime) -> SketchSettings {
    let read = rt.read_active_sketch_settings().expect("sketch settings");
    read.expect("a part has sketch settings")
}

fn set(rt: &mut Runtime, field: &str, is_on: bool) {
    rt.edit_shell_panel_field(field, PanelValue::Toggle(is_on));
}

#[test]
fn cancel_drops_the_edits_and_apply_keeps_them() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    let before = settings(&mut rt);
    rt.open_shell_panel(ShellPanelKind::ConstraintSettings);
    set(&mut rt, "infer_clear_all", true);
    set(&mut rt, "relax_mode", true);
    rt.cancel_shell_panel();
    assert_eq!(settings(&mut rt), before);
    rt.open_shell_panel(ShellPanelKind::ConstraintSettings);
    set(&mut rt, "infer_clear_all", true);
    set(&mut rt, "create_dimensions", false);
    rt.commit_shell_panel(true);
    let after = settings(&mut rt);
    assert!(after.custom_inference_types, "{}", rt.status_message());
    assert_eq!(after.inference_types.0, 0);
    assert!(!after.enable_relax_mode);
    let options = rt.workspace().sketch_options();
    assert!(!options.create_dimensions_on_value_input);
    assert_eq!(
        rt.active_shell_panel(),
        Some(ShellPanelKind::ConstraintSettings)
    );
}

/// `sketch/constraint-settings` 07: the settings close first, and the options keep their edits.
#[test]
fn the_sketch_page_of_the_options_opens_the_settings_above_it() {
    let _lease = crate::test_context::acquire();
    let mut rt = open_sketch();
    rt.open_shell_panel(ShellPanelKind::ApplicationOptions);
    set(&mut rt, "axes_visible", false);
    set(&mut rt, "constraint_settings", true);
    let open = rt.active_shell_panel();
    assert_eq!(open, Some(ShellPanelKind::ConstraintSettings));
    rt.cancel_shell_panel();
    let open = rt.active_shell_panel();
    assert_eq!(open, Some(ShellPanelKind::ApplicationOptions));
    rt.commit_shell_panel(true);
    assert!(!rt.workspace().sketch_options().axes_visible);
    rt.cancel_shell_panel();
    assert_eq!(rt.active_shell_panel(), None);
}
