// SPDX-License-Identifier: GPL-2.0-only
//! Locations of commands available from the standard ribbon.
use super::Command;
use crate::accessible_controls::AccessibleControls;
use imgui::Ui;

fn ribbon_locations(command: Command) -> &'static [&'static str] {
    match command {
        Command::Sketches => &["Part | View | Visibility", "Assembly | View | Visibility"],
        _ => &[],
    }
}

pub(super) fn show(ui: &Ui, command: Command) {
    if !crate::widget_abi::item_mouse_hovered(ui) {
        return;
    }
    if is_unavailable(command) {
        return show_unavailable(ui, command);
    }
    let locations = ribbon_locations(command);
    if !locations.is_empty() {
        ui.tooltip(|| {
            ui.plain_text(command.label());
            locations.iter().for_each(|loc| ui.plain_text(loc));
        });
    }
}

fn is_unavailable(command: Command) -> bool {
    matches!(
        command,
        Command::Drawing2D | Command::Pdf3D | Command::ExportPdf3D | Command::ZParallel
    )
}

pub(super) fn show_unavailable(ui: &Ui, command: Command) {
    ui.tip_text(format!("{} is unavailable in this build.", command.label()));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sketch_visibility_lists_both_view_ribbons() {
        assert_eq!(
            ribbon_locations(Command::Sketches),
            ["Part | View | Visibility", "Assembly | View | Visibility"]
        );
        assert!(ribbon_locations(Command::Separator).is_empty());
    }
}
