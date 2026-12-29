// SPDX-License-Identifier: GPL-2.0-only

//! The selected entities of the open sketch, and the commands that use them (#4308).

use crate::{
    selection::{SelectionItem, SelectionKind},
    types::WorkspaceError,
    workspace::Workspace,
    workspace_sketch_commit::{edited_sketch, sketch_error},
};
use oblikovati_api::{
    types::{INFERENCE_SCOPE_CURRENT_COMMAND, SketchFormatModes},
    wire::{CommandLineResult, SketchInferenceScopeView},
};
use oblikovati_command_core::{PanelControlSpec, PanelValue, ToolPick};
use oblikovati_foundation::{DocumentId, SketchConstraintId};
use oblikovati_sketch::{
    DocumentSketchId, Sketch2D, SketchConstraintKind, SketchConstraintSlice, SketchEntityId,
};
use oblikovati_storage::DocumentFiles;

/// These tools use the position of the click, thus a selection is not sufficient for them.
const CLICKED_POSITION_TOOLS: [&str; 4] = [
    "Sketch.Trim",
    "Sketch.Extend",
    "Sketch.Split",
    SPLINE_INSERT_TOOL,
];

/// This tool adds a point to the spline at the click.
pub(crate) const SPLINE_INSERT_TOOL: &str = "Sketch.Spline.InsertPoint";

pub(crate) const DIMENSION_TOOL: &str = "Sketch.Dimension";

/// The role of a pick that comes from the selection, and not from a click.
const SELECTED_ENTITY_ROLE: &str = "selection";

impl<F: DocumentFiles> Workspace<F> {
    /// Select the entity of the open sketch at `point`. `extend` adds it to the selection or takes
    /// it away; without `extend`, a click on nothing clears the selection.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// ws.select_sketch_entity_at([0.0; 2], 0.1, false);
    /// assert!(ws.selected_sketch_entities().is_empty());
    /// ```
    pub fn select_sketch_entity_at(&mut self, point: [f64; 2], radius: f64, extend: bool) {
        let near = self.sketch_entities_near(point, radius);
        match near.first() {
            Some((entity, _)) => drop(self.select_sketch_entity(*entity, extend)),
            None if !extend => drop(self.clear_selection()),
            None => {}
        }
    }

    /// Select the entity at `point` for a menu. A selected entity keeps the full selection, and a
    /// point without an entity does not change the selection.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// ws.select_sketch_entity_for_menu([0.0; 2], 0.1);
    /// assert!(ws.selected_sketch_entities().is_empty());
    /// ```
    pub fn select_sketch_entity_for_menu(&mut self, point: [f64; 2], radius: f64) {
        let near = self.sketch_entities_near(point, radius);
        let entity = near.first().map(|(id, _)| *id);
        let selected = self.selected_sketch_entities();
        if entity.is_some_and(|entity| !selected.contains(&entity)) {
            self.select_sketch_entity_at(point, radius, false);
        }
    }

    /// The selected entities that the open sketch still has.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.selected_sketch_entities().is_empty());
    /// ```
    pub fn selected_sketch_entities(&self) -> Vec<u64> {
        self.selected_sketch_items(entity_prefix, |sketch, id| {
            sketch.entity_kind(SketchEntityId(id)).is_ok()
        })
    }

    /// Select an entity of the open sketch by its number. `extend` adds it to the selection or
    /// takes it away. False when the open sketch does not have it.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(!ws.select_sketch_entity(4, false));
    /// ```
    pub fn select_sketch_entity(&mut self, entity: u64, extend: bool) -> bool {
        let known = self.edited_geometry();
        if !known.is_some_and(|sketch| sketch.entity_kind(SketchEntityId(entity)).is_ok()) {
            return false;
        }
        let Some((document, sketch)) = self.open_sketch() else {
            return false;
        };
        self.choose_sketch_item(document, entity_prefix(sketch), entity, extend);
        true
    }

    /// Select a dimension or a relation of the open sketch by its number. `extend` adds it to the
    /// selection or takes it away. False when the open sketch does not have it.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(!ws.select_sketch_constraint(4, false));
    /// ```
    pub fn select_sketch_constraint(&mut self, constraint: u64, extend: bool) -> bool {
        let known = self.edited_geometry();
        if !known.is_some_and(|sketch| has_constraint(sketch, constraint)) {
            return false;
        }
        let Some((document, sketch)) = self.open_sketch() else {
            return false;
        };
        self.choose_sketch_item(document, constraint_prefix(sketch), constraint, extend);
        true
    }

    /// The selected dimensions and relations that the open sketch still has.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.selected_sketch_constraints().is_empty());
    /// ```
    pub fn selected_sketch_constraints(&self) -> Vec<u64> {
        self.selected_sketch_items(constraint_prefix, has_constraint)
    }

    fn selected_sketch_items(
        &self,
        prefix: fn(DocumentSketchId) -> String,
        exists: fn(&Sketch2D, u64) -> bool,
    ) -> Vec<u64> {
        let Some(((document, sketch), geometry)) = self.open_sketch().zip(self.edited_geometry())
        else {
            return Vec::new();
        };
        let prefix = prefix(sketch);
        let items = self.state.selection.items().iter();
        items
            .filter(|item| item.document == document)
            .filter_map(|item| item.reference_key.strip_prefix(&prefix)?.parse().ok())
            .filter(|id| exists(geometry, *id))
            .collect()
    }

    /// Add a placed block of the open sketch to the selection; an entity test does not know it.
    pub(crate) fn select_placed_block(&mut self, instance: u64) {
        if let Some((document, sketch)) = self.open_sketch() {
            self.choose_sketch_item(document, entity_prefix(sketch), instance, true);
        }
    }

    fn choose_sketch_item(&mut self, document: DocumentId, prefix: String, id: u64, extend: bool) {
        let reference_key = format!("{prefix}{id}");
        let item = SelectionItem {
            document,
            kind: SelectionKind::SketchEntity,
            label: reference_key.clone(),
            reference_key,
        };
        if extend {
            self.state.toggle_selection(item);
        } else {
            self.state.select_single(item);
        }
    }

    /// Delete the selected entities, dimensions, and relations, with the relations that need the
    /// entities, as one undo step. Returns the number of deleted entities and the number of
    /// selected dimensions and relations.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.delete_sketch_selection().is_err());
    /// ```
    pub fn delete_sketch_selection(&mut self) -> Result<[usize; 2], WorkspaceError> {
        let (entities, relations) = self.selected_sketch_delete_targets();
        let non_empty = !entities.is_empty() || !relations.is_empty();
        let (document, sketch) = self.open_sketch().filter(|_| non_empty).ok_or_else(|| {
            WorkspaceError::Invalid(
                "delete sketch geometry: expected selected entities or constraints in an open sketch, got none".into(),
            )
        })?;
        let label = match entities.is_empty() {
            true => "Delete Sketch Constraints",
            false => "Delete Sketch Geometry",
        };
        let deleted = self.state.edit_sketch_owner(document, label, |part| {
            part.delete_sketch_items(sketch, &entities, &relations)
        })?;
        self.clear_selection();
        Ok([deleted, relations.len()])
    }

    fn selected_sketch_delete_targets(&self) -> (Vec<SketchEntityId>, Vec<SketchConstraintId>) {
        let entities = self
            .selected_sketch_entities()
            .into_iter()
            .map(SketchEntityId)
            .collect();
        let relations = self
            .selected_sketch_constraints()
            .into_iter()
            .map(SketchConstraintId)
            .collect();
        (entities, relations)
    }

    /// Put the label of a dimension of the open sketch at `to`, in sketch centimeters, as one undo
    /// step. The geometry and the value stay.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.move_sketch_dimension(4, [1.0, 2.0]).is_err());
    /// ```
    pub fn move_sketch_dimension(
        &mut self,
        dimension: u64,
        to: [f64; 2],
    ) -> Result<(), WorkspaceError> {
        let (document, sketch) = self.open_sketch().ok_or_else(|| {
            WorkspaceError::Invalid(format!(
                "move dimension {dimension}: expected an open sketch, got none"
            ))
        })?;
        let dimension = SketchConstraintId(dimension);
        self.state
            .edit_sketch_owner(document, "Move Dimension", |part| {
                part.edit_sketches(|sketches, _, _| {
                    let moved = sketches.set_dimension_text_point(sketch, dimension, to);
                    moved.map_err(sketch_error)
                })
            })
    }

    /// The selected dimensions of the open sketch, and for each one if it is driven.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.selected_sketch_dimensions().is_empty());
    /// ```
    pub fn selected_sketch_dimensions(&self) -> Vec<(u64, bool)> {
        let Some(geometry) = self.edited_geometry() else {
            return Vec::new();
        };
        let selected = self.selected_sketch_constraints().into_iter();
        let driven = |id| geometry.dimension_is_reference(SketchConstraintId(id)).ok();
        selected.filter_map(|id| Some((id, driven(id)?))).collect()
    }

    /// Make the selected dimensions driven, or let all of them set their sizes when they are
    /// driven now. This is one step in the history.
    ///
    /// # Errors
    /// Refuses a dimension that would over-constrain the sketch; then nothing changes.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.toggle_driven_dimensions().is_err());
    /// ```
    pub fn toggle_driven_dimensions(&mut self) -> Result<bool, WorkspaceError> {
        let selected = self.selected_sketch_dimensions();
        let open = self.open_sketch().filter(|_| !selected.is_empty());
        let (document, sketch) = open.ok_or_else(|| {
            WorkspaceError::Invalid(
                "driven dimension: expected a selected dimension in the open sketch".into(),
            )
        })?;
        let driven = !selected.iter().all(|(_, driven)| *driven);
        let edit = self
            .state
            .edit_sketch_owner(document, "Driven Dimension", |part| {
                let mut changed = selected.iter().filter(|(_, before)| *before != driven);
                changed
                    .try_for_each(|(id, _)| part.set_sketch_dimension_driven(sketch, *id, driven))
            });
        edit.map(|_| driven)
    }

    /// The sizes that the active Dimension tool can measure, and the one that is chosen.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.dimension_measures().is_empty());
    /// ```
    pub fn dimension_measures(&self) -> Vec<(&'static str, bool)> {
        let slice = SketchConstraintSlice::new(SketchConstraintKind::GeneralDimension);
        let tool = self.state.repl.active_tool();
        let tool = tool.filter(|tool| tool.command_id() == DIMENSION_TOOL);
        let Some((tool, geometry)) = tool.zip(self.edited_geometry()) else {
            return Vec::new();
        };
        slice.measures(&tool.commit_values(), geometry)
    }

    /// Give the selected entities to the sketch command that starts, and clear the selection.
    /// `None` when the command takes no selection. The command can finish with these picks.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.pick_selection_with_sketch_tool().is_none());
    /// ```
    pub fn pick_selection_with_sketch_tool(&mut self) -> Option<CommandLineResult> {
        let selected = self.selected_sketch_entities();
        if selected.is_empty() || !self.tool_takes_a_selection() {
            return None;
        }
        self.clear_selection();
        let mut step = None;
        for id in selected {
            let finished = self.pick_selected_entity_for_tool(id);
            let more = finished.awaiting && finished.error.is_empty();
            step = Some(finished);
            if !more {
                break;
            }
        }
        step
    }

    fn pick_selected_entity_for_tool(&mut self, id: u64) -> CommandLineResult {
        let pick = ToolPick::Entity {
            id: id.to_string(),
            role: SELECTED_ENTITY_ROLE.into(),
        };
        let taken = self.state.repl.apply_viewport_pick(pick);
        self.commit_finished_tool(taken)
    }

    /// The format that new geometry gets in the sketches of the active document.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert!(!Workspace::new(MemoryDocumentFiles::default()).sketch_format_modes().construction);
    /// ```
    pub fn sketch_format_modes(&self) -> SketchFormatModes {
        let document = self.state.active_document_id();
        let sessions = &self.state.session_scalars.sketch.sketch_wire_sessions;
        let session = document.and_then(|document| sessions.get(&document));
        session.map_or_else(Default::default, |session| session.format_modes().clone())
    }

    /// The geometry that the line tool may infer relations from in one sketch.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let scope = Workspace::new(MemoryDocumentFiles::default()).sketch_inference_scope(1);
    /// assert_eq!(scope.scope, oblikovati_api::types::INFERENCE_SCOPE_CURRENT_COMMAND);
    /// ```
    pub fn sketch_inference_scope(&self, sketch: u64) -> SketchInferenceScopeView {
        let document = self.state.active_document_id();
        let sessions = &self.state.session_scalars.sketch.sketch_wire_sessions;
        let session = document.and_then(|document| sessions.get(&document));
        let stored = session.and_then(|session| session.inference_scope(sketch));
        let (scope, entities) = stored
            .cloned()
            .unwrap_or((INFERENCE_SCOPE_CURRENT_COMMAND, Vec::new()));
        SketchInferenceScopeView {
            sketch_index: self.sketch_wire_index(sketch).unwrap_or_default(),
            scope,
            entities: Some(entities),
        }
    }

    /// True when `entity` is a point entity in the open sketch.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert!(!Workspace::new(MemoryDocumentFiles::default()).sketch_entity_is_point(1));
    /// ```
    pub fn sketch_entity_is_point(&self, entity: u64) -> bool {
        self.edited_geometry().is_some_and(|sketch| {
            sketch
                .entity_kind(SketchEntityId(entity))
                .is_ok_and(|kind| kind == oblikovati_api::types::SKETCH_ENTITY_POINT)
        })
    }

    /// The line in the open sketch whose midpoint is within `radius` (cm) of `point`, nearest first.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// assert_eq!(
    ///     Workspace::new(MemoryDocumentFiles::default()).sketch_midpoint_entity_near([0.0, 0.0], 0.1),
    ///     None
    /// );
    /// ```
    pub fn sketch_midpoint_entity_near(&self, point: [f64; 2], radius: f64) -> Option<u64> {
        let sketch = self.edited_geometry()?;
        sketch
            .lines()
            .iter()
            .filter_map(|line| {
                let a = sketch.point(line.endpoints[0]).ok()?.position;
                let b = sketch.point(line.endpoints[1]).ok()?.position;
                let dist = (point[0] - (a[0] + b[0]) * 0.5).hypot(point[1] - (a[1] + b[1]) * 0.5);
                (dist <= radius).then_some((dist, line.id.0))
            })
            .min_by(|(d1, _), (d2, _)| d1.total_cmp(d2))
            .map(|(_, id)| id)
    }

    /// A new shape is construction geometry while the construction format is on.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// ws.apply_sketch_format_to_tool();
    /// ```
    pub fn apply_sketch_format_to_tool(&mut self) {
        let modes = self.sketch_format_modes();
        for (on, control) in [
            (modes.construction, "construction"),
            (modes.center_point, "center_point"),
        ] {
            if on && self.tool_has_control(control) {
                self.edit_active_tool_field(control, PanelValue::Toggle(true));
            }
        }
    }

    fn tool_takes_a_selection(&self) -> bool {
        let tool = self.state.repl.active_tool();
        let command = tool.map(|tool| tool.command_id()).unwrap_or_default();
        command.starts_with("Sketch.")
            && !CLICKED_POSITION_TOOLS.contains(&command)
            && self.tool_has_control("entities")
    }

    fn tool_has_control(&self, wanted: &str) -> bool {
        let spec = self.state.repl.active_tool().map(|tool| tool.panel_spec());
        let sections = spec.into_iter().flat_map(|spec| spec.sections);
        let mut controls = sections.flat_map(|section| section.controls);
        controls.any(|control| match control {
            PanelControlSpec::Selector { id, .. } | PanelControlSpec::Toggle { id, .. } => {
                id == wanted
            }
            _ => false,
        })
    }

    pub(crate) fn open_sketch(&self) -> Option<(DocumentId, DocumentSketchId)> {
        let document = self.state.active_document_id()?;
        let sketch = edited_sketch(&self.state, document).ok()?;
        Some((document, sketch))
    }
}

pub(crate) fn entity_prefix(sketch: DocumentSketchId) -> String {
    format!("sketch:{}/entity/", sketch.0)
}

/// Dimensions and relations have one number range in a sketch.
fn constraint_prefix(sketch: DocumentSketchId) -> String {
    format!("sketch:{}/constraint/", sketch.0)
}

fn has_constraint(sketch: &Sketch2D, id: u64) -> bool {
    let mut constraints = sketch.constraints().iter();
    constraints.any(|constraint| constraint.id.0 == id)
}
