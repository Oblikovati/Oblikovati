// SPDX-License-Identifier: GPL-2.0-only
//! Consolidated 7-panel `Surface` ribbon tab & command catalog synchronized 1:1 with the live GUI
//! ribbon (`crates/gui/src/ribbon_advanced_surfacing*.rs`, M49 Unified Surfacing UX, #4248).

use oblikovati_api::wire::{RibbonPanelInfo, RibbonTabInfo};

use super::{compact, large, panel, tab as make_tab};

/// Build the Part-document `Surface` ribbon tab synchronized 1:1 with the GUI ribbon (#4248).
pub(super) fn tab() -> RibbonTabInfo {
    make_tab(
        "Surface",
        vec![
            curves_panel(),
            create_panel(),
            blend_fillet_panel(),
            modify_panel(),
            sculpt_refine_panel(),
            solidify_panel(),
            work_symmetry_panel(),
        ],
    )
}

fn curves_panel() -> RibbonPanelInfo {
    panel(
        "Curves",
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
            compact("Surfacing.ReverseCurve", "Reverse", "reverse-curve"),
            compact(
                "Surfacing.RebuildCurve",
                "Rebuild Curve",
                "rebuild-curve",
            ),
            compact("Surfacing.FairCurve", "Fair Curve", "fair-curve"),
            compact("Surfacing.PlanarizeCurve", "Planarize", "planarize-curve"),
            compact("Surfacing.ProjectCos", "Project COS", "project-cos"),
            compact("Surfacing.OffsetCurve", "Offset Curve", "offset-curve"),
        ],
    )
}

fn create_panel() -> RibbonPanelInfo {
    panel(
        "Create",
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
            compact("Surfacing.SubdSurface", "SubD", "subd-surface"),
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

fn modify_panel() -> RibbonPanelInfo {
    panel(
        "Modify",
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

fn sculpt_refine_panel() -> RibbonPanelInfo {
    panel(
        "Sculpt & Refine",
        vec![
            large("Surfacing.EditCvs", "Edit CVs", "edit-cvs"),
            compact("Surfacing.LatticeFfd", "Lattice FFD", "lattice-ffd"),
            compact("Surfacing.BendDeform", "Bend", "bend-deform"),
            compact("Surfacing.TwistDeform", "Twist", "twist-deform"),
            compact("Surfacing.TaperDeform", "Taper", "taper-deform"),
            compact("Surfacing.StretchDeform", "Stretch", "stretch-deform"),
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
            compact("Surfacing.CenterPivot", "Center Pivot", "center-pivot"),
            compact("Surfacing.SetPivot", "Set Pivot", "set-pivot"),
            compact("Surfacing.SetLocalAxes", "Local Axes", "set-local-axes"),
        ],
    )
}

fn solidify_panel() -> RibbonPanelInfo {
    panel(
        "Solidify",
        vec![
            large("Part.Stitch", "Stitch", "stitch"),
            compact("Part.ThickenOffset", "Thicken / Offset", "thicken-offset"),
            compact("Part.Sculpt", "Sculpt", "sculpt"),
            compact("Part.BoundaryPatch", "Boundary Patch", "boundary-patch"),
        ],
    )
}

fn work_symmetry_panel() -> RibbonPanelInfo {
    panel(
        "Work & Symmetry",
        vec![
            large("Surfacing.WorkPlane", "Work Plane", "work-plane"),
            compact("Surfacing.ViewPlane", "View Plane", "view-plane"),
            compact("Surfacing.SlicePlane", "Slice Plane", "slice-plane"),
            compact(
                "Surfacing.ThreePointPlane",
                "3-Point Plane",
                "three-point-plane",
            ),
            compact("Surfacing.GeomPlane", "Geom Plane", "geom-plane"),
            compact("Surfacing.WorkPoint", "Work Point", "work-point"),
            compact("Surfacing.WorkAxis", "Work Axis", "work-axis"),
            compact(
                "Surfacing.ToggleConstructionPlane",
                "Toggle Plane",
                "toggle-construction-plane",
            ),
            compact(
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
                "Surfacing.RealizeMirror",
                "Realize Mirror",
                "realize-mirror",
            ),
        ],
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn surface_tab_matches_seven_panel_ribbon_design_with_zero_unavailable_controls() {
        let info = tab();
        assert_eq!(info.name, "Surface");
        let panels = info.panels.unwrap();
        let names: Vec<&str> = panels.iter().map(|p| p.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "Curves",
                "Create",
                "Blend & Fillet",
                "Modify",
                "Sculpt & Refine",
                "Solidify",
                "Work & Symmetry",
            ]
        );
        for panel in &panels {
            let controls = panel.controls.as_ref().expect("panel controls");
            assert!(
                !controls.is_empty(),
                "panel {} must have controls",
                panel.name
            );
            for ctrl in controls {
                assert!(
                    ctrl.enabled,
                    "control '{}' in panel '{}' must be enabled",
                    ctrl.display_name, panel.name
                );
                assert_ne!(
                    ctrl.display_name, "Promote Plane",
                    "Promote Plane must be removed from Work & Symmetry"
                );
            }
        }
    }
}
