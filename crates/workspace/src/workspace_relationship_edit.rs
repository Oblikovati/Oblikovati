// SPDX-License-Identifier: GPL-2.0-only
//! The relationships of an assembly for its windows and its browser (#4433).

use crate::{
    types::WorkspaceError, workspace::Workspace, workspace_desktop::WorkspaceDisplaySnapshot,
};
use oblikovati_api::types::Matrix;
use oblikovati_assembly::{
    AssemblyCommandSlice, AssemblyDocument, AssemblySources, RelationshipChange, RelationshipKey,
    RelationshipRecord,
};
use oblikovati_foundation::{Dimension, DocumentId, DomainError};
use oblikovati_storage::DocumentFiles;
use std::collections::BTreeSet;

/// What a change of a relationship does, before the assembly changes.
#[derive(Clone, Debug, PartialEq)]
pub struct RelationshipPreview {
    /// The relationship that the change makes or changes.
    pub key: RelationshipKey,
    /// The components that move, with their new placement. A relationship that has a conflict or
    /// that is suppressed moves nothing, and then this is the place that it asks for.
    pub moved: Vec<(u64, Matrix)>,
    /// The relationships that the solver can no longer hold together with the others.
    pub conflicts: Vec<RelationshipKey>,
    /// The place (cm) of the first origin of a joint, its axis, and the direction of the zero turn.
    pub frame: Option<[[f64; 3]; 3]>,
    /// A moved component has a common volume with another one; only
    /// [`Workspace::relationship_motion`] examines this.
    pub collides: bool,
}

impl<F: DocumentFiles> Workspace<F> {
    /// The constraints and the joints of the assembly in front.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// assert!(ws.relationship_records().is_empty());
    /// ```
    pub fn relationship_records(&self) -> Vec<RelationshipRecord> {
        let session = self.active_document().and_then(|it| it.as_assembly());
        session.map_or_else(Vec::new, |it| it.document().relationship_records())
    }

    /// Change one relationship of an assembly as one undo step.
    ///
    /// # Example
    /// ```
    /// use oblikovati_assembly::{RelationshipChange, RelationshipKey};
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let id = oblikovati_foundation::DocumentId::new(7).unwrap();
    /// let change = RelationshipChange::Delete(RelationshipKey::Joint(1));
    /// assert!(ws.change_relationship(id, "Delete", &change).is_err());
    /// ```
    pub fn change_relationship(
        &mut self,
        assembly: DocumentId,
        label: &str,
        change: &RelationshipChange,
    ) -> Result<RelationshipKey, WorkspaceError> {
        let sources = self.state.assembly_sources(assembly);
        let edited = self.edit_assembly(assembly, label, |doc| {
            AssemblyCommandSlice::change_relationship(doc, &sources, change)
        });
        edited.map(|(key, _)| key)
    }

    /// The number that a text means, in centimeters, radians, or without a unit. A number without
    /// a unit is in `unit`: "mm", "deg", "s" (seconds), or "ul". The text can use the parameters of
    /// the assembly.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let ws = Workspace::new(MemoryDocumentFiles::default());
    /// let id = oblikovati_foundation::DocumentId::new(7).unwrap();
    /// assert!(ws.assembly_quantity(id, "15 mm", "mm").is_err(), "no assembly is open");
    /// ```
    pub fn assembly_quantity(
        &self,
        assembly: DocumentId,
        text: &str,
        unit: &str,
    ) -> Result<f64, WorkspaceError> {
        let params = self
            .state
            .require_assembly(assembly)?
            .document()
            .parameters();
        eval_quantity_in_unit(params, text, unit)
    }
}

fn eval_quantity_in_unit(
    params: &oblikovati_parameters::ParameterSheet,
    text: &str,
    unit: &str,
) -> Result<f64, WorkspaceError> {
    let value = eval_in_unit_expr(params, text, text.trim(), unit)?;
    if value.dimension == unit_dimension(unit) {
        return Ok(value.value);
    }
    if value.dimension != Dimension::Unitless {
        return Err(quantity_error(
            text,
            unit,
            format!("got {:?}", value.dimension),
        ));
    }
    let expr = format!("({}) * 1 {unit}", text.trim());
    Ok(eval_in_unit_expr(params, text, &expr, unit)?.value)
}

fn eval_in_unit_expr(
    params: &oblikovati_parameters::ParameterSheet,
    raw: &str,
    expr: &str,
    unit: &str,
) -> Result<oblikovati_foundation::Quantity, WorkspaceError> {
    params
        .evaluate_expression(expr)
        .map_err(|c| quantity_error(raw, unit, c.to_string()))
}

fn quantity_error(text: &str, unit: &str, cause: String) -> WorkspaceError {
    WorkspaceError::Invalid(format!(
        "value {text:?}: expected a value in {unit}; {cause}"
    ))
}

impl<F: DocumentFiles> Workspace<F> {
    /// Solve a change on a copy of the assembly.
    ///
    /// # Example
    /// ```
    /// use oblikovati_assembly::{RelationshipChange, RelationshipKey};
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let id = oblikovati_foundation::DocumentId::new(7).unwrap();
    /// let change = RelationshipChange::Suppress(RelationshipKey::Joint(1), true);
    /// assert!(ws.preview_relationship(id, &change).is_err());
    /// ```
    pub fn preview_relationship(
        &mut self,
        assembly: DocumentId,
        change: &RelationshipChange,
    ) -> Result<RelationshipPreview, WorkspaceError> {
        let sources = self.state.assembly_sources(assembly);
        let (mut solved, _) = self.solved_copy(assembly, &sources, change)?;
        if !solved.conflicts.is_empty() || is_suppressed(change) {
            solved.moved = self.moved_alone(assembly, &sources, change)?;
        }
        Ok(solved)
    }

    /// Solve a batch of changes together on one copy of the assembly (e.g. Multiselect).
    pub fn preview_relationships(
        &mut self,
        assembly: DocumentId,
        changes: &[RelationshipChange],
    ) -> Result<RelationshipPreview, WorkspaceError> {
        let sources = self.state.assembly_sources(assembly);
        let before = self.state.require_assembly(assembly)?.document();
        let mut after = before.clone();
        let mut last_key = RelationshipKey::Constraint(0);
        for change in changes {
            last_key = AssemblyCommandSlice::change_relationship(&mut after, &sources, change)?;
        }
        let mut solved = build_preview(before, &after, &sources, last_key)?;
        if (!solved.conflicts.is_empty() || changes.iter().all(is_suppressed))
            && let Some(first) = changes.first()
        {
            solved.moved = self.moved_alone(assembly, &sources, first)?;
        }
        Ok(solved)
    }

    /// The components that move when only the relationship of `change` holds them (#4378).
    fn moved_alone(
        &self,
        assembly: DocumentId,
        sources: &AssemblySources,
        change: &RelationshipChange,
    ) -> Result<Vec<(u64, Matrix)>, WorkspaceError> {
        let before = self.state.require_assembly(assembly)?.document();
        let mut alone = before.clone();
        let _ = AssemblyCommandSlice::connect_alone(&mut alone, sources, change)?;
        moved_components(before, &alone)
    }

    /// Solve a change on a copy of the assembly in front, and give the picture of the copy (#4433).
    /// With `finds_collisions` the preview tells if a moved component is in another component. A
    /// motion that a contact set stops is refused (#4391).
    ///
    /// # Example
    /// ```
    /// use oblikovati_assembly::{RelationshipChange, RelationshipKey};
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let id = oblikovati_foundation::DocumentId::new(7).unwrap();
    /// let change = RelationshipChange::Value(RelationshipKey::Constraint(1), 2.0);
    /// assert!(ws.relationship_motion(id, &change, true).is_err());
    /// ```
    pub fn relationship_motion(
        &mut self,
        assembly: DocumentId,
        change: &RelationshipChange,
        finds_collisions: bool,
    ) -> Result<(RelationshipPreview, WorkspaceDisplaySnapshot), WorkspaceError> {
        let sources = self.state.assembly_sources(assembly);
        let (mut solved, after) = self.solved_copy(assembly, &sources, change)?;
        let before = self.state.require_assembly(assembly)?.document();
        if AssemblyCommandSlice::contact_stops(before, &after, &sources)? {
            return Err(contact_stop_error());
        }
        if finds_collisions {
            solved.collides = AssemblyCommandSlice::collides_after(before, &after, &sources)?;
        }
        let picture = self.state.display_of_assembly_copy(assembly, &after)?;
        Ok((solved, picture))
    }

    /// The placement of a component of the assembly in front on the straight way to `to` where a
    /// contact set stops it, or `to` when nothing stops it (#4391).
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::{MemoryDocumentFiles, Workspace};
    /// let mut ws = Workspace::new(MemoryDocumentFiles::default());
    /// let to = oblikovati_api::types::Matrix::default();
    /// assert!(ws.reach_before_contact(1, &to).is_err(), "no assembly is in front");
    /// ```
    pub fn reach_before_contact(
        &mut self,
        component: u64,
        to: &Matrix,
    ) -> Result<Matrix, WorkspaceError> {
        let assembly = self.active_document_id().ok_or_else(|| {
            WorkspaceError::Invalid(format!("move component {component}: expected an assembly"))
        })?;
        let sources = self.state.assembly_sources(assembly);
        let document = self.state.require_assembly(assembly)?.document();
        let found = AssemblyCommandSlice::reach_before_contact(document, &sources, component, to)?;
        Ok(found)
    }

    fn solved_copy(
        &self,
        assembly: DocumentId,
        sources: &AssemblySources,
        change: &RelationshipChange,
    ) -> Result<(RelationshipPreview, AssemblyDocument), WorkspaceError> {
        let before = self.state.require_assembly(assembly)?.document();
        let mut after = before.clone();
        let key = AssemblyCommandSlice::change_relationship(&mut after, sources, change)?;
        let preview = build_preview(before, &after, sources, key)?;
        Ok((preview, after))
    }
}

fn build_preview(
    before: &AssemblyDocument,
    after: &AssemblyDocument,
    sources: &AssemblySources,
    key: RelationshipKey,
) -> Result<RelationshipPreview, WorkspaceError> {
    let frame = match key {
        RelationshipKey::Joint(id) => AssemblyCommandSlice::joint_frame(after, sources, id),
        RelationshipKey::Constraint(_) => None,
    };
    Ok(RelationshipPreview {
        key,
        moved: moved_components(before, after)?,
        conflicts: preview_conflicts(before, after, key),
        frame,
        collides: false,
    })
}

fn preview_conflicts(
    before: &AssemblyDocument,
    after: &AssemblyDocument,
    key: RelationshipKey,
) -> Vec<RelationshipKey> {
    let known = unhealthy(before);
    let after_unhealthy = unhealthy(after);
    let mut conflicts: Vec<_> = after_unhealthy.difference(&known).copied().collect();
    if conflicts.is_empty() && after_unhealthy.contains(&key) {
        conflicts.push(key);
    }
    conflicts
}

fn unit_dimension(unit: &str) -> Dimension {
    match unit {
        "mm" => Dimension::Length,
        "deg" => Dimension::Angle,
        "s" => Dimension::Time,
        _ => Dimension::Unitless,
    }
}

fn contact_stop_error() -> WorkspaceError {
    DomainError::Validation {
        subject: "motion".into(),
        expected:
            "the members of a contact set beside each other; this position puts one into another"
                .into(),
    }
    .into()
}

const fn is_suppressed(change: &RelationshipChange) -> bool {
    match change {
        RelationshipChange::Add(request) | RelationshipChange::Replace(_, request) => {
            request.suppressed
        }
        _ => false,
    }
}

fn unhealthy(assembly: &AssemblyDocument) -> BTreeSet<RelationshipKey> {
    let records = assembly.relationship_records().into_iter();
    let unhealthy = records.filter(|record| !record.is_healthy());
    unhealthy.map(|record| record.key()).collect()
}

fn moved_components(
    before: &AssemblyDocument,
    after: &AssemblyDocument,
) -> Result<Vec<(u64, Matrix)>, WorkspaceError> {
    let pairs = before.occurrences().iter().zip(after.occurrences());
    let moved = pairs.filter(|(old, new)| old.transform != new.transform);
    moved
        .map(|(_, new)| {
            let placement = new.placement().map_err(WorkspaceError::Invalid)?;
            Ok((new.session_id, placement))
        })
        .collect()
}
