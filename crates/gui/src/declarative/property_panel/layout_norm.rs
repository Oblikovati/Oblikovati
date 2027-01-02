// SPDX-License-Identifier: GPL-2.0-only
//! Shared Properties-shell section heading normalization for Part feature panels (#4432).

use oblikovati_command_core::{PanelControlSpec, PanelSection, PropertyPanelSpec};

/// Normalize section headings on Part feature panels so they match the shared Properties shell.
pub(super) fn normalize_spec(spec: &mut PropertyPanelSpec) {
    if spec.has_pages || spec.sections.is_empty() {
        return;
    }
    if let Some(first_title) = shared_first_group(&spec.command_id) {
        spec.sections[0].title = first_title.into();
    }
    if is_extrude_or_revolve(&spec.command_id) {
        ensure_standard_four_groups(spec);
    }
}

/// Preserve user-toggled section collapse states when an updated spec replaces an open panel.
pub(super) fn preserve_collapsed(prev: Option<&PropertyPanelSpec>, next: &mut PropertyPanelSpec) {
    let Some(old) = prev else {
        return;
    };
    if old.command_id != next.command_id {
        return;
    }
    for sec in &mut next.sections {
        if let Some(prev_sec) = old.sections.iter().find(|s| s.id == sec.id) {
            sec.collapsed = prev_sec.collapsed;
        }
    }
}

const SELECTION_SET_COMMANDS: &[&str] =
    &["Modify.Fillet", "Part.Fillet", "Modify.Mark", "Part.Mark"];

const INPUT_GEOMETRY_COMMANDS: &[&str] = &[
    "Create.Unwrap",
    "Part.Unwrap",
    "Modify.Slot",
    "Part.Slot",
    "Modify.Thread",
    "Part.Thread",
    "Modify.Combine",
    "Part.Combine",
    "Modify.ThickenOffset",
    "Part.ThickenOffset",
    "Modify.DeleteFace",
    "Part.DeleteFace",
    "Modify.Finish",
    "Part.Finish",
    "Pattern.Circular",
    "Part.CircularPattern",
    "Pattern.Rectangular",
    "Part.RectangularPattern",
    "Pattern.SketchDriven",
    "Part.SketchDrivenPattern",
];

fn shared_first_group(command_id: &str) -> Option<&'static str> {
    if SELECTION_SET_COMMANDS.contains(&command_id) {
        Some("Selection Sets")
    } else if INPUT_GEOMETRY_COMMANDS.contains(&command_id) {
        Some("Input Geometry")
    } else {
        None
    }
}

fn is_extrude_or_revolve(command_id: &str) -> bool {
    matches!(
        command_id,
        "Create.Extrude" | "Part.Extrude" | "Create.Revolve" | "Part.Revolve"
    )
}

fn ensure_standard_four_groups(spec: &mut PropertyPanelSpec) {
    if !has_section(spec, "Behavior") {
        return;
    }
    if !has_section(spec, "Output") {
        spec.sections.push(PanelSection {
            id: "output".into(),
            title: "Output".into(),
            collapsed: false,
            controls: vec![PanelControlSpec::Note {
                id: "output_note".into(),
                text: "Solid body output".into(),
            }],
        });
    }
    if !has_section(spec, "Advanced Properties") {
        spec.sections.push(advanced_properties_section());
    }
}

fn advanced_properties_section() -> PanelSection {
    PanelSection {
        id: "advanced_properties".into(),
        title: "Advanced Properties".into(),
        collapsed: false,
        controls: vec![PanelControlSpec::Note {
            id: "advanced_note".into(),
            text: "Default feature options".into(),
        }],
    }
}

fn has_section(spec: &PropertyPanelSpec, title: &str) -> bool {
    spec.sections.iter().any(|s| s.title == title)
}
