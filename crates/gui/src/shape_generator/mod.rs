// SPDX-License-Identifier: GPL-2.0-only
//! Dockable dialogs, intro/notice modals, and viewport mass HUD for Shape Generator (#3918).
pub mod browser;
mod constraints;
mod generate_export;
mod loads_constraints;
mod modals;
pub(crate) mod ribbon;
mod settings_geometry;
pub mod types;

use crate::application::document_creation::workspaces::WorkspaceArea;
use crate::dockable_lifecycle::{DockRegistry, DockableState};
use crate::dockable_window::DockableWindow;
use crate::{GuiAuthoringContext, GuiCommandState, GuiShellAction};
use constraints::{ConstraintDialogKind, ConstraintDialogState};
use generate_export::{GenerateShapeDialogState, PromoteShapeDialogState, ReportDialogState};
use imgui::Ui;
use loads_constraints::{LoadDialogKind, LoadDialogState};
use settings_geometry::{
    MeshSettingsDialogState, PreserveRegionDialogState, SettingsDialogState,
    SymmetryPlaneDialogState,
};
pub use types::{
    GuiConstraintDraft, GuiLoadDraft, GuiPreserveRegionDraft, GuiShapeGeneratorAction,
    GuiShapeGeneratorEdgePick, GuiShapeGeneratorFacePick, GuiShapeGeneratorGlyphs,
    GuiShapeGeneratorPickMode, GuiShapeGeneratorState, GuiSymmetryPlaneDraft,
};

#[derive(Default)]
pub(crate) struct ShapeGeneratorDialogs {
    dock: DockableState,
    settings: SettingsDialogState,
    preserve: PreserveRegionDialogState,
    symmetry: SymmetryPlaneDialogState,
    mesh: MeshSettingsDialogState,
    constraint: ConstraintDialogState,
    load: LoadDialogState,
    generate: GenerateShapeDialogState,
    promote: PromoteShapeDialogState,
    report: ReportDialogState,
    modals: modals::ModalState,
}

impl DockableWindow for ShapeGeneratorDialogs {}

impl ShapeGeneratorDialogs {
    pub(crate) fn register_dockables(&self, registry: &mut DockRegistry) -> Result<(), String> {
        registry.register::<Self>("Shape Generator Settings", &self.dock)
    }

    pub(crate) fn handle_open_action(
        &mut self,
        state: &GuiCommandState,
        action: &GuiShapeGeneratorAction,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(sg) = state.shape_generator.as_ref() else {
            return;
        };
        match action {
            GuiShapeGeneratorAction::OpenSettings => {
                self.close_subdialogs(actions);
                self.settings = SettingsDialogState::from_settings(&sg.study.settings);
            }
            GuiShapeGeneratorAction::OpenPreserveRegion => {
                self.close_subdialogs(actions);
                self.preserve.open_fresh(sg, actions);
            }
            GuiShapeGeneratorAction::OpenSymmetryPlane => {
                self.close_subdialogs(actions);
                self.symmetry.open_fresh(sg, actions);
            }
            GuiShapeGeneratorAction::OpenMeshSettings => {
                self.close_subdialogs(actions);
                self.mesh = MeshSettingsDialogState::from_settings(&sg.study.mesh_settings);
            }
            GuiShapeGeneratorAction::OpenFixedConstraint => {
                self.close_subdialogs(actions);
                self.constraint
                    .open_fresh(ConstraintDialogKind::Fixed, sg, actions);
            }
            GuiShapeGeneratorAction::OpenFrictionlessConstraint => {
                self.close_subdialogs(actions);
                self.constraint
                    .open_fresh(ConstraintDialogKind::Frictionless, sg, actions);
            }
            GuiShapeGeneratorAction::OpenPinConstraint => {
                self.close_subdialogs(actions);
                self.constraint
                    .open_fresh(ConstraintDialogKind::Pin, sg, actions);
            }
            GuiShapeGeneratorAction::OpenForce => {
                self.close_subdialogs(actions);
                self.load.open_fresh(LoadDialogKind::Force, sg, actions);
            }
            GuiShapeGeneratorAction::OpenPressure => {
                self.close_subdialogs(actions);
                self.load.open_fresh(LoadDialogKind::Pressure, sg, actions);
            }
            GuiShapeGeneratorAction::OpenGravity => {
                self.close_subdialogs(actions);
                self.load.open_fresh(LoadDialogKind::Gravity, sg, actions);
            }
            GuiShapeGeneratorAction::OpenMoment => {
                self.close_subdialogs(actions);
                self.load.open_fresh(LoadDialogKind::Moment, sg, actions);
            }
            GuiShapeGeneratorAction::OpenBearingLoad => {
                self.close_subdialogs(actions);
                self.load.open_fresh(LoadDialogKind::Bearing, sg, actions);
            }
            GuiShapeGeneratorAction::OpenEditLoad(id) => {
                if let Some(load) = sg.study.loads.iter().find(|l| l.id == *id) {
                    self.close_subdialogs(actions);
                    self.load.open_edit(load, sg, actions);
                }
            }
            GuiShapeGeneratorAction::OpenGenerateShape => {
                self.close_subdialogs(actions);
                self.generate = GenerateShapeDialogState {
                    open: true,
                    details_expanded: true,
                };
            }
            GuiShapeGeneratorAction::OpenPromoteShape => {
                self.close_subdialogs(actions);
                self.promote = PromoteShapeDialogState {
                    open: true,
                    ..Default::default()
                };
            }
            GuiShapeGeneratorAction::OpenReport => {
                self.close_subdialogs(actions);
                self.report = ReportDialogState {
                    open: true,
                    ..Default::default()
                };
            }
            GuiShapeGeneratorAction::FinishAnalysis => self.close_subdialogs(actions),
            _ => {}
        }
    }

    pub(crate) fn close_subdialogs(&mut self, actions: &mut Vec<GuiShellAction>) {
        if self.preserve.open {
            actions.push(GuiShellAction::ShapeGenerator(
                GuiShapeGeneratorAction::PreviewPreserveRegion(None),
            ));
        }
        if self.symmetry.open {
            actions.push(GuiShellAction::ShapeGenerator(
                GuiShapeGeneratorAction::PreviewSymmetryPlane(None),
            ));
        }
        if self.constraint.open {
            actions.push(GuiShellAction::ShapeGenerator(
                GuiShapeGeneratorAction::PreviewConstraint(None),
            ));
        }
        if self.load.open {
            actions.push(GuiShellAction::ShapeGenerator(
                GuiShapeGeneratorAction::PreviewLoad(None),
            ));
        }
        self.settings.open = false;
        self.preserve.open = false;
        self.symmetry.open = false;
        self.mesh.open = false;
        self.constraint.open = false;
        self.load.open = false;
        self.generate.open = false;
        self.promote.open = false;
        self.report.open = false;
    }

    pub(crate) fn close(&mut self, actions: &mut Vec<GuiShellAction>) {
        self.close_subdialogs(actions);
    }

    pub(crate) fn synchronize(
        &mut self,
        state: &GuiCommandState,
        actions: &mut Vec<GuiShellAction>,
    ) {
        if state.authoring != GuiAuthoringContext::ShapeGenerator {
            self.close_subdialogs(actions);
            return;
        }
        let Some(sg) = state.shape_generator.as_ref() else {
            return;
        };
        if self.preserve.open {
            self.preserve.sync_pick(sg, actions);
        }
        if self.constraint.open {
            self.constraint.sync_pick(sg, actions);
        }
        if self.load.open {
            self.load.sync_pick(sg, actions);
        }
    }

    pub(crate) fn panel(
        &mut self,
        ui: &Ui,
        state: &GuiCommandState,
        area: WorkspaceArea,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let Some(sg) = state.shape_generator.as_ref() else {
            return;
        };
        self.modals.draw_intro(ui, sg, actions);
        self.modals.draw_notice(ui, sg, actions);
        if state.authoring != GuiAuthoringContext::ShapeGenerator {
            return;
        }
        modals::draw_mass_hud(ui, sg, area);
        self.draw_dockables(ui, sg, area, actions);
    }

    fn draw_dock(
        ui: &Ui,
        title: &str,
        area: WorkspaceArea,
        size: [f32; 2],
        open: &mut bool,
        body: impl FnOnce(),
    ) {
        let height = size[1].min((area.bottom - area.top) - 12.0).max(200.0);
        crate::widget_abi::fit_viewport_properties(ui, title, area, [size[0], height]);
        Self::dockable_window(ui, title, open).build(body);
    }

    fn draw_dockables(
        &mut self,
        ui: &Ui,
        sg: &GuiShapeGeneratorState,
        area: WorkspaceArea,
        actions: &mut Vec<GuiShellAction>,
    ) {
        let size = [380.0, 440.0];
        if self.settings.open {
            let mut open = self.settings.open;
            Self::draw_dock(
                ui,
                "Shape Generator Settings",
                area,
                size,
                &mut open,
                || {
                    self.settings.draw(ui, actions);
                },
            );
            self.settings.open = open && self.settings.open;
        }
        if self.preserve.open {
            let mut open = self.preserve.open;
            Self::draw_dock(ui, "Preserve Region", area, size, &mut open, || {
                self.preserve.draw(ui, actions);
            });
            self.preserve.open = open && self.preserve.open;
        }
        if self.symmetry.open {
            let mut open = self.symmetry.open;
            Self::draw_dock(ui, "Symmetry Plane", area, size, &mut open, || {
                self.symmetry.draw(ui, sg, actions);
            });
            self.symmetry.open = open && self.symmetry.open;
        }
        if self.mesh.open {
            let mut open = self.mesh.open;
            Self::draw_dock(ui, "Mesh Settings", area, size, &mut open, || {
                self.mesh.draw(ui, actions);
            });
            self.mesh.open = open && self.mesh.open;
        }
        if self.constraint.open {
            let mut open = self.constraint.open;
            let title = match self.constraint.kind {
                ConstraintDialogKind::Fixed => "Fixed Constraint",
                ConstraintDialogKind::Frictionless => "Frictionless Constraint",
                ConstraintDialogKind::Pin => "Pin Constraint",
            };
            Self::draw_dock(ui, title, area, size, &mut open, || {
                self.constraint.draw(ui, actions);
            });
            self.constraint.open = open && self.constraint.open;
        }
        if self.load.open {
            let mut open = self.load.open;
            let title = match self.load.kind {
                LoadDialogKind::Force => "Force",
                LoadDialogKind::Pressure => "Pressure",
                LoadDialogKind::Gravity => "Gravity",
                LoadDialogKind::Moment => "Moment",
                LoadDialogKind::Bearing => "Bearing Load",
            };
            Self::draw_dock(ui, title, area, size, &mut open, || {
                self.load.draw(ui, actions);
            });
            self.load.open = open && self.load.open;
        }
        if self.generate.open {
            let mut open = self.generate.open;
            Self::draw_dock(
                ui,
                "Generate Shape",
                area,
                [360.0, 300.0],
                &mut open,
                || {
                    self.generate.draw(ui, sg, actions);
                },
            );
            self.generate.open = open && self.generate.open;
        }
        if self.promote.open {
            let mut open = self.promote.open;
            Self::draw_dock(ui, "Promote Shape", area, [360.0, 220.0], &mut open, || {
                self.promote.draw(ui, actions);
            });
            self.promote.open = open && self.promote.open;
        }
        if self.report.open {
            let mut open = self.report.open;
            Self::draw_dock(ui, "Report", area, [420.0, 380.0], &mut open, || {
                self.report.draw(ui, actions);
            });
            self.report.open = open && self.report.open;
        }
    }
}
