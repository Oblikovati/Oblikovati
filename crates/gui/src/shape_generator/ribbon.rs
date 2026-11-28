// SPDX-License-Identifier: GPL-2.0-only
//! Analysis ribbon panel rendering for Shape Generator (#3918).
use super::types::GuiShapeGeneratorAction;
use crate::ribbon_panels::RibbonPanel;
use crate::{GuiCommandState, GuiShellAction};
use imgui::Ui;

/// Draw buttons for Analysis ribbon panels and PartExplore Shape Generator entry.
pub(crate) fn draw_panel(
    ui: &Ui,
    origin: [f32; 2],
    panel: RibbonPanel,
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) -> bool {
    let entries: &[(&str, GuiShapeGeneratorAction)] = match panel {
        RibbonPanel::PartShapeGenerator => {
            &[("Shape Generator", GuiShapeGeneratorAction::EnterEnvironment)]
        }
        RibbonPanel::AnalysisManage => &[("Settings", GuiShapeGeneratorAction::OpenSettings)],
        RibbonPanel::AnalysisGeometry => &[
            (
                "Preserve Region",
                GuiShapeGeneratorAction::OpenPreserveRegion,
            ),
            ("Symmetry Plane", GuiShapeGeneratorAction::OpenSymmetryPlane),
        ],
        RibbonPanel::AnalysisConstraints => &[
            ("Fixed", GuiShapeGeneratorAction::OpenFixedConstraint),
            ("Pin", GuiShapeGeneratorAction::OpenPinConstraint),
            (
                "Frictionless",
                GuiShapeGeneratorAction::OpenFrictionlessConstraint,
            ),
        ],
        RibbonPanel::AnalysisLoads => &[
            ("Force", GuiShapeGeneratorAction::OpenForce),
            ("Pressure", GuiShapeGeneratorAction::OpenPressure),
            ("Bearing", GuiShapeGeneratorAction::OpenBearingLoad),
            ("Moment", GuiShapeGeneratorAction::OpenMoment),
            ("Gravity", GuiShapeGeneratorAction::OpenGravity),
        ],
        RibbonPanel::AnalysisMesh => &[
            ("Mesh View", GuiShapeGeneratorAction::ToggleMeshView),
            ("Mesh Settings", GuiShapeGeneratorAction::OpenMeshSettings),
        ],
        RibbonPanel::AnalysisGenerate => {
            &[("Generate Shape", GuiShapeGeneratorAction::OpenGenerateShape)]
        }
        RibbonPanel::AnalysisResult => &[
            ("Promote Shape", GuiShapeGeneratorAction::OpenPromoteShape),
            ("Report", GuiShapeGeneratorAction::OpenReport),
        ],
        _ => return false,
    };
    for (index, (label, sg_action)) in entries.iter().enumerate() {
        let (position, size) = icons.appearance.cell(index);
        icons.cursor(ui, origin, position);
        icons.command_button(
            ui,
            label,
            GuiShellAction::ShapeGenerator(sg_action.clone()),
            state,
            size,
            actions,
        );
    }
    true
}

/// Draw the PartExplore panel (Measure + Shape Generator).
pub(crate) fn draw_part_explore(
    ui: &Ui,
    origin: [f32; 2],
    state: &GuiCommandState,
    icons: &crate::icons::GuiRibbonIcons,
    actions: &mut Vec<GuiShellAction>,
) {
    let (pos0, size0) = icons.appearance.cell(0);
    icons.cursor(ui, origin, pos0);
    icons.command_button(
        ui,
        "Measure",
        GuiShellAction::Inspect(crate::GuiInspectAction::StartMeasure),
        state,
        size0,
        actions,
    );
    let (pos1, size1) = icons.appearance.cell(1);
    icons.cursor(ui, origin, pos1);
    icons.command_button(
        ui,
        "Shape Generator",
        GuiShellAction::ShapeGenerator(GuiShapeGeneratorAction::EnterEnvironment),
        state,
        size1,
        actions,
    );
}
