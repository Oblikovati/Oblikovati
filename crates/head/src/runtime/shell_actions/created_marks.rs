// SPDX-License-Identifier: GPL-2.0-only
//! The marks of the relations that came into the open sketch while the user worked in it (#4430).
//! The document setting "Display constraints on creation" controls them. The document does not
//! store this, thus it is not in Undo.

use crate::runtime::DesktopRuntime;
use oblikovati_command_core::SketchAnnotation;
use oblikovati_foundation::{DocumentId, DocumentSketchId};
use oblikovati_workspace::DocumentFiles;
use std::collections::BTreeSet;

#[derive(Default)]
pub(in crate::runtime) struct CreatedMarks {
    sketch: Option<(DocumentId, DocumentSketchId)>,
    /// The relations that the sketch had at the last look.
    known: BTreeSet<u64>,
    shown: BTreeSet<u64>,
}

impl CreatedMarks {
    /// True for a relation of the open sketch that is new since the user opened it.
    pub(in crate::runtime) fn shows(&self, sketch: u64, constraint: u64) -> bool {
        self.sketch.is_some_and(|(_, id)| id.0 == sketch) && self.shown.contains(&constraint)
    }

    /// The relations that a sketch has when it opens are not new.
    fn follow(
        &mut self,
        open: Option<(DocumentId, DocumentSketchId)>,
        relations: BTreeSet<u64>,
        display: bool,
    ) {
        if self.sketch != open {
            *self = Self {
                sketch: open,
                known: relations,
                shown: BTreeSet::new(),
            };
            return;
        }
        if display {
            self.shown.extend(relations.difference(&self.known));
        }
        // A deleted relation stays known: Undo brings it back as it was, and not as a new one.
        self.known.extend(relations);
    }

    pub(in crate::runtime) fn hide(&mut self, constraint: u64) {
        self.shown.remove(&constraint);
    }

    pub(in crate::runtime) fn hide_all(&mut self) {
        self.shown.clear();
    }
}

impl<F: DocumentFiles> DesktopRuntime<F> {
    /// A sketch that opens or closes does not change the document, thus the annotations stay as they
    /// are. The marks must know the open sketch before its next change.
    pub(in crate::runtime) fn follow_opened_marks(&mut self) {
        let document = self.workspace.active_document_id();
        if self.frame.created_marks.sketch != document.zip(self.active_sketch()) {
            self.follow_created_marks();
        }
    }

    /// Look for new relations in the annotations that the window shows now.
    pub(in crate::runtime) fn follow_created_marks(&mut self) {
        let document = self.workspace.active_document_id();
        let open = document.zip(self.active_sketch());
        let relations = open.map_or_else(BTreeSet::new, |(_, sketch)| {
            let rows = self.frame.annotations.iter();
            rows.filter_map(|row| relation_of(row, sketch)).collect()
        });
        let settings = self.active_sketch_settings();
        let display = settings.is_none_or(|settings| settings.display_constraints_on_creation);
        self.frame.created_marks.follow(open, relations, display);
    }
}

fn relation_of(row: &SketchAnnotation, open: DocumentSketchId) -> Option<u64> {
    match row {
        SketchAnnotation::Relation {
            sketch, constraint, ..
        } if *sketch == open.0 => Some(*constraint),
        _ => None,
    }
}
