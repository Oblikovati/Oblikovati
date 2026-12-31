// SPDX-License-Identifier: GPL-2.0-only
//! Geometry Properties of the selected curves of the open 3D sketch (#4430).

use super::curve_format::{common_style, millimeters, override_color};
use crate::runtime::DesktopRuntime;
use oblikovati_api::types::{SketchEntityFormat, SketchLineType};
use oblikovati_foundation::SketchLocalEntityId;
use oblikovati_gui::{GuiShellAction, GuiSpatialCurveStyle};
use oblikovati_workspace::DocumentFiles;

pub(super) const CURVE_PROPERTIES: &str = "Sketch3D.CurveProperties";

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Open the window on the selected curves. False for each other command.
    pub(super) fn try_curve_properties_command(&mut self, command: &str) -> Result<bool, String> {
        if command != CURVE_PROPERTIES {
            return Ok(false);
        }
        let curves = self.selected_curve_ids();
        let formats = self.workspace.spatial_curve_formats(&curves);
        if formats.is_empty() {
            return Err("Geometry Properties: expected a selected curve of the 3D sketch".into());
        }
        let (style, varies) = common_style(&formats);
        let shown = GuiSpatialCurveStyle {
            curves: curves.into_iter().map(SketchLocalEntityId).collect(),
            style,
            varies,
        };
        let open = GuiShellAction::OpenSpatialCurveStyle(shown);
        self.shell.request_action(open);
        Ok(true)
    }

    fn selected_curve_ids(&self) -> Vec<u64> {
        let items = self.selected_model_items().iter();
        let ids = items.filter_map(|item| item.strip_prefix("entity:")?.parse().ok());
        ids.collect()
    }

    /// Give the style of the window to the curves; `None` for each other action.
    pub(super) fn spatial_curve_style_action(
        &mut self,
        action: &GuiShellAction,
    ) -> Option<Result<(), String>> {
        let GuiShellAction::SetSpatialCurveStyle { document, change } = action else {
            return None;
        };
        Some(self.set_spatial_curve_style(*document, change))
    }

    fn set_spatial_curve_style(
        &mut self,
        document: u64,
        change: &GuiSpatialCurveStyle,
    ) -> Result<(), String> {
        self.require_active(document)?;
        if let Some(scale) = change.style.scale {
            return Err(format!(
                "3D curve line type scale {scale}: expected no scale; it is not available in this version"
            ));
        }
        let curves: Vec<u64> = change.curves.iter().map(|id| id.0).collect();
        let set = |format: &mut SketchEntityFormat| set_format(format, change);
        let changed = self.workspace.format_spatial_curves(&curves, set);
        changed.map_err(|cause| cause.to_string())?;
        self.sync_display_from_workspace().map(drop)
    }
}

/// A part that varies stays as it is.
fn set_format(format: &mut SketchEntityFormat, change: &GuiSpatialCurveStyle) {
    let (style, varies) = (&change.style, change.varies);
    if !varies.color {
        format.override_color = style.color.map(override_color).unwrap_or_default();
    }
    if !varies.line_type {
        let line_type = style.line_type.clone().unwrap_or_default();
        format.line_type = SketchLineType(line_type.into());
    }
    if !varies.weight {
        format.line_weight = style.weight.map_or(0.0, millimeters);
    }
}

#[cfg(test)]
#[path = "spatial_curve_style_tests.rs"]
mod tests;
