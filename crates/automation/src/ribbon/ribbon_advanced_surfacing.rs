// SPDX-License-Identifier: GPL-2.0-only
//! Advanced Surfaces ribbon tab & P0 command catalog matching `ribbon-map.json` (M49, #4248).

use oblikovati_api::wire::{RibbonPanelInfo, RibbonTabInfo};

use super::{compact, large, panel, tab as make_tab, unavailable_compact_panel, unavailable_large};

/// Build the Part-document `Advanced Surfaces` ribbon tab per `RIBBON-DESIGN.md` (#4248).
pub(super) fn tab() -> RibbonTabInfo {
    make_tab(
        "Advanced Surfaces",
        vec![
            select_panel(),
            unavailable_compact_panel("Curve", &["CV Curve", "Blend Curve", "Curve on Surface"]),
            unavailable_compact_panel("Curve Edit", &["Rebuild", "Fit Curve", "Fillet"]),
            unavailable_compact_panel("Surface", &["Skin", "Rail", "Square", "Set Planar"]),
            unavailable_compact_panel(
                "Blend & Fillet",
                &["Freeform Blend", "Class-A Fillet", "Corner Blend"],
            ),
            unavailable_compact_panel("Surface Edit", &["Trim", "Untrim", "Align", "Rebuild"]),
            unavailable_compact_panel("Shell", &["Union", "Stitch", "Unstitch"]),
            transform_panel(),
            unavailable_compact_panel("Deform", &["Soft Modify", "CV Proportional"]),
            unavailable_compact_panel("Symmetry", &["Symmetric Modeling", "Symmetry Plane"]),
            unavailable_compact_panel("Subdivision", &["Primitives", "Crease", "To Surface"]),
            unavailable_compact_panel("Mesh", &["Repair", "Fit Scan", "NURBS to Mesh"]),
            construction_panel(),
            unavailable_compact_panel("Evaluate", &["Continuity", "Deviation Map", "Check Model"]),
        ],
    )
}

fn select_panel() -> RibbonPanelInfo {
    panel(
        "Select",
        vec![
            large("Surfacing.PickObject", "Select", "pick-object"),
            compact("Surfacing.PickCurve", "Curve", "pick-curve"),
            compact("Surfacing.PickSurface", "Surface", "pick-surface"),
            compact("Surfacing.PickCv", "CV", "pick-cv"),
            compact("Surfacing.PickHull", "Hull", "pick-hull"),
            compact("Surfacing.PickTrimEdge", "Trim Edge", "pick-edge"),
            compact(
                "Surfacing.PickConstruction",
                "Construction",
                "pick-construction",
            ),
            compact("Surfacing.PickAll", "All", "pick-all"),
            compact("Surfacing.PickNothing", "None", "pick-nothing"),
        ],
    )
}

fn transform_panel() -> RibbonPanelInfo {
    panel(
        "Transform",
        vec![
            unavailable_large(
                "Surfacing.UniversalTransform",
                "Universal",
                "universal-transform",
            ),
            compact("Surfacing.SetPivot", "Set Pivot", "set-pivot"),
            compact("Surfacing.CenterPivot", "Center Pivot", "center-pivot"),
            compact("Surfacing.SetLocalAxes", "Local Axes", "set-local-axes"),
        ],
    )
}

fn construction_panel() -> RibbonPanelInfo {
    panel(
        "Construction",
        vec![
            large("Surfacing.ConstructionPlane", "Plane", "construction-plane"),
            compact("Surfacing.ConstructionPoint", "Point", "construction-point"),
            compact(
                "Surfacing.ConstructionVector",
                "Vector",
                "construction-vector",
            ),
            compact(
                "Surfacing.SetConstructionPlane",
                "Set Plane",
                "set-construction-plane",
            ),
            compact(
                "Surfacing.ToggleConstructionPlane",
                "Toggle Plane",
                "toggle-construction-plane",
            ),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn advanced_surfaces_tab_matches_fourteen_panel_ribbon_design() {
        let info = tab();
        assert_eq!(info.name, "Advanced Surfaces");
        let panels = info.panels.unwrap();
        let names: Vec<&str> = panels.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "Select",
                "Curve",
                "Curve Edit",
                "Surface",
                "Blend & Fillet",
                "Surface Edit",
                "Shell",
                "Transform",
                "Deform",
                "Symmetry",
                "Subdivision",
                "Mesh",
                "Construction",
                "Evaluate",
            ]
        );
        let select_ids: Vec<&str> = panels[0]
            .controls
            .as_ref()
            .unwrap()
            .iter()
            .map(|c| c.command_id.as_str())
            .collect();
        assert!(select_ids.contains(&"Surfacing.PickCv"));
        assert!(select_ids.contains(&"Surfacing.PickHull"));
        assert!(select_ids.contains(&"Surfacing.PickTrimEdge"));
        assert!(select_ids.contains(&"Surfacing.PickConstruction"));
    }
}
