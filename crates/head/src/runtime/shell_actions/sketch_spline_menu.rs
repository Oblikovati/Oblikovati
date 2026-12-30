// SPDX-License-Identifier: GPL-2.0-only
//! 2D interpolation spline context-menu rows and commands (#4430).

use crate::runtime::DesktopRuntime;
use oblikovati_api::types::{
    SPLINE_FIT_CHORD, SPLINE_FIT_SMOOTH, SPLINE_FIT_SWEET, SplineFitMethod,
};
use oblikovati_gui::{GuiShellAction, GuiViewportMenuRow};
use oblikovati_workspace::DocumentFiles;

/// The tool that adds a fit point or a control vertex at each click on a spline.
pub(in crate::runtime) const SPLINE_INSERT: &str = "Sketch.Spline.InsertPoint";

const POLYGON_VISIBILITY: &str = "Polygon Visibility";

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Spline curve or fit-point rows for the 2D sketch viewport menu.
    pub(in crate::runtime) fn spline_item_rows(&self) -> Vec<GuiViewportMenuRow> {
        if let Some((_, closed, method)) = self.workspace.selected_fit_spline_state() {
            return fit_spline_curve_rows(closed, method);
        }
        if let Some((_, polygon_visible)) = self.workspace.selected_cv_spline_state() {
            let rows = cv_spline_curve_rows(polygon_visible);
            // The other rows change the curve, and only a vertex of it is selected.
            let of_vertex = self.workspace.only_points_are_selected();
            let keeps = |row: &GuiViewportMenuRow| !of_vertex || row.label == POLYGON_VISIBILITY;
            return rows.into_iter().filter(keeps).collect();
        }
        if let Some((_, _, mode)) = self.workspace.selected_fit_point_handle_state() {
            return fit_point_handle_rows(mode);
        }
        Vec::new()
    }

    /// Built-in 2D interpolation and control-vertex spline context-menu commands.
    pub(in crate::runtime) fn try_sketch_spline_command(
        &mut self,
        command_id: &str,
    ) -> Result<bool, String> {
        match command_id {
            "Sketch.SplineToggleClose" => self.toggle_selected_spline_closed().map(|()| true),
            "Sketch.SplineFitStandard" => self.set_spline_fit_method(SPLINE_FIT_SMOOTH),
            "Sketch.SplineFitAutoCAD" => self.set_spline_fit_method(SPLINE_FIT_CHORD),
            "Sketch.SplineFitMinimumEnergy" => self.set_spline_fit_method(SPLINE_FIT_SWEET),
            "Sketch.SplineConvertToCV" => self.convert_selected_spline_to_cv().map(|()| true),
            _ => self.try_sketch_cv_spline_command(command_id),
        }
    }

    fn try_sketch_cv_spline_command(&mut self, command_id: &str) -> Result<bool, String> {
        match command_id {
            "Sketch.SplineConvertToInterpolation" => self
                .convert_selected_spline_to_interpolation()
                .map(|()| true),
            "Sketch.SplinePolygonVisibility" => self
                .toggle_selected_cv_spline_polygon_visibility()
                .map(|()| true),
            "Sketch.SplineInsertVertex" | "Sketch.SplineInsertPoint" => {
                // The cue of the menu click must not look like that of an insertion.
                self.frame.sketch_pick = None;
                Ok(self.try_start_repl_tool(SPLINE_INSERT))
            }
            "Sketch.SplineCloseLoop" => {
                self.status_message = "Select sketch geometry to close loop".into();
                Ok(true)
            }
            _ => self.try_sketch_spline_handle_command(command_id),
        }
    }

    fn try_sketch_spline_handle_command(&mut self, command_id: &str) -> Result<bool, String> {
        match command_id {
            "Sketch.SplineToggleHandle" => self.toggle_selected_spline_handle().map(|()| true),
            "Sketch.SplineHandleCurvature" => self.set_spline_handle_mode("Curvature"),
            "Sketch.SplineHandleFlat" => self.set_spline_handle_mode("Flat"),
            "Sketch.SplineResetHandle" => self.reset_selected_spline_handle().map(|()| true),
            "Sketch.SplineTension" => {
                self.status_message = "Spline Tension".into();
                Ok(true)
            }
            _ => Ok(false),
        }
    }

    fn toggle_selected_spline_closed(&mut self) -> Result<(), String> {
        let closed = self
            .workspace
            .toggle_selected_spline_closed()
            .map_err(|cause| cause.to_string())?;
        self.sync_display_from_workspace()?;
        self.status_message = if closed {
            "Closed spline".into()
        } else {
            "Opened spline".into()
        };
        Ok(())
    }

    fn set_spline_fit_method(&mut self, method: SplineFitMethod) -> Result<bool, String> {
        self.workspace
            .set_selected_spline_fit_method(method)
            .map_err(|cause| cause.to_string())?;
        self.sync_display_from_workspace()?;
        // The menu shows the method, thus the status bar has nothing to tell (#4430).
        self.status_message = self.resting_status();
        Ok(true)
    }

    fn convert_selected_spline_to_cv(&mut self) -> Result<(), String> {
        self.workspace
            .convert_selected_spline_to_cv()
            .map_err(|cause| cause.to_string())?;
        self.sync_display_from_workspace()?;
        self.status_message = "Converted spline to CV spline".into();
        Ok(())
    }

    fn convert_selected_spline_to_interpolation(&mut self) -> Result<(), String> {
        self.workspace
            .convert_selected_spline_to_interpolation()
            .map_err(|cause| cause.to_string())?;
        self.sync_display_from_workspace()?;
        self.status_message = "Converted spline to interpolation spline".into();
        Ok(())
    }

    fn toggle_selected_cv_spline_polygon_visibility(&mut self) -> Result<(), String> {
        self.workspace
            .toggle_selected_cv_spline_polygon_visibility()
            .map_err(|cause| cause.to_string())?;
        self.sync_display_from_workspace()?;
        self.status_message = self.resting_status();
        Ok(())
    }

    fn toggle_selected_spline_handle(&mut self) -> Result<(), String> {
        let active = self
            .workspace
            .toggle_selected_spline_handle()
            .map_err(|cause| cause.to_string())?;
        self.sync_display_from_workspace()?;
        self.status_message = if active {
            "Activated spline handle".into()
        } else {
            "Deactivated spline handle".into()
        };
        Ok(())
    }

    fn reset_selected_spline_handle(&mut self) -> Result<(), String> {
        self.workspace
            .reset_selected_spline_handle()
            .map_err(|cause| cause.to_string())?;
        self.sync_display_from_workspace()?;
        self.status_message = "Spline handle: Reset Handle".into();
        Ok(())
    }

    fn set_spline_handle_mode(&mut self, mode: &str) -> Result<bool, String> {
        self.workspace
            .set_selected_spline_handle_mode(mode)
            .map_err(|cause| cause.to_string())?;
        self.sync_display_from_workspace()?;
        self.status_message = format!("Spline handle: {mode}");
        Ok(true)
    }
}

fn cv_spline_curve_rows(polygon_visible: bool) -> Vec<GuiViewportMenuRow> {
    vec![
        row("Insert Vertex", "Sketch.SplineInsertVertex", false),
        row(
            "Convert to Interpolation",
            "Sketch.SplineConvertToInterpolation",
            false,
        ),
        row("Close Loop", "Sketch.SplineCloseLoop", false),
        row(
            POLYGON_VISIBILITY,
            "Sketch.SplinePolygonVisibility",
            polygon_visible,
        ),
        region_properties_row(),
    ]
}

fn fit_spline_curve_rows(closed: bool, method: SplineFitMethod) -> Vec<GuiViewportMenuRow> {
    vec![
        row("Convert to CV Spline", "Sketch.SplineConvertToCV", false),
        GuiViewportMenuRow::group("Fit Method", fit_method_rows(method)),
        row("Insert Point", "Sketch.SplineInsertPoint", false),
        row("Close Spline", "Sketch.SplineToggleClose", closed),
        row("Spline Tension", "Sketch.SplineTension", false),
        region_properties_row(),
    ]
}

/// A spline can go around a region, thus its menu starts the measure of one.
pub(in crate::runtime) fn region_properties_row() -> GuiViewportMenuRow {
    row("Region Properties", "Sketch.RegionProperties", false)
}

fn fit_method_rows(method: SplineFitMethod) -> Vec<GuiViewportMenuRow> {
    vec![
        row(
            "Standard",
            "Sketch.SplineFitStandard",
            method == SPLINE_FIT_SMOOTH,
        ),
        row(
            "AutoCAD",
            "Sketch.SplineFitAutoCAD",
            method == SPLINE_FIT_CHORD,
        ),
        row(
            "Minimum Energy",
            "Sketch.SplineFitMinimumEnergy",
            method == SPLINE_FIT_SWEET,
        ),
    ]
}

fn fit_point_handle_rows(mode: Option<&str>) -> Vec<GuiViewportMenuRow> {
    let mut rows = vec![
        row(
            "Activate Handle",
            "Sketch.SplineToggleHandle",
            mode.is_some(),
        ),
        row(
            "Curvature",
            "Sketch.SplineHandleCurvature",
            mode == Some("Curvature"),
        ),
        row("Flat", "Sketch.SplineHandleFlat", mode == Some("Flat")),
    ];
    if mode.is_some() {
        rows.push(row("Reset Handle", "Sketch.SplineResetHandle", false));
    }
    rows
}

fn row(label: &str, command: &'static str, checked: bool) -> GuiViewportMenuRow {
    GuiViewportMenuRow {
        checked,
        ..GuiViewportMenuRow::new(label, GuiShellAction::Command(command))
    }
}
