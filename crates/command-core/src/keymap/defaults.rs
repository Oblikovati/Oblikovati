// SPDX-License-Identifier: GPL-2.0-only
//! Curated desktop default keymap actions, chords, and authoring contexts.
use super::{KeymapAction, KeymapContext};

pub(super) fn desktop_default_actions() -> Vec<KeymapAction> {
    let sketch_commands: &[(&str, &str, &str)] = &[
        ("sketch-line", "Line", "Shift+L"),
        ("sketch-midpoint-line", "Midpoint Line", ""),
        ("sketch-rectangle", "Rectangle", ""),
        ("sketch-circle", "Circle", "Shift+C"),
        ("sketch-point", "Point", ""),
        ("sketch-center-arc", "Center Point Arc", ""),
        ("sketch-ellipse", "Ellipse", ""),
        ("sketch-center-rectangle", "Center Rectangle", ""),
        ("sketch-three-point-rectangle", "Three Point Rectangle", ""),
        (
            "sketch-three-point-center-rectangle",
            "Three Point Center Rectangle",
            "",
        ),
        ("sketch-three-point-circle", "Three Point Circle", ""),
        ("sketch-three-point-arc", "Three Point Arc", "Shift+A"),
        ("sketch-polygon", "Polygon", ""),
        ("sketch-slot-center-to-center", "Slot", ""),
        ("sketch-spline-interpolation", "Spline", ""),
        ("sketch-fillet", "Fillet", ""),
        ("sketch-chamfer", "Chamfer", ""),
        ("sketch-text", "Text", ""),
        ("sketch-offset", "Offset", ""),
        ("sketch-split", "Split", ""),
        ("sketch-project-geometry", "Project Geometry", ""),
        ("constraint-horizontal", "Horizontal", "Shift+-"),
        ("constraint-vertical", "Vertical", ""),
        ("constraint-coincident", "Coincident", ""),
        ("constraint-fix", "Fix", ""),
        ("constraint-parallel", "Parallel", ""),
        ("constraint-perpendicular", "Perpendicular", ""),
        ("constraint-collinear", "Collinear", ""),
        ("constraint-equal", "Equal", ""),
        ("constraint-concentric", "Concentric", ""),
        ("constraint-tangent", "Tangent", ""),
        ("dimension", "Dimension", "Shift+D"),
    ];
    let builtins: &[(&str, &str, &str, &[&str], KeymapContext)] = &[
        (
            "Create.Extrude",
            "Extrude",
            "Shift+E",
            &[],
            KeymapContext::Part,
        ),
        (
            "Create.Revolve",
            "Revolve",
            "Shift+R",
            &[],
            KeymapContext::Part,
        ),
        ("Modify.Hole", "Hole", "Shift+H", &[], KeymapContext::Part),
        (
            "Modify.Fillet",
            "Fillet",
            "Shift+F",
            &[],
            KeymapContext::Part,
        ),
        (
            "Assemble.FreeMove",
            "Free Move",
            "Shift+V",
            &[],
            KeymapContext::Assembly,
        ),
        ("edit.undo", "Undo", "Ctrl+Z", &[], KeymapContext::Global),
        (
            "edit.redo",
            "Redo",
            "Ctrl+Y",
            &["Ctrl+Shift+Z"],
            KeymapContext::Global,
        ),
        ("file.save", "Save", "Ctrl+S", &[], KeymapContext::Global),
        (
            "GetStarted.NewPart",
            "New Part",
            "Ctrl+N",
            &[],
            KeymapContext::Global,
        ),
        ("View.Close", "Close", "Ctrl+W", &[], KeymapContext::Global),
        (
            "View.CommandWindow",
            "Command Bar",
            "Ctrl+9",
            &[],
            KeymapContext::Global,
        ),
        (
            "Help.CommandManual",
            "Help",
            "F1",
            &[],
            KeymapContext::Global,
        ),
        (
            "tool.cancel",
            "Cancel",
            "Escape",
            &[],
            KeymapContext::Global,
        ),
        (
            "Sketch.ShowConstraints",
            "Show Constraints",
            "F8",
            &[],
            KeymapContext::Sketch2D,
        ),
        ("view.pan", "Pan", "F2", &[], KeymapContext::Global),
        ("view.zoom", "Zoom", "F3", &[], KeymapContext::Global),
        ("view.orbit", "Orbit", "F4", &[], KeymapContext::Global),
        (
            "view.previous",
            "Previous View",
            "F5",
            &[],
            KeymapContext::Global,
        ),
        ("view.home", "Home View", "F6", &[], KeymapContext::Global),
    ];
    sketch_commands
        .iter()
        .map(|&(id, name, default)| {
            KeymapAction::command(id, name, default)
                .expect("curated sketch default chord is ADR-0048 valid")
                .with_context(KeymapContext::Sketch2D)
        })
        .chain(builtins.iter().map(|&(id, name, default, extra, context)| {
            KeymapAction::builtin(id, name, default, extra)
                .expect("curated builtin default chord is ADR-0048 valid")
                .with_context(context)
        }))
        .collect()
}
