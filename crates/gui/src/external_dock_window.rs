// SPDX-License-Identifier: GPL-2.0-only
//! Presentation-owned lifecycle for tool windows whose content comes from the host.
use crate::dockable_window::DockableWindow;

pub(crate) struct ExternalDockWindow {
    title: &'static str,
    state: crate::dockable_lifecycle::DockableState,
}
impl DockableWindow for ExternalDockWindow {}
impl ExternalDockWindow {
    fn new(title: &'static str) -> Self {
        Self {
            title,
            state: Default::default(),
        }
    }
    pub(crate) fn register_dockable(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        registry.register::<Self>(self.title, &self.state)
    }
    pub(crate) fn is_open(&self) -> bool {
        self.state.is_open()
    }
    pub(crate) fn synchronize(&self, open: bool) {
        self.state.set_open(open);
    }
}

pub(crate) struct ExternalDockWindows {
    pub face: ExternalDockWindow,
    pub measure: ExternalDockWindow,
    pub region: ExternalDockWindow,
    pub sketch_move: ExternalDockWindow,
    pub sketch_copy: ExternalDockWindow,
    pub sketch_rotate: ExternalDockWindow,
    pub sketch_scale: ExternalDockWindow,
    pub sketch_stretch: ExternalDockWindow,
    pub sketch_mirror: ExternalDockWindow,
    pub sketch_circular_pattern: ExternalDockWindow,
    pub sketch_chamfer: ExternalDockWindow,
    pub sketch_fillet: ExternalDockWindow,
    pub sketch_polygon: ExternalDockWindow,
    pub polygon_size_token: std::cell::Cell<u64>,
    pub auto_dimension: ExternalDockWindow,
    pub sketch_doctor: ExternalDockWindow,
}
impl Default for ExternalDockWindows {
    fn default() -> Self {
        Self {
            face: ExternalDockWindow::new("Face Properties"),
            measure: ExternalDockWindow::new("Measure"),
            region: ExternalDockWindow::new("Region Properties"),
            sketch_move: ExternalDockWindow::new("Move"),
            sketch_copy: ExternalDockWindow::new("Copy"),
            sketch_rotate: ExternalDockWindow::new("Rotate"),
            sketch_scale: ExternalDockWindow::new("Scale"),
            sketch_stretch: ExternalDockWindow::new("Stretch"),
            sketch_mirror: ExternalDockWindow::new(crate::sketch::mirror_tool::MIRROR_WINDOW_TITLE),
            sketch_circular_pattern: ExternalDockWindow::new(
                crate::sketch::circular_pattern_tool::CIRCULAR_PATTERN_WINDOW_TITLE,
            ),
            sketch_chamfer: ExternalDockWindow::new("2D Chamfer"),
            sketch_fillet: ExternalDockWindow::new("2D Fillet"),
            sketch_polygon: ExternalDockWindow::new("Polygon"),
            polygon_size_token: std::cell::Cell::new(0),
            auto_dimension: ExternalDockWindow::new("Auto Dimension"),
            sketch_doctor: ExternalDockWindow::new("Sketch Diagnostics"),
        }
    }
}
impl ExternalDockWindows {
    pub(crate) fn synchronize(&self, state: &crate::GuiCommandState) {
        self.face.synchronize(state.face_properties.is_some());
        self.measure.synchronize(state.measure.is_some());
        self.region.synchronize(state.region_properties.is_some());
        self.sketch_move.synchronize(state.sketch_move.is_some());
        self.sketch_copy.synchronize(state.sketch_copy.is_some());
        self.sketch_rotate
            .synchronize(state.sketch_rotate.is_some());
        self.sketch_scale.synchronize(state.sketch_scale.is_some());
        self.sketch_stretch
            .synchronize(state.sketch_stretch.is_some());
        self.sketch_mirror
            .synchronize(state.sketch_mirror.is_some());
        self.sketch_circular_pattern
            .synchronize(state.sketch_circular_pattern.is_some());
        self.sketch_chamfer
            .synchronize(state.sketch_chamfer.is_some());
        self.sketch_fillet
            .synchronize(state.sketch_fillet.is_some());
        self.sketch_polygon
            .synchronize(state.sketch_polygon.is_some());
        self.auto_dimension
            .synchronize(state.auto_dimension.is_some());
        self.sketch_doctor
            .synchronize(state.sketch_doctor.panel.is_some());
    }
    pub(crate) fn observe_actions(&self, actions: &[crate::GuiShellAction]) {
        for action in actions {
            match action {
                crate::GuiShellAction::CloseFaceProperties => self.face.synchronize(false),
                crate::GuiShellAction::Inspect(crate::GuiInspectAction::FinishMeasure) => {
                    self.measure.synchronize(false)
                }
                crate::GuiShellAction::Inspect(crate::GuiInspectAction::FinishRegionProperties) => {
                    self.region.synchronize(false)
                }
                crate::GuiShellAction::SketchMove(crate::GuiSketchMoveAction::Done) => {
                    self.sketch_move.synchronize(false)
                }
                crate::GuiShellAction::SketchCopy(crate::GuiSketchCopyAction::Done) => {
                    self.sketch_copy.synchronize(false)
                }
                crate::GuiShellAction::SketchRotate(crate::GuiSketchRotateAction::Done) => {
                    self.sketch_rotate.synchronize(false)
                }
                crate::GuiShellAction::SketchScale(crate::GuiSketchScaleAction::Done) => {
                    self.sketch_scale.synchronize(false)
                }
                crate::GuiShellAction::SketchStretch(crate::GuiSketchStretchAction::Done) => {
                    self.sketch_stretch.synchronize(false)
                }
                crate::GuiShellAction::SketchMirror(crate::GuiSketchMirrorAction::Done) => {
                    self.sketch_mirror.synchronize(false)
                }
                crate::GuiShellAction::SketchCircularPattern(
                    crate::GuiSketchCircularPatternAction::Cancel,
                ) => self.sketch_circular_pattern.synchronize(false),
                crate::GuiShellAction::SketchChamfer(
                    crate::GuiSketchChamferAction::Ok | crate::GuiSketchChamferAction::Cancel,
                ) => self.sketch_chamfer.synchronize(false),
                crate::GuiShellAction::SketchFillet(crate::GuiSketchFilletAction::Cancel) => {
                    self.sketch_fillet.synchronize(false)
                }
                crate::GuiShellAction::SketchPolygon(
                    crate::GuiSketchPolygonAction::Done | crate::GuiSketchPolygonAction::Cancel,
                ) => self.sketch_polygon.synchronize(false),
                crate::GuiShellAction::Dimension(crate::GuiDimensionAction::AutoDimension(
                    crate::GuiAutoDimensionAction::Done,
                )) => self.auto_dimension.synchronize(false),
                crate::GuiShellAction::SketchDoctor(
                    crate::GuiSketchDoctorAction::Cancel
                    | crate::GuiSketchDoctorAction::AcknowledgeReturnToSketch,
                ) => self.sketch_doctor.synchronize(false),
                _ => {}
            }
        }
    }
    pub(crate) fn register_dockables(
        &self,
        registry: &mut crate::dockable_lifecycle::DockRegistry,
    ) -> Result<(), String> {
        self.face.register_dockable(registry)?;
        self.measure.register_dockable(registry)?;
        self.region.register_dockable(registry)?;
        self.sketch_move.register_dockable(registry)?;
        self.sketch_copy.register_dockable(registry)?;
        self.sketch_rotate.register_dockable(registry)?;
        self.sketch_scale.register_dockable(registry)?;
        self.sketch_stretch.register_dockable(registry)?;
        self.sketch_mirror.register_dockable(registry)?;
        self.sketch_circular_pattern.register_dockable(registry)?;
        self.sketch_chamfer.register_dockable(registry)?;
        self.sketch_fillet.register_dockable(registry)?;
        self.sketch_polygon.register_dockable(registry)?;
        self.auto_dimension.register_dockable(registry)?;
        self.sketch_doctor.register_dockable(registry)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{GuiInspectAction, GuiShellAction, GuiSketchMoveAction};

    #[test]
    fn host_close_actions_only_retire_their_own_windows() {
        let docks = ExternalDockWindows::default();
        docks.face.synchronize(true);
        docks.measure.synchronize(true);
        docks.region.synchronize(true);
        docks.sketch_move.synchronize(true);
        docks.observe_actions(&[GuiShellAction::Inspect(GuiInspectAction::FinishMeasure)]);
        assert!(!docks.measure.is_open());
        assert!(docks.face.is_open() && docks.region.is_open() && docks.sketch_move.is_open());
        docks.observe_actions(&[
            GuiShellAction::CloseFaceProperties,
            GuiShellAction::Inspect(GuiInspectAction::FinishRegionProperties),
            GuiShellAction::SketchMove(GuiSketchMoveAction::Done),
        ]);
        assert!(!docks.face.is_open() && !docks.region.is_open() && !docks.sketch_move.is_open());
    }
}
