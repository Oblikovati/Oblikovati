// SPDX-License-Identifier: GPL-2.0-only
//! Advanced Surfaces ribbon tab & command catalog synchronized 1:1 with the live GUI ribbon
//! (`crates/gui/src/ribbon_advanced_surfacing*.rs`, M49 Sections 5q/5r, #4248).

use oblikovati_api::wire::{RibbonPanelInfo, RibbonTabInfo};

use super::{compact, large, panel, tab as make_tab};

/// Build the Part-document `Advanced Surfaces` ribbon tab synchronized with the GUI ribbon (#4248).
pub(super) fn tab() -> RibbonTabInfo {
    make_tab(
        "Advanced Surfaces",
        vec![
            select_panel(),
            curve_panel(),
            curve_edit_panel(),
            surface_panel(),
            blend_fillet_panel(),
            surface_edit_panel(),
            shell_panel(),
            transform_panel(),
            deform_panel(),
            symmetry_panel(),
            subdivision_panel(),
            mesh_panel(),
            construction_panel(),
            evaluate_panel(),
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
        ],
    )
}

fn curve_panel() -> RibbonPanelInfo {
    panel(
        "Curve",
        vec![
            large("Surfacing.CvCurve", "CV Curve", "cv-curve"),
            compact(
                "Surfacing.EditPointCurve",
                "Edit-Point Curve",
                "edit-point-curve",
            ),
            compact("Surfacing.BlendCurve", "Blend Curve", "blend-curve"),
            compact(
                "Surfacing.KeypointCurve",
                "Keypoint Line/Arc/Circle",
                "keypoint-curve",
            ),
            compact("Surfacing.CurveFillet", "Curve Fillet", "curve-fillet"),
        ],
    )
}

fn curve_edit_panel() -> RibbonPanelInfo {
    panel(
        "Curve Edit",
        vec![
            compact("Surfacing.ReverseCurve", "Reverse", "reverse-curve"),
            compact("Surfacing.RebuildCurve", "Rebuild", "rebuild-curve"),
            compact("Surfacing.FairCurve", "Fair", "fair-curve"),
            compact("Surfacing.PlanarizeCurve", "Planarize", "planarize-curve"),
            compact("Surfacing.ProjectCos", "Project COS", "project-cos"),
            compact("Surfacing.OffsetCurve", "Offset Curve", "offset-curve"),
        ],
    )
}

fn surface_panel() -> RibbonPanelInfo {
    panel(
        "Surface",
        vec![
            large("Surfacing.Skin", "Skin", "skin"),
            compact("Surfacing.Rail", "Rail", "rail"),
            compact("Surfacing.Square", "Square", "square"),
            compact("Surfacing.Revolve", "Revolve", "surface-revolve"),
            compact("Surfacing.PrimitivePlane", "Plane", "primitive-plane"),
            compact(
                "Surfacing.PrimitiveCylinder",
                "Cylinder",
                "primitive-cylinder",
            ),
            compact("Surfacing.PrimitiveSphere", "Sphere", "primitive-sphere"),
            compact("Surfacing.PrimitiveCone", "Cone", "primitive-cone"),
            compact("Surfacing.PrimitiveTorus", "Torus", "primitive-torus"),
            compact("Surfacing.PrimitiveCube", "Cube", "primitive-cube"),
        ],
    )
}

fn blend_fillet_panel() -> RibbonPanelInfo {
    panel(
        "Blend & Fillet",
        vec![large(
            "Surfacing.SurfaceFillet",
            "Round / Fillet",
            "surface-fillet",
        )],
    )
}

fn surface_edit_panel() -> RibbonPanelInfo {
    panel(
        "Surface Edit",
        vec![
            large("Surfacing.TrimSurface", "Trim", "trim-surface"),
            compact("Surfacing.UntrimSurface", "Untrim", "untrim-surface"),
            compact("Surfacing.ExtendSurface", "Extend", "extend-surface"),
            compact("Surfacing.AlignSurface", "Align", "align-surface"),
            compact("Surfacing.RebuildSurface", "Rebuild", "rebuild-surface"),
            compact("Surfacing.FairSurface", "Fair", "fair-surface"),
        ],
    )
}

fn shell_panel() -> RibbonPanelInfo {
    panel("Shell", vec![large("Part.Stitch", "Stitch", "stitch")])
}

fn transform_panel() -> RibbonPanelInfo {
    panel(
        "Transform",
        vec![
            compact("Surfacing.CenterPivot", "Center Pivot", "center-pivot"),
            compact("Surfacing.SetPivot", "Set Pivot", "set-pivot"),
            compact("Surfacing.SetLocalAxes", "Local Axes", "set-local-axes"),
        ],
    )
}

fn deform_panel() -> RibbonPanelInfo {
    panel(
        "Deform",
        vec![
            compact("Surfacing.LatticeFfd", "Lattice FFD", "lattice-ffd"),
            compact("Surfacing.BendDeform", "Bend", "bend-deform"),
            compact("Surfacing.TwistDeform", "Twist", "twist-deform"),
            compact("Surfacing.TaperDeform", "Taper", "taper-deform"),
            compact("Surfacing.StretchDeform", "Stretch", "stretch-deform"),
        ],
    )
}

fn symmetry_panel() -> RibbonPanelInfo {
    panel(
        "Symmetry",
        vec![
            large(
                "Surfacing.SymmetricModeling",
                "Symmetric Modeling",
                "symmetric-modeling",
            ),
            compact(
                "Surfacing.SymmetryPlane",
                "Symmetry Plane",
                "symmetry-plane",
            ),
            compact(
                "Surfacing.AlignSymmetryToCPlane",
                "Align to C-Plane",
                "align-symmetry-cplane",
            ),
            compact(
                "Surfacing.SuspendSymmetry",
                "Suspend",
                "suspend-symmetry",
            ),
            compact(
                "Surfacing.CreateSymmetric",
                "Create Symmetric",
                "create-symmetric",
            ),
        ],
    )
}

fn subdivision_panel() -> RibbonPanelInfo {
    panel(
        "Subdivision",
        vec![large("Surfacing.SubdSurface", "SubD", "subd-surface")],
    )
}

fn mesh_panel() -> RibbonPanelInfo {
    panel(
        "Mesh",
        vec![
            compact("Surfacing.NurbsToMesh", "NURBS to Mesh", "nurbs-to-mesh"),
            compact("Surfacing.MeshSmooth", "Mesh Smooth", "mesh-smooth"),
            compact("Surfacing.MeshReduce", "Mesh Reduce", "mesh-reduce"),
            compact("Surfacing.MeshHoleFill", "Hole Fill", "mesh-hole-fill"),
            compact("Surfacing.MeshOffset", "Mesh Offset", "mesh-offset"),
            compact(
                "Surfacing.FitNurbsFromMesh",
                "Fit NURBS from Mesh",
                "fit-nurbs-from-mesh",
            ),
        ],
    )
}

fn construction_panel() -> RibbonPanelInfo {
    panel(
        "Construction",
        vec![
            large("Surfacing.WorldPlane", "World Plane", "world-plane"),
            compact("Surfacing.ViewPlane", "View Plane", "view-plane"),
            compact("Surfacing.SlicePlane", "Slice Plane", "slice-plane"),
            compact("Surfacing.ThreePointPlane", "3-Point Plane", "three-point-plane"),
            compact("Surfacing.GeomPlane", "Geom Plane", "geom-plane"),
            compact(
                "Surfacing.ConstructionPoint",
                "Construction Point",
                "construction-point",
            ),
            compact(
                "Surfacing.ConstructionVector",
                "Construction Vector",
                "construction-vector",
            ),
            compact(
                "Surfacing.ToggleConstructionPlane",
                "Toggle Plane",
                "toggle-construction-plane",
            ),
            compact(
                "Surfacing.PromoteConstructionPlane",
                "Promote Plane",
                "promote-construction-plane",
            ),
        ],
    )
}

fn evaluate_panel() -> RibbonPanelInfo {
    panel(
        "Evaluate",
        vec![
            compact("Surfacing.Isoparms", "Isoparms", "isoparms"),
            compact("Surfacing.ShowCvs", "CVs", "show-cvs"),
            compact("Surfacing.ShowHulls", "Hulls", "show-hulls"),
            compact(
                "Surfacing.ControlPanel",
                "Control Panel",
                "control-panel",
            ),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn advanced_surfaces_tab_matches_fourteen_panel_ribbon_design_with_zero_unavailable_controls() {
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
        for panel in &panels {
            let controls = panel.controls.as_ref().expect("panel controls");
            assert!(!controls.is_empty(), "panel {} must have controls", panel.name);
            for ctrl in controls {
                assert!(
                    ctrl.enabled,
                    "control '{}' in panel '{}' must be enabled",
                    ctrl.display_name,
                    panel.name
                );
            }
        }
    }
}
