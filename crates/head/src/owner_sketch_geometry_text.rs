// SPDX-License-Identifier: GPL-2.0-only
//! Geometry Text tool: path selection, per-Update undoable commits, and nested Format Text.
use super::super::*;
use crate::{HeadSketchEdit, HeadWindow, sketch_tool::SketchToolState};
use oblikovati_api::types::{SketchTextStyle, TEXT_ALIGN_BASELINE};
use oblikovati_gui::{GuiSketchGeometryTextAction, GuiSketchGeometryTextDraft, GuiSketchTextDraft};
use oblikovati_model::{
    document_sketch::DocumentSketchId,
    sketch::{SketchEntityId, SketchGeometryTextLayout},
};
use oblikovati_viewport::{ViewportButton, ViewportEvent, ViewportInput, ViewportKey};
use std::sync::{Arc, OnceLock};

#[path = "owner_sketch_geometry_text_codec.rs"]
mod codec;
use codec::{build_model_payload, default_draft, draft_from_model};

pub(crate) struct SketchGeometryTextTool {
    pub(crate) edit: HeadSketchEdit,
    pub(crate) generation: u64,
    working_scale: f64,
    draft: Option<GeometryTextActiveDraft>,
    font_families: OnceLock<Arc<[String]>>,
}

pub(super) struct GeometryTextActiveDraft {
    pub(super) path: SketchEntityId,
    pub(super) fields: GuiSketchGeometryTextDraft,
    entity: Option<SketchEntityId>,
    last_applied: Option<(SketchTextStyle, SketchGeometryTextLayout)>,
}

impl SketchGeometryTextTool {
    fn installed_families(&self) -> &Arc<[String]> {
        self.font_families.get_or_init(|| {
            Arc::from(oblikovati_martensite::planar_curve::sketch::available_sketch_font_families())
        })
    }

    pub(crate) fn highlighted_path(&self) -> Option<SketchEntityId> {
        self.draft.as_ref().map(|d| d.path)
    }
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
    /// Activate Geometry Text for the selected planar sketch.
    pub(in crate::owner) fn start_sketch_geometry_text(
        &mut self,
        document: u64,
        sketch: DocumentSketchId,
    ) -> Result<(), String> {
        self.select_placement_sketch(document, sketch)?;
        self.retire_sketch_tool()?;
        let (edit, generation) = self.capture_sketch_tool_context()?;
        let working_scale = self
            .files
            .workspace()
            .session(document)
            .map_err(|e| e.to_string())?
            .snapshot()
            .parameters
            .units()
            .working_scale();
        self.sketch_tool = Some(SketchToolState::GeometryText(Box::new(
            SketchGeometryTextTool {
                edit,
                generation,
                working_scale,
                draft: None,
                font_families: OnceLock::new(),
            },
        )));
        self.placement_notice("Select alignment geometry".into());
        Ok(())
    }

    pub(in crate::owner) fn open_geometry_text_draft(
        &mut self,
        edit: HeadSketchEdit,
        generation: u64,
        entity: SketchEntityId,
    ) -> Result<bool, String> {
        let snapshot = self
            .files
            .workspace()
            .session(edit.document)
            .map_err(|e| e.to_string())?
            .snapshot();
        let geometry = snapshot
            .sketches
            .get(edit.sketch)
            .map_err(|e| e.to_string())?
            .geometry();
        let text = geometry.text(entity).map_err(|e| e.to_string())?.clone();
        let Some(layout) = text.geometry_path.clone() else {
            return Ok(false);
        };
        let path_is_arc = geometry.arc(layout.path).is_ok();
        let fields = draft_from_model(&text.style, &layout, path_is_arc);
        let path = layout.path;
        let working_scale = snapshot.parameters.units().working_scale();
        self.sketch_tool = Some(SketchToolState::GeometryText(Box::new(
            SketchGeometryTextTool {
                edit,
                generation,
                working_scale,
                draft: Some(GeometryTextActiveDraft {
                    path,
                    fields,
                    entity: Some(entity),
                    last_applied: Some((text.style, layout)),
                }),
                font_families: OnceLock::new(),
            },
        )));
        self.sketch_memory.context = None;
        self.highlight_geometry_text_path(edit, path);
        Ok(true)
    }

    pub(in crate::owner) fn process_sketch_geometry_text(
        &mut self,
        mut tool: Box<SketchGeometryTextTool>,
        event: ViewportEvent,
        window: &dyn HeadWindow,
    ) -> bool {
        if matches!(
            event,
            ViewportEvent::Input(ViewportInput::Key {
                key: ViewportKey::Cancel,
                pressed: true
            })
        ) {
            self.command_notice = Some(DesktopCommandNotice::Ready);
            return true;
        }
        let wants_path = tool
            .draft
            .as_ref()
            .is_none_or(|d| d.fields.path_pick_active);
        if wants_path
            && let ViewportEvent::Input(ViewportInput::Button {
                button: ViewportButton::Left,
                pressed: false,
                position,
                ..
            }) = event
        {
            match self.pick_geometry_text_path(tool.edit, position, window) {
                Ok(Some((path, path_is_arc))) => {
                    if let Some(active) = tool.draft.as_mut() {
                        active.path = path;
                        active.fields.path_is_arc = path_is_arc;
                        active.fields.path_pick_active = false;
                    } else {
                        tool.draft = Some(GeometryTextActiveDraft {
                            path,
                            fields: default_draft(path_is_arc),
                            entity: None,
                            last_applied: None,
                        });
                    }
                    let edit = tool.edit;
                    self.sketch_tool = Some(SketchToolState::GeometryText(tool));
                    self.highlight_geometry_text_path(edit, path);
                    return true;
                }
                Ok(None) => {
                    self.sketch_tool = Some(SketchToolState::GeometryText(tool));
                    return true;
                }
                Err(cause) => {
                    self.command_notice = Some(DesktopCommandNotice::AuthoringFailed { cause });
                    self.sketch_tool = Some(SketchToolState::GeometryText(tool));
                    return true;
                }
            }
        }
        self.sketch_tool = Some(SketchToolState::GeometryText(tool));
        false
    }

    pub(in crate::owner) fn gui_sketch_geometry_text(&self) -> Option<GuiSketchGeometryTextDraft> {
        let Some(SketchToolState::GeometryText(tool)) = &self.sketch_tool else {
            return None;
        };
        tool.draft.as_ref().map(|d| d.fields.clone())
    }

    pub(in crate::owner) fn gui_sketch_geometry_text_font_families(&self) -> Option<Arc<[String]>> {
        let Some(SketchToolState::GeometryText(tool)) = &self.sketch_tool else {
            return None;
        };
        tool.draft.as_ref()?;
        Some(tool.installed_families().clone())
    }

    pub(in crate::owner) fn sketch_geometry_text_command(
        &mut self,
        action: GuiSketchGeometryTextAction,
    ) -> Result<bool, String> {
        self.check_sketch_tool_context();
        let Some(SketchToolState::GeometryText(mut tool)) = self.sketch_tool.take() else {
            return Ok(false);
        };
        let Some(active) = tool.draft.as_mut() else {
            self.sketch_tool = Some(SketchToolState::GeometryText(tool));
            return Ok(false);
        };
        match action {
            GuiSketchGeometryTextAction::DraftChanged(fields) => {
                active.fields = *fields;
                self.sketch_tool = Some(SketchToolState::GeometryText(tool));
                Ok(true)
            }
            GuiSketchGeometryTextAction::SelectGeometry => {
                active.fields.path_pick_active = !active.fields.path_pick_active;
                self.sketch_tool = Some(SketchToolState::GeometryText(tool));
                Ok(true)
            }
            GuiSketchGeometryTextAction::OpenNestedFormat => {
                active.fields.nested_format_open = true;
                active.fields.nested_format_draft = Some(GuiSketchTextDraft {
                    content: active.fields.content.clone(),
                    family: active.fields.family.clone(),
                    height_mm: active.fields.height_mm.clone(),
                    rotation_degrees: "0".into(),
                    h_align: active.fields.h_align.clone(),
                    v_align: TEXT_ALIGN_BASELINE,
                    formatting: active.fields.formatting.clone(),
                });
                self.sketch_tool = Some(SketchToolState::GeometryText(tool));
                Ok(true)
            }
            GuiSketchGeometryTextAction::AcceptNestedFormat(nested) => {
                active.fields.content = nested.content;
                active.fields.nested_format_open = false;
                active.fields.nested_format_draft = None;
                self.sketch_tool = Some(SketchToolState::GeometryText(tool));
                Ok(true)
            }
            GuiSketchGeometryTextAction::CancelNestedFormat => {
                active.fields.nested_format_open = false;
                active.fields.nested_format_draft = None;
                self.sketch_tool = Some(SketchToolState::GeometryText(tool));
                Ok(true)
            }
            GuiSketchGeometryTextAction::Cancel => {
                self.clear_geometry_text_highlight(tool.edit);
                self.command_notice = Some(DesktopCommandNotice::Ready);
                Ok(true)
            }
            GuiSketchGeometryTextAction::Update(fields) => {
                active.fields = *fields;
                let result = self.apply_geometry_text_commit(&mut tool);
                let path = tool.highlighted_path();
                let edit = tool.edit;
                self.sketch_tool = Some(SketchToolState::GeometryText(tool));
                if let Some(p) = path {
                    self.highlight_geometry_text_path(edit, p);
                }
                result.map(|()| true)
            }
            GuiSketchGeometryTextAction::Accept(fields) => {
                active.fields = *fields;
                let needs_commit = build_model_payload(active)
                    .map(|payload| active.last_applied.as_ref() != Some(&payload))?;
                if needs_commit && let Err(cause) = self.apply_geometry_text_commit(&mut tool) {
                    self.sketch_tool = Some(SketchToolState::GeometryText(tool));
                    return Err(cause);
                }
                self.clear_geometry_text_highlight(tool.edit);
                self.command_notice = Some(DesktopCommandNotice::Ready);
                Ok(true)
            }
        }
    }

    fn apply_geometry_text_commit(
        &mut self,
        tool: &mut SketchGeometryTextTool,
    ) -> Result<(), String> {
        let Some(active) = tool.draft.as_mut() else {
            return Ok(());
        };
        if active.fields.content.trim().is_empty() {
            return Err("geometry text content is empty".into());
        }
        let (style, layout) = build_model_payload(active)?;
        let edit = tool.edit;
        let snapshot = self
            .files
            .workspace()
            .session(edit.document)
            .map_err(|e| e.to_string())?
            .snapshot();
        let geometry = snapshot
            .sketches
            .get(edit.sketch)
            .map_err(|e| e.to_string())?
            .geometry();
        let options = oblikovati_martensite::planar_curve::sketch::SketchSamplingOptionsV1 {
            working_scale: tool.working_scale,
            deflection: (style.height / tool.working_scale / 64.0).max(1e-4),
            maximum_curve_points: 4096,
        };
        let index = geometry.read_index();
        oblikovati_martensite::planar_curve::sketch::sample_geometry_text(
            &index, &style, &layout, options,
        )?;
        let _ = snapshot;

        if let Some(entity) = active.entity {
            let style_c = style.clone();
            let layout_c = layout.clone();
            self.files
                .commands(edit.document)
                .map_err(|e| e.to_string())?
                .run("Update geometry text", |snapshot, _| {
                    snapshot.edit_sketch_geometry_text(edit.sketch, entity, style_c, layout_c)
                })
                .map_err(|e| e.to_string())?;
        } else {
            let style_c = style.clone();
            let layout_c = layout.clone();
            let id = self
                .files
                .commands(edit.document)
                .map_err(|e| e.to_string())?
                .run("Create geometry text", |snapshot, ids| {
                    snapshot.create_sketch_geometry_text(edit.sketch, style_c, layout_c, ids)
                })
                .map_err(|e| e.to_string())?;
            active.entity = Some(id);
        }
        active.last_applied = Some((style, layout));
        tool.generation = self.capture_sketch_tool_context()?.1;
        Ok(())
    }

    fn pick_geometry_text_path(
        &self,
        edit: HeadSketchEdit,
        pixel: [i32; 2],
        window: &dyn HeadWindow,
    ) -> Result<Option<(SketchEntityId, bool)>, String> {
        let Some(oblikovati_session::selection::SketchPickTarget::Entity(entity)) =
            self.resolve_sketch_target(edit, pixel, window)?
        else {
            return Ok(None);
        };
        let snapshot = self
            .files
            .workspace()
            .session(edit.document)
            .map_err(|e| e.to_string())?
            .snapshot();
        let geometry = snapshot
            .sketches
            .get(edit.sketch)
            .map_err(|e| e.to_string())?
            .geometry();
        if geometry.line(entity).is_ok() {
            Ok(Some((entity, false)))
        } else if geometry.arc(entity).is_ok() {
            Ok(Some((entity, true)))
        } else {
            Ok(None)
        }
    }

    fn highlight_geometry_text_path(&mut self, edit: HeadSketchEdit, path: SketchEntityId) {
        if let Ok(mut commands) = self.files.commands(edit.document) {
            let _ = commands.set_sketch_selection(
                edit.sketch,
                Some(oblikovati_session::selection::SketchPickTarget::Entity(
                    path,
                )),
                oblikovati_session::selection::SelectionClickMode::Replace,
                false,
            );
        }
    }

    fn clear_geometry_text_highlight(&mut self, edit: HeadSketchEdit) {
        if let Ok(mut commands) = self.files.commands(edit.document) {
            let _ = commands.set_sketch_selection(
                edit.sketch,
                None,
                oblikovati_session::selection::SelectionClickMode::Replace,
                false,
            );
        }
    }
}
