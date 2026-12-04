// SPDX-License-Identifier: GPL-2.0-only
use super::*;

#[test]
fn surfacing_ribbon_panels_have_unique_key_tips_and_spec_order() {
    let labels: Vec<&str> = SurfacingRibbonPanel::ALL
        .iter()
        .map(|panel| panel.label())
        .collect();
    assert_eq!(
        labels,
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
    let tips: std::collections::BTreeSet<&str> = SurfacingRibbonPanel::ALL
        .iter()
        .map(|panel| panel.key_tip())
        .collect();
    assert_eq!(tips.len(), 14);
}

#[test]
fn surface_blend_edit_subd_shell_symmetry_construction_and_evaluate_panels_wire_live_commands() {
    let state = GuiCommandState {
        document: Some(1),
        document_type: Some(oblikovati_api::types::DOCUMENT_PART),
        ..Default::default()
    };

    let surface = surface_panel_entries();
    let labels: Vec<&str> = surface.iter().map(|(label, _, _)| *label).collect();
    assert_eq!(
        labels,
        [
            "Skin", "Rail", "Square", "Revolve", "Plane", "Cylinder", "Sphere", "Cone", "Torus",
            "Cube",
        ]
    );
    for (_, _, action) in &surface {
        assert!(action.enabled(&state));
    }
    let primitive_kinds: Vec<_> = surface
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
    assert_eq!(blend_fillet[0].1, GuiSurfacingToolKind::SurfaceFillet);
    assert!(blend_fillet[0].2.enabled(&state));

    let surface_edit = surface_edit_panel_entries();
    let edit_labels: Vec<&str> = surface_edit.iter().map(|(label, _, _)| *label).collect();
    assert_eq!(
        edit_labels,
        ["Trim", "Untrim", "Extend", "Align", "Rebuild", "Fair"]
    );
    for (_, _, action) in &surface_edit {
        assert!(action.enabled(&state));
    }

    let subdivision = subdivision_panel_entries();
    assert_eq!(subdivision.len(), 1);
    assert_eq!(subdivision[0].0, "SubD");
    assert_eq!(subdivision[0].1, GuiSurfacingToolKind::SubdSurface);
    assert!(subdivision[0].2.enabled(&state));

    let shell = shell_panel_entries();
    assert_eq!(shell.len(), 1);
    assert_eq!(shell[0].0, "Stitch");

    let construction = construction_panel_entries();
    assert_eq!(construction.len(), 7);
    for (_, action) in &construction {
        assert!(action.enabled(&state));
    }

    let symmetry = symmetry_panel_entries();
    let sym_labels: Vec<&str> = symmetry.iter().map(|(label, _)| *label).collect();
    assert_eq!(
        sym_labels,
        [
            "Symmetric Modeling",
            "Symmetry Plane",
            "Align to C-Plane",
            "Suspend",
            "Create Symmetric",
        ]
    );

    let evaluate = evaluate_panel_entries();
    let eval_labels: Vec<&str> = evaluate.iter().map(|(label, _)| *label).collect();
    assert_eq!(eval_labels, ["Isoparms", "CVs", "Hulls", "Control Panel"]);
}

#[test]
fn curve_curve_edit_deform_and_mesh_panels_wire_live_commands() {
    let state = GuiCommandState {
        document: Some(1),
        document_type: Some(oblikovati_api::types::DOCUMENT_PART),
        ..Default::default()
    };

    let curve = curve_panel_entries();
    let curve_labels: Vec<&str> = curve.iter().map(|(label, _, _)| *label).collect();
    assert_eq!(
        curve_labels,
        [
            "CV Curve",
            "Edit-Point Curve",
            "Blend Curve",
            "Keypoint Line/Arc/Circle",
            "Curve Fillet",
        ]
    );
    for (_, _, action) in &curve {
        assert!(action.enabled(&state));
    }

    let curve_edit = curve_edit_panel_entries();
    let curve_edit_labels: Vec<&str> = curve_edit.iter().map(|(label, _, _)| *label).collect();
    assert_eq!(
        curve_edit_labels,
        [
            "Reverse",
            "Rebuild",
            "Fair",
            "Planarize",
            "Project COS",
            "Offset Curve",
        ]
    );
    for (_, _, action) in &curve_edit {
        assert!(action.enabled(&state));
    }

    let deform = deform_panel_entries();
    let deform_labels: Vec<&str> = deform.iter().map(|(label, _, _)| *label).collect();
    assert_eq!(
        deform_labels,
        ["Lattice FFD", "Bend", "Twist", "Taper", "Stretch"]
    );
    for (_, _, action) in &deform {
        assert!(action.enabled(&state));
    }

    let mesh = mesh_panel_entries();
    let mesh_labels: Vec<&str> = mesh.iter().map(|(label, _, _)| *label).collect();
    assert_eq!(
        mesh_labels,
        [
            "NURBS to Mesh",
            "Mesh Smooth",
            "Mesh Reduce",
            "Hole Fill",
            "Mesh Offset",
            "Fit NURBS from Mesh",
        ]
    );
    for (_, _, action) in &mesh {
        assert!(action.enabled(&state));
    }
}
