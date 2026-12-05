// SPDX-License-Identifier: GPL-2.0-only
use super::*;
use crate::GuiSurfacingToolKind;

#[test]
fn surfacing_ribbon_panels_have_unique_key_tips_and_canonical_seven_panel_order() {
    let labels: Vec<&str> = SurfacingRibbonPanel::ALL
        .iter()
        .map(|panel| panel.label())
        .collect();
    assert_eq!(
        labels,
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
    let tips: Vec<&str> = SurfacingRibbonPanel::ALL
        .iter()
        .map(|panel| panel.key_tip())
        .collect();
    assert_eq!(tips, ["CV", "CR", "BF", "MD", "SR", "SL", "WS"]);
    let unique: std::collections::BTreeSet<&str> = tips.into_iter().collect();
    assert_eq!(unique.len(), 7);
}

#[test]
fn consolidated_seven_surface_panels_wire_all_live_commands_without_promote_plane() {
    let state = GuiCommandState {
        document: Some(1),
        document_type: Some(oblikovati_api::types::DOCUMENT_PART),
        ..Default::default()
    };

    let curves = curves_panel_entries();
    let curve_labels: Vec<&str> = curves.iter().map(|(label, _, _)| *label).collect();
    assert_eq!(
        curve_labels,
        [
            "CV Curve",
            "Edit-Point Curve",
            "Blend Curve",
            "Keypoint Line/Arc/Circle",
            "Curve Fillet",
            "Reverse",
            "Rebuild Curve",
            "Fair Curve",
            "Planarize",
            "Project COS",
            "Offset Curve",
        ]
    );
    for (_, _, action) in &curves {
        assert!(action.enabled(&state));
    }

    let create = create_panel_entries();
    let create_labels: Vec<&str> = create.iter().map(|(label, _, _)| *label).collect();
    assert_eq!(
        create_labels,
        [
            "Skin", "Rail", "Square", "Revolve", "Plane", "Cylinder", "Sphere", "Cone", "Torus",
            "Cube", "SubD",
        ]
    );
    for (_, _, action) in &create {
        assert!(action.enabled(&state));
    }
    let primitive_kinds: Vec<_> = create
        .iter()
        .filter_map(|(_, _, action)| match action {
            GuiShellAction::AdvancedSurfacing(
                GuiAdvancedSurfacingAction::CreateSurfacePrimitiveKind(kind),
            ) => Some(*kind),
            _ => None,
        })
        .collect();
    assert_eq!(primitive_kinds, crate::GuiSurfacePrimitiveKind::ALL);

    let blend_fillet = blend_fillet_panel_entries();
    assert_eq!(blend_fillet.len(), 1);
    assert_eq!(blend_fillet[0].0, "Round / Fillet");
    assert_eq!(blend_fillet[0].1, Some(GuiSurfacingToolKind::SurfaceFillet));
    assert!(blend_fillet[0].2.enabled(&state));

    let modify = modify_panel_entries();
    let modify_labels: Vec<&str> = modify.iter().map(|(label, _, _)| *label).collect();
    assert_eq!(
        modify_labels,
        ["Trim", "Untrim", "Extend", "Align", "Rebuild", "Fair"]
    );
    for (_, _, action) in &modify {
        assert!(action.enabled(&state));
    }

    let sculpt = sculpt_refine_panel_entries();
    let sculpt_labels: Vec<&str> = sculpt.iter().map(|(label, _, _)| *label).collect();
    assert_eq!(
        sculpt_labels,
        [
            "Edit CVs",
            "Lattice FFD",
            "Bend",
            "Twist",
            "Taper",
            "Stretch",
            "NURBS to Mesh",
            "Mesh Smooth",
            "Mesh Reduce",
            "Hole Fill",
            "Mesh Offset",
            "Fit NURBS from Mesh",
            "Center Pivot",
            "Set Pivot",
            "Local Axes",
        ]
    );
    assert_eq!(sculpt[0].1, Some(GuiSurfacingToolKind::EditCvs));
    for (_, _, action) in &sculpt {
        assert!(action.enabled(&state));
    }

    let solidify = solidify_panel_entries();
    let solidify_labels: Vec<&str> = solidify.iter().map(|(label, _, _)| *label).collect();
    assert_eq!(
        solidify_labels,
        ["Stitch", "Thicken / Offset", "Sculpt", "Boundary Patch"]
    );

    let work_sym = work_symmetry_panel_entries();
    let ws_labels: Vec<&str> = work_sym.iter().map(|(label, _, _)| *label).collect();
    assert_eq!(
        ws_labels,
        [
            "Work Plane",
            "View Plane",
            "Slice Plane",
            "3-Point Plane",
            "Geom Plane",
            "Work Point",
            "Work Axis",
            "Toggle Plane",
            "Symmetric Modeling",
            "Symmetry Plane",
            "Align to C-Plane",
            "Suspend",
            "Realize Mirror",
        ]
    );
    assert!(
        !ws_labels.contains(&"Promote Plane"),
        "Promote Plane must be removed from Work & Symmetry"
    );
    for (_, _, action) in &work_sym {
        assert!(action.enabled(&state));
    }
}
