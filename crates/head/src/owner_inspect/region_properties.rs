// SPDX-License-Identifier: GPL-2.0-only
//! Region Properties owner methods: selection, dual units, calculation, and blue shading.
use super::super::*;
use super::{ends_inspection, selection_pixel};
use crate::{
    HeadWindow,
    sketch_inspect::region_properties::{SketchRegionState, region_report_sections},
    sketch_tool::SketchToolState,
};
use oblikovati_gui::{GuiRegionDualUnits, GuiRegionPanel};
use oblikovati_model::document_sketch::SketchProjectionSource;
use oblikovati_viewport::{ViewportEvent, ViewportTriangle};

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    pub(super) fn open_region_properties(&mut self) -> Result<(), String> {
        let (edit, generation) = self.capture_sketch_tool_context()?;
        self.retire_sketch_tool()?;
        self.sketch_tool = Some(SketchToolState::Region(Box::new(SketchRegionState {
            edit,
            generation,
            loops: Vec::new(),
            dual_units: GuiRegionDualUnits::None,
            click_to_add_active: false,
            calculated: false,
            results: Vec::new(),
            dual_results: Vec::new(),
            highlight_triangles: Vec::new(),
        })));
        self.part_scenes.invalidate_presentation();
        self.placement_notice("Select a closed region".into());
        Ok(())
    }

    pub(super) fn calculate_regions(&mut self) -> Result<(), String> {
        let Some(SketchToolState::Region(tool)) = self.sketch_tool.as_ref() else {
            return Ok(());
        };
        if tool.loops.is_empty() {
            return Ok(());
        }
        let session = self
            .files
            .workspace()
            .session(tool.edit.document)
            .map_err(|cause| cause.to_string())?;
        let (results, dual_results) = region_report_sections(
            &tool.loops,
            session.snapshot().parameters.units(),
            tool.dual_units,
        );
        if let Some(SketchToolState::Region(tool)) = self.sketch_tool.as_mut() {
            tool.calculated = true;
            tool.results = results;
            tool.dual_results = dual_results;
        }
        Ok(())
    }

    pub(super) fn set_region_dual_units(
        &mut self,
        dual_units: GuiRegionDualUnits,
    ) -> Result<(), String> {
        let Some(SketchToolState::Region(tool)) = self.sketch_tool.as_mut() else {
            return Ok(());
        };
        tool.dual_units = dual_units;
        if !tool.calculated {
            tool.dual_results.clear();
            return Ok(());
        }
        let document = tool.edit.document;
        let session = self
            .files
            .workspace()
            .session(document)
            .map_err(|cause| cause.to_string())?;
        let units = session.snapshot().parameters.units().clone();
        if let Some(SketchToolState::Region(tool)) = self.sketch_tool.as_mut() {
            let (results, dual_results) =
                region_report_sections(&tool.loops, &units, tool.dual_units);
            tool.results = results;
            tool.dual_results = dual_results;
        }
        Ok(())
    }

    pub(super) fn activate_region_click_to_add(&mut self) -> Result<(), String> {
        if let Some(SketchToolState::Region(tool)) = self.sketch_tool.as_mut() {
            tool.click_to_add_active = true;
        }
        Ok(())
    }

    pub(in crate::owner) fn gui_region_panel(&self) -> Option<GuiRegionPanel> {
        let Some(SketchToolState::Region(tool)) = self.sketch_tool.as_ref() else {
            return None;
        };
        Some(GuiRegionPanel {
            loops: tool.loop_names(),
            dual_units: tool.dual_units,
            click_to_add_active: tool.click_to_add_active,
            results: tool.results.clone(),
            dual_results: tool.dual_results.clone(),
        })
    }

    pub(crate) fn region_highlight_triangles(&self) -> &[ViewportTriangle] {
        let Some(SketchToolState::Region(tool)) = self.sketch_tool.as_ref() else {
            return &[];
        };
        &tool.highlight_triangles
    }

    /// One event while Region Properties is open; a press accepts or releases the loop under it.
    pub(in crate::owner) fn process_region_event(
        &mut self,
        mut tool: Box<SketchRegionState>,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> bool {
        if ends_inspection(event) {
            self.part_scenes.invalidate_presentation();
            self.command_notice = Some(DesktopCommandNotice::Ready);
            return true;
        }
        let changed = match selection_pixel(event) {
            Some(pixel) => self
                .region_press(&mut tool, pixel, window)
                .unwrap_or_else(|cause| {
                    self.command_notice = Some(DesktopCommandNotice::SelectionFailed { cause });
                    true
                }),
            None => false,
        };
        if changed {
            self.part_scenes.invalidate_presentation();
        }
        self.sketch_tool = Some(SketchToolState::Region(tool));
        changed
    }

    fn region_press(
        &self,
        tool: &mut SketchRegionState,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<bool, String> {
        let Some(point) = window.sketch_point(pixel, tool.edit.plane)? else {
            return Ok(false);
        };
        let session = self
            .files
            .workspace()
            .session(tool.edit.document)
            .map_err(|cause| cause.to_string())?;
        let placed = session
            .snapshot()
            .sketches
            .get(tool.edit.sketch)
            .map_err(|cause| cause.to_string())?;
        let excluded: Vec<_> = placed
            .geometry_projections()
            .iter()
            .filter(|proj| matches!(proj.source, SketchProjectionSource::FlatPatternFace { .. }))
            .map(|proj| proj.entity)
            .collect();
        let tol = window
            .sketch_point([pixel[0] + 10, pixel[1]], tool.edit.plane)?
            .map_or(0.0, |q| (q[0] - point[0]).hypot(q[1] - point[1]));
        let region = oblikovati_martensite::sketch_region::sketch_region_pick_near_excluding(
            placed.geometry(),
            point,
            tol,
            &excluded,
        )
        .map_err(|cause| cause.to_string())?;
        let Some(region) = region else {
            return Ok(false);
        };
        tool.toggle_loop(region);
        Ok(true)
    }
}
