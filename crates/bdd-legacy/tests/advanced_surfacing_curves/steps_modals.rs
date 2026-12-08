// SPDX-License-Identifier: GPL-2.0-only
//! Shared option-window and tool-palette capture assertions for M49 Step 9A
//! Curves, CV Edit, and Symmetry BDD scenarios (#4249, #4250, #4261).

use super::{ActiveCurveModal, CurvesCvSymmetryWorld};
use cucumber::{gherkin::Step, then};
use oblikovati_gui::{
    CurveFilletOptionsWindow, NewEditPointCurveOptionsWindow, SURFACING_OPTION_BUTTONS,
    SymmetricModelingOptionsWindow, TransformCvOptionsWindow,
};

#[then("it shows these controls with these defaults:")]
fn then_modal_shows_controls_with_defaults(world: &mut CurvesCvSymmetryWorld, step: &Step) {
    let doc = step.docstring().expect("docstring describing controls");
    match world.active_modal.as_ref().expect("active option modal") {
        ActiveCurveModal::NewEditPointCurve(win) => {
            assert!(win.open);
            assert_eq!(
                NewEditPointCurveOptionsWindow::KNOT_SPACINGS,
                ["Chord", "Uniform"]
            );
            assert_eq!(win.knot_spacing, "Chord");
            assert_eq!(
                NewEditPointCurveOptionsWindow::CURVE_DEGREES,
                [1, 2, 3, 5, 7]
            );
            assert_eq!(win.curve_degree, 3);
            assert_eq!(
                NewEditPointCurveOptionsWindow::PIVOT_POSITIONS,
                [
                    "Origin",
                    "Curve Center",
                    "First CV",
                    "Bounding Box Center",
                    "Last CV"
                ]
            );
            assert_eq!(win.pivot_position, "First CV");
            assert!(!win.create_guidelines);
            assert!(!win.show_pick_chooser);
            assert_eq!(
                NewEditPointCurveOptionsWindow::VIEWPORT_BUTTON,
                "Next Curve"
            );
            assert!(doc.contains(NewEditPointCurveOptionsWindow::PROMPT));
        }
        ActiveCurveModal::TransformCv(win) => {
            assert!(win.open);
            assert_eq!(
                TransformCvOptionsWindow::TRANSFORMS,
                [
                    "Move",
                    "Rotate",
                    "Scale",
                    "Non P Scale",
                    "Pivot",
                    "Prop Mod"
                ]
            );
            assert_eq!(win.transform, "Move");
            assert_eq!(
                TransformCvOptionsWindow::MODES,
                ["XYZ", "NUV", "Slide", "Project", "Parallel", "View"]
            );
            assert_eq!(win.mode, "XYZ");
            assert_eq!(
                TransformCvOptionsWindow::PICK_TYPES,
                ["CV", "Edge", "Edge Loop", "Face"]
            );
            assert_eq!(win.pick_type, "CV");
            assert!(!win.lock_x && !win.lock_y && !win.lock_z);
            assert_eq!(win.mouse_sensitivity, 1);
            assert_eq!(
                TransformCvOptionsWindow::SENSITIVITY_PRESETS,
                [1, 5, 10, 50]
            );
            assert!(doc.contains(TransformCvOptionsWindow::PROMPT));
        }
        ActiveCurveModal::MoveCvNormal(win) => {
            assert!(win.open);
            assert!((win.mouse_sensitivity - 0.025).abs() < 1e-9);
            assert!(win.has_slider);
            assert_eq!(win.buttons(), &SURFACING_OPTION_BUTTONS);
            assert!(doc.contains("Actions: OK, Apply and create new, Cancel, Reset"));
            assert!(doc.contains("0.0250"));
        }
        other => panic!("unexpected modal for controls assertion: {other:?}"),
    }
}

#[then("its ribbon entry and dockable Properties panel expose the captured settings:")]
fn then_palette_entry_matches_capture(world: &mut CurvesCvSymmetryWorld, step: &Step) {
    let doc = step
        .docstring()
        .expect("docstring describing observed capture");
    match world.active_modal.as_ref().expect("active option modal") {
        ActiveCurveModal::CurveFillet(win) => {
            assert!(win.open);
            assert_eq!(win.title(), "Curve Fillet Control");
            assert_eq!(win.construction_type, "Radius");
            assert_eq!(win.section_type, "G1 Tangent");
            assert_eq!(win.specify, "Center radius");
            assert!((win.center_radius - 5.0).abs() < 1e-9);
            assert!((win.form_factor - 1.0).abs() < 1e-9);
            assert_eq!(win.fillet_plane, "Automatic");
            assert!(!win.explicit_control);
            assert_eq!(win.trim_type, "Off");
            assert!(!win.auto_update);
            assert!(!win.curvature_comb);
            assert!(win.create_metadata);
            assert!(!doc.contains("Create History"));
            assert!(doc.contains("Actions: OK, Apply and create new, Cancel, Reset"));
            assert!(doc.contains(CurveFilletOptionsWindow::PROMPT));
        }
        ActiveCurveModal::SymmetricModeling(win) => {
            assert!(win.open);
            assert_eq!(win.title(), "Symmetric Modeling Options");
            assert!(win.show_plane);
            assert!(doc.contains(SymmetricModelingOptionsWindow::PROMPT));
        }
        other => panic!("unexpected modal for palette capture assertion: {other:?}"),
    }
}
