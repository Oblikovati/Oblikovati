// SPDX-License-Identifier: GPL-2.0-only
//! Pure nested in-place assembly edit stack, Return availability, and undo/redo transition log.
use super::InPlaceComponentKind;

/// One active level in a nested in-place assembly edit stack.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InPlaceEditLevel {
    /// Assembly document owning this occurrence.
    pub owner_document: u64,
    /// Stable occurrence session identity within `owner_document`.
    pub occurrence_session_id: u64,
    /// Occurrence index within `owner_document` when entered (fallback when `session_id == 0`).
    pub occurrence_index: usize,
    /// Display name of the occurrence (for example `SubAssembly:1` or `LeafPart:1`).
    pub occurrence_name: String,
    /// Resolved component document ID referenced by this occurrence, if loaded.
    pub target_document: Option<u64>,
    /// Component kind of the edited occurrence.
    pub kind: InPlaceComponentKind,
}

/// Target level for leaving an in-place component edit environment.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum InPlaceReturnTarget {
    /// Leave the current level and return to its immediate parent component.
    Parent,
    /// Return directly to the top-level assembly (distinct from Parent only at depth >= 2).
    Top,
}

impl InPlaceReturnTarget {
    /// Canonical UI and history label for this Return target.
    /// Example: `assert_eq!(InPlaceReturnTarget::Top.label(), "Return to Top");`
    pub fn label(self) -> &'static str {
        match self {
            Self::Parent => "Return to Parent",
            Self::Top => "Return to Top",
        }
    }
}

/// Availability of Return targets derived from the current in-place edit depth.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct InPlaceReturnAvailability {
    depth: usize,
}

impl InPlaceReturnAvailability {
    /// Compute Return target availability for `depth` (`0` = top-level assembly).
    /// Example: `assert!(!InPlaceReturnAvailability::for_depth(1).can_return_to_top());`
    pub fn for_depth(depth: usize) -> Self {
        Self { depth }
    }

    /// Current nested in-place edit depth (`0` when not editing in place).
    pub fn depth(self) -> usize {
        self.depth
    }

    /// Whether leaving the current in-place edit level to its parent is available.
    pub fn can_return_to_parent(self) -> bool {
        self.depth >= 1
    }

    /// Whether returning directly to the top-level assembly is distinct and available.
    /// Explicitly disabled at depth 0 and at depth 1 where Parent == Top (#3960).
    pub fn can_return_to_top(self) -> bool {
        self.depth >= 2
    }

    /// Whether `target` is available at the current depth.
    pub fn can_return(self, target: InPlaceReturnTarget) -> bool {
        match target {
            InPlaceReturnTarget::Parent => self.can_return_to_parent(),
            InPlaceReturnTarget::Top => self.can_return_to_top(),
        }
    }
}

/// One undoable/redoable transition across nested in-place edit levels.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InPlaceTransitionEntry {
    pub label: String,
    pub document_undo_labels: Vec<String>,
    pub before: Vec<InPlaceEditLevel>,
    pub after: Vec<InPlaceEditLevel>,
}

/// Nested in-place edit stack and transition undo/redo history for one top-level assembly.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct InPlaceEditHistory {
    levels: Vec<InPlaceEditLevel>,
    undo_stack: Vec<InPlaceTransitionEntry>,
    redo_stack: Vec<InPlaceTransitionEntry>,
}

impl InPlaceEditHistory {
    /// Active nested edit levels from depth 1 (child of top assembly) to current level.
    pub fn levels(&self) -> &[InPlaceEditLevel] {
        &self.levels
    }

    /// Innermost active in-place edit level, if any.
    pub fn current(&self) -> Option<&InPlaceEditLevel> {
        self.levels.last()
    }

    /// Current nesting depth (`0` when at the top-level assembly).
    pub fn depth(&self) -> usize {
        self.levels.len()
    }

    /// Return target availability at the current depth.
    pub fn availability(&self) -> InPlaceReturnAvailability {
        InPlaceReturnAvailability::for_depth(self.levels.len())
    }

    /// Enter `next_levels` and record an undoable transition anchored at `doc_undo_labels`.
    /// Example: `history.enter(vec![sub_level], &[])`.
    pub fn enter(
        &mut self,
        next_levels: Vec<InPlaceEditLevel>,
        doc_undo_labels: &[String],
    ) -> bool {
        if next_levels.is_empty() || next_levels == self.levels {
            return false;
        }
        let target_name = next_levels
            .last()
            .map_or("Component", |level| level.occurrence_name.as_str());
        let label = format!("Edit In-Place: {target_name}");
        self.record_transition(label, next_levels, doc_undo_labels);
        true
    }

    /// Return to `target` (Parent or Top) and record an undoable transition.
    /// Example: `history.return_to(InPlaceReturnTarget::Parent, &[])`.
    pub fn return_to(&mut self, target: InPlaceReturnTarget, doc_undo_labels: &[String]) -> bool {
        if !self.availability().can_return(target) {
            return false;
        }
        let next_levels = match target {
            InPlaceReturnTarget::Parent => self.levels[..self.levels.len() - 1].to_vec(),
            InPlaceReturnTarget::Top => Vec::new(),
        };
        self.record_transition(target.label().to_owned(), next_levels, doc_undo_labels);
        true
    }

    /// Labels of consecutive undoable in-place transitions at `doc_undo_labels`, oldest first.
    pub fn undo_labels_at(&self, doc_undo_labels: &[String]) -> Vec<String> {
        let mut labels = Vec::new();
        for entry in self.undo_stack.iter().rev() {
            if entry.document_undo_labels != doc_undo_labels {
                break;
            }
            labels.push(entry.label.clone());
        }
        labels.reverse();
        labels
    }

    /// Label of the next undoable in-place transition if it sits on top of `doc_undo_labels`.
    pub fn undo_label_at(&self, doc_undo_labels: &[String]) -> Option<&str> {
        self.undo_stack
            .last()
            .filter(|entry| entry.document_undo_labels == doc_undo_labels)
            .map(|entry| entry.label.as_str())
    }

    /// Label of the next redoable in-place transition if it sits on top of `doc_undo_labels`.
    pub fn redo_label_at(&self, doc_undo_labels: &[String]) -> Option<&str> {
        self.redo_stack
            .last()
            .filter(|entry| entry.document_undo_labels == doc_undo_labels)
            .map(|entry| entry.label.as_str())
    }

    /// Undo the latest in-place transition if anchored at `doc_undo_labels`.
    pub fn undo_at(&mut self, doc_undo_labels: &[String]) -> Option<&[InPlaceEditLevel]> {
        self.undo_label_at(doc_undo_labels)?;
        let entry = self.undo_stack.pop()?;
        self.levels = entry.before.clone();
        self.redo_stack.push(entry);
        Some(&self.levels)
    }

    /// Redo the latest undone in-place transition if anchored at `doc_undo_labels`.
    pub fn redo_at(&mut self, doc_undo_labels: &[String]) -> Option<&[InPlaceEditLevel]> {
        self.redo_label_at(doc_undo_labels)?;
        let entry = self.redo_stack.pop()?;
        self.levels = entry.after.clone();
        self.undo_stack.push(entry);
        Some(&self.levels)
    }

    fn record_transition(
        &mut self,
        label: String,
        after: Vec<InPlaceEditLevel>,
        doc_undo_labels: &[String],
    ) {
        let before = std::mem::replace(&mut self.levels, after.clone());
        self.redo_stack.clear();
        self.undo_stack.push(InPlaceTransitionEntry {
            label,
            document_undo_labels: doc_undo_labels.to_vec(),
            before,
            after,
        });
    }
}

#[cfg(test)]
#[path = "assembly_in_place_return_tests.rs"]
mod tests;
