// SPDX-License-Identifier: GPL-2.0-only
//! Trim and Extend canvas commands for the open 3D sketch (#4431).

use crate::runtime::{DesktopRuntime, model_selection::ClickMode};
use oblikovati_command_core::SelectorKind;
use oblikovati_foundation::{DocumentId, DocumentSketchId};
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput};
use oblikovati_workspace::DocumentFiles;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in crate::runtime) enum SpatialEditKind {
    Trim,
    Extend,
}

impl SpatialEditKind {
    fn title(self) -> &'static str {
        match self {
            Self::Trim => "Trim",
            Self::Extend => "Extend",
        }
    }

    fn prompt(self) -> &'static str {
        match self {
            Self::Trim => "Select portion of curve to trim",
            Self::Extend => "Select curve to extend",
        }
    }
}

pub(in crate::runtime) struct SpatialEditTool {
    kind: SpatialEditKind,
    sketch: (DocumentId, DocumentSketchId),
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// Start 3D Sketch Trim or Extend; false for each other command.
    pub(in crate::runtime) fn try_start_spatial_edit(
        &mut self,
        command: &str,
    ) -> Result<bool, String> {
        let kind = match command {
            "Sketch3D.Trim" => SpatialEditKind::Trim,
            "Sketch3D.Extend" => SpatialEditKind::Extend,
            _ => return Ok(false),
        };
        let sketch = self
            .open_spatial_sketch()
            .ok_or_else(|| format!("{}: expected an open 3D sketch", kind.title()))?;
        self.dismiss_all_domain_panels(true);
        self.shell.close_property_panel();
        self.frame.spatial_edit = Some(SpatialEditTool { kind, sketch });
        self.status_message = kind.prompt().into();
        Ok(true)
    }

    /// End 3D Sketch Trim or Extend; false when neither is running.
    pub(in crate::runtime) fn end_spatial_edit(&mut self) -> bool {
        if self.frame.spatial_edit.take().is_none() {
            return false;
        }
        self.frame.spatial_pick = None;
        self.clear_model_items();
        self.status_message = "Ready".into();
        true
    }

    /// Route a left click to the running 3D Sketch Trim/Extend command.
    pub(in crate::runtime) fn try_route_spatial_edit_click(
        &mut self,
        event: &ViewportEvent,
    ) -> bool {
        let Some(position) = left_press_position(event).filter(|_| !self.frame.popup_open) else {
            return false;
        };
        let open = self.open_spatial_sketch();
        let active = self.frame.spatial_edit.as_ref();
        let Some(kind) = active.filter(|t| Some(t.sketch) == open).map(|t| t.kind) else {
            return false;
        };
        if let Err(reason) = self.apply_spatial_edit_click(kind, position) {
            self.status_message = reason;
        }
        true
    }

    fn apply_spatial_edit_click(
        &mut self,
        kind: SpatialEditKind,
        position: [i32; 2],
    ) -> Result<(), String> {
        let Some((line_id, point)) = self.pick_spatial_curve_point(position)? else {
            return Ok(());
        };
        let changed = match kind {
            SpatialEditKind::Trim => self.workspace.trim_spatial_line(line_id, point),
            SpatialEditKind::Extend => self.workspace.extend_spatial_line(line_id, point),
        }
        .map_err(|cause| format!("{}: {cause}", kind.title()))?;
        self.finish_spatial_edit_click(kind, position, line_id, changed)?;
        self.status_message = kind.prompt().into();
        Ok(())
    }

    fn finish_spatial_edit_click(
        &mut self,
        kind: SpatialEditKind,
        position: [i32; 2],
        line_id: u64,
        changed: bool,
    ) -> Result<(), String> {
        if changed {
            self.frame.spatial_pick = None;
            self.sync_display_from_workspace()?;
        }
        if kind == SpatialEditKind::Extend {
            self.click_model_item(format!("entity:{line_id}"), ClickMode::Replace);
            self.note_relation_pick(position, (line_id, false));
        }
        Ok(())
    }

    fn pick_spatial_curve_point(
        &mut self,
        position: [i32; 2],
    ) -> Result<Option<(u64, [f64; 3])>, String> {
        let ((ray, spans), aperture) = self.pick_sight(position)?;
        let line = [ray.origin, ray.direction];
        let found = self
            .workspace
            .pick_spatial_item(SelectorKind::SketchEntity, line, &spans, aperture)
            .map_err(|cause| cause.to_string())?;
        Ok(found.and_then(|(item, pt)| Some((item.strip_prefix("entity:")?.parse().ok()?, pt))))
    }
}

fn left_press_position(event: &ViewportEvent) -> Option<[i32; 2]> {
    match event {
        ViewportEvent::Input(ViewportInput::Button {
            button: ViewportButton::Left,
            pressed: true,
            position,
            ..
        }) => Some(*position),
        _ => None,
    }
}
