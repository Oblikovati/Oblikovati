// SPDX-License-Identifier: GPL-2.0-only
//! Session state and undoable commands for 2D sketch Geometry Format overrides.
use super::super::*;
use oblikovati_api::types::{Color, OVERRIDE_COLOR_SOURCE, SketchEntityFormat, SketchLineType};
use oblikovati_gui::{GuiSketchGeometryFormatAction, GuiSketchGeometryFormatState};
use oblikovati_model::sketch::SketchEntityId;
use oblikovati_session::selection::SketchPickTarget;
use std::path::PathBuf;

/// Session-owned creation format, Show Format toggle, and loaded `.lin` names.
#[derive(Clone, Debug)]
pub(crate) struct SketchGeometryFormatOwner {
    pub show_format: bool,
    pub line_type: String,
    pub color: Option<[u8; 3]>,
    pub line_weight_mm: Option<f64>,
    pub loaded_line_types: Vec<String>,
    pub browser_start_dir: Option<PathBuf>,
}

impl Default for SketchGeometryFormatOwner {
    fn default() -> Self {
        Self {
            show_format: true,
            line_type: String::new(),
            color: None,
            line_weight_mm: None,
            loaded_line_types: Vec::new(),
            browser_start_dir: None,
        }
    }
}

impl SketchGeometryFormatOwner {
    fn has_creation_override(&self) -> bool {
        !self.line_type.trim().is_empty() || self.color.is_some() || self.line_weight_mm.is_some()
    }

    fn creation_entity_format(&self) -> SketchEntityFormat {
        SketchEntityFormat {
            line_type: SketchLineType(self.line_type.trim().to_owned().into()),
            override_color: color_override(self.color),
            line_weight: self.line_weight_mm.unwrap_or(0.0),
        }
    }
}

fn color_override(rgb: Option<[u8; 3]>) -> Color {
    match rgb {
        Some([r, g, b]) => Color {
            r,
            g,
            b,
            opacity: 1.0,
            source: OVERRIDE_COLOR_SOURCE,
        },
        None => Color::default(),
    }
}

fn format_to_fields(format: Option<&SketchEntityFormat>) -> (String, Option<[u8; 3]>, Option<f64>) {
    let Some(format) = format else {
        return (String::new(), None, None);
    };
    let line_type = format.line_type.0.to_string();
    let color = (format.override_color.source == OVERRIDE_COLOR_SOURCE).then_some([
        format.override_color.r,
        format.override_color.g,
        format.override_color.b,
    ]);
    let line_weight_mm = (format.line_weight > 0.0).then_some(format.line_weight);
    (line_type, color, line_weight_mm)
}

impl<
    O: TransactionObserver,
    W: WorkspaceObserver,
    F: DocumentFiles,
    G: GuidSource,
    R: DocumentObserverFactory<Observer = O> + HeadInvalidation,
    S: DispatchWakeup,
> DesktopOwner<O, W, F, G, R, S>
{
    /// Set the initial directory opened by the sketch line-type Browse dialog.
    /// Example: `owner.set_sketch_linetype_browser_dir(Some(dir));`.
    pub fn set_sketch_linetype_browser_dir(&mut self, dir: Option<PathBuf>) {
        self.sketch_geometry_format.browser_start_dir = dir;
    }

    pub(in super::super) fn gui_color_scheme_snapshot(
        &self,
        theme: Option<&oblikovati_gui::GuiThemeState>,
    ) -> Result<oblikovati_gui::GuiColorSchemeState, String> {
        oblikovati_gui::GuiColorSchemeState::from_registry_and_theme(
            &self.color_schemes,
            theme.map(oblikovati_gui::GuiThemeState::palette),
        )
    }

    /// Selection packet including the current Show Format visibility toggle.
    pub(in super::super) fn gui_sketch_selection_state(
        &self,
        session: &oblikovati_session::DocumentSession<O>,
    ) -> oblikovati_viewport::ViewportSketchSelection {
        let hide_format = !session.snapshot().sketches.show_format();
        browser_selection::gui_sketch_selection(
            session,
            hide_format,
            &self.sketch_memory.hidden_spline_polygons,
        )
    }

    /// Snapshot of Geometry Format controls for the ribbon (reflects selection when present).
    pub(in super::super) fn gui_sketch_geometry_format_state(
        &self,
    ) -> GuiSketchGeometryFormatState {
        let show_format = self
            .active_sketch_edit()
            .and_then(|edit| self.files.workspace().session(edit.document).ok())
            .map_or(self.sketch_geometry_format.show_format, |session| {
                session.snapshot().sketches.show_format()
            });
        let mut state = GuiSketchGeometryFormatState {
            show_format,
            line_type: self.sketch_geometry_format.line_type.clone(),
            color: self.sketch_geometry_format.color,
            line_weight_mm: self.sketch_geometry_format.line_weight_mm,
            loaded_line_types: self.sketch_geometry_format.loaded_line_types.clone(),
            browser_start_dir: self.sketch_geometry_format.browser_start_dir.clone(),
        };
        let Some(edit) = self.active_sketch_edit() else {
            return state;
        };
        let Ok(session) = self.files.workspace().session(edit.document) else {
            return state;
        };
        let Ok(placed) = session.snapshot().sketches.get(edit.sketch) else {
            return state;
        };
        let geometry = placed.geometry();
        let selected_entity = session
            .selected_sketch_picks(edit.sketch)
            .into_iter()
            .find_map(|pick| match pick.target() {
                SketchPickTarget::Entity(id) if geometry.owned_entity_ids().contains(&id) => {
                    Some(id)
                }
                _ => None,
            });
        if let Some(entity) = selected_entity {
            let stored = geometry.entity_format(entity).ok().flatten();
            let (line_type, color, line_weight_mm) = format_to_fields(stored);
            state.line_type = line_type;
            state.color = color;
            state.line_weight_mm = line_weight_mm;
        }
        state
    }

    pub(in super::super) fn apply_gui_sketch_geometry_format(
        &mut self,
        action: &GuiSketchGeometryFormatAction,
    ) -> Result<bool, String> {
        self.synchronize_sketch_edit();
        match action {
            GuiSketchGeometryFormatAction::ToggleShowFormat => {
                if let Some(edit) = self.active_sketch_edit() {
                    let current = self
                        .files
                        .workspace()
                        .session(edit.document)
                        .map_or(self.sketch_geometry_format.show_format, |session| {
                            session.snapshot().sketches.show_format()
                        });
                    let next = !current;
                    self.files
                        .commands(edit.document)
                        .map_err(|cause| cause.to_string())?
                        .run("Toggle Show Format", |snapshot, _| {
                            snapshot.sketches.set_show_format(next);
                            Ok::<(), String>(())
                        })
                        .map_err(|cause| cause.to_string())?;
                    self.sketch_geometry_format.show_format = next;
                } else {
                    self.sketch_geometry_format.show_format =
                        !self.sketch_geometry_format.show_format;
                }
                return Ok(true);
            }
            GuiSketchGeometryFormatAction::RegisterLoadedLineType(name) => {
                let trimmed = name.trim();
                if !trimmed.is_empty()
                    && !self
                        .sketch_geometry_format
                        .loaded_line_types
                        .iter()
                        .any(|existing| existing.eq_ignore_ascii_case(trimmed))
                {
                    self.sketch_geometry_format
                        .loaded_line_types
                        .push(trimmed.to_owned());
                }
                return Ok(true);
            }
            GuiSketchGeometryFormatAction::OpenBlockInstanceProperties { .. } => {
                return Ok(false);
            }
            GuiSketchGeometryFormatAction::SetBlockInstanceStyle {
                document,
                sketch,
                instance,
                style,
            } => {
                return self.apply_block_instance_style(*document, *sketch, *instance, style);
            }
            GuiSketchGeometryFormatAction::SetBlockDefinitionStyle {
                document,
                name,
                style,
            } => {
                return self.apply_block_definition_style(*document, name, style);
            }
            GuiSketchGeometryFormatAction::SetLineType(key) => {
                self.sketch_geometry_format.line_type = key.trim().to_owned();
            }
            GuiSketchGeometryFormatAction::SetColor(rgb) => {
                self.sketch_geometry_format.color = *rgb;
            }
            GuiSketchGeometryFormatAction::SetLineWeight(mm) => {
                self.sketch_geometry_format.line_weight_mm = *mm;
            }
        }
        let Some(edit) = self.active_sketch_edit() else {
            return Ok(true);
        };
        let entities = self.selected_format_entities(edit)?;
        if entities.is_empty() {
            return Ok(true);
        }
        let action = action.clone();
        self.files
            .commands(edit.document)
            .map_err(|cause| cause.to_string())?
            .run("Set sketch geometry format", |snapshot, _| {
                for &entity in &entities {
                    let mut format = snapshot
                        .sketches
                        .get(edit.sketch)
                        .map_err(|cause| cause.to_string())?
                        .geometry()
                        .entity_format(entity)
                        .map_err(|cause| cause.to_string())?
                        .cloned()
                        .unwrap_or_default();
                    match &action {
                        GuiSketchGeometryFormatAction::SetLineType(key) => {
                            format.line_type = SketchLineType(key.trim().to_owned().into());
                        }
                        GuiSketchGeometryFormatAction::SetColor(rgb) => {
                            format.override_color = color_override(*rgb);
                        }
                        GuiSketchGeometryFormatAction::SetLineWeight(mm) => {
                            format.line_weight = mm.unwrap_or(0.0);
                        }
                        GuiSketchGeometryFormatAction::ToggleShowFormat
                        | GuiSketchGeometryFormatAction::RegisterLoadedLineType(_)
                        | GuiSketchGeometryFormatAction::OpenBlockInstanceProperties { .. }
                        | GuiSketchGeometryFormatAction::SetBlockInstanceStyle { .. }
                        | GuiSketchGeometryFormatAction::SetBlockDefinitionStyle { .. } => {}
                    }
                    snapshot
                        .sketches
                        .set_entity_format(edit.sketch, entity, format)
                        .map_err(|cause| cause.to_string())?;
                }
                Ok::<(), String>(())
            })
            .map_err(|cause| cause.to_string())?;
        // Keep the formatted entities selected so sequential Format edits target the same picks.
        for (index, &entity) in entities.iter().enumerate() {
            let mode = if index == 0 {
                oblikovati_session::selection::SelectionClickMode::Replace
            } else {
                oblikovati_session::selection::SelectionClickMode::Toggle
            };
            let _ = self.store_sketch_target(edit, Some(SketchPickTarget::Entity(entity)), mode);
        }
        Ok(true)
    }

    fn apply_block_instance_style(
        &mut self,
        document: u64,
        sketch: oblikovati_model::document_sketch::DocumentSketchId,
        instance: SketchEntityId,
        style: &oblikovati_gui::GuiSketchLineStyle,
    ) -> Result<bool, String> {
        let color = style.color.map(|rgb| color_override(Some(rgb)));
        let line_type = style.line_type.clone();
        let line_weight = style.weight;
        let line_scale = style.scale;
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Set block instance properties", |snapshot, _| {
                snapshot
                    .sketches
                    .set_block_instance_style(
                        sketch,
                        instance,
                        color,
                        line_type,
                        line_weight,
                        line_scale,
                    )
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        Ok(true)
    }

    fn apply_block_definition_style(
        &mut self,
        document: u64,
        name: &str,
        style: &oblikovati_gui::GuiSketchLineStyle,
    ) -> Result<bool, String> {
        let color = style.color.map(|rgb| color_override(Some(rgb)));
        let line_type = style.line_type.clone();
        let line_weight = style.weight;
        let line_scale = style.scale;
        let name = name.to_owned();
        self.files
            .commands(document)
            .map_err(|cause| cause.to_string())?
            .run("Set block definition properties", |snapshot, _| {
                snapshot
                    .sketches
                    .set_block_definition_style(&name, color, line_type, line_weight, line_scale)
                    .map_err(|cause| cause.to_string())
            })
            .map_err(|cause| cause.to_string())?;
        Ok(true)
    }

    pub(in super::super) fn active_creation_format(&self) -> Option<SketchEntityFormat> {
        self.sketch_geometry_format
            .has_creation_override()
            .then(|| self.sketch_geometry_format.creation_entity_format())
    }

    pub(in super::super) fn apply_creation_format_to_members(
        &mut self,
        document: u64,
        sketch: oblikovati_model::document_sketch::DocumentSketchId,
        members: &[SketchEntityId],
    ) {
        if members.is_empty() || !self.sketch_geometry_format.has_creation_override() {
            return;
        }
        let format = self.sketch_geometry_format.creation_entity_format();
        let Ok(mut commands) = self.files.commands(document) else {
            return;
        };
        let _ = commands.run("Apply sketch creation format", |snapshot, _| {
            for &entity in members {
                snapshot
                    .sketches
                    .set_entity_format(sketch, entity, format.clone())
                    .map_err(|cause| cause.to_string())?;
            }
            Ok::<(), String>(())
        });
    }

    fn selected_format_entities(
        &self,
        edit: crate::HeadSketchEdit,
    ) -> Result<Vec<SketchEntityId>, String> {
        let session = self
            .files
            .workspace()
            .session(edit.document)
            .map_err(|cause| cause.to_string())?;
        let owned = session
            .snapshot()
            .sketches
            .get(edit.sketch)
            .map_err(|cause| cause.to_string())?
            .geometry()
            .owned_entity_ids();
        let mut entities = Vec::new();
        for pick in session.selected_sketch_picks(edit.sketch) {
            if let SketchPickTarget::Entity(id) = pick.target()
                && owned.contains(&id)
                && !entities.contains(&id)
            {
                entities.push(id);
            }
        }
        Ok(entities)
    }
}
