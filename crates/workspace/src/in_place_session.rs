// SPDX-License-Identifier: GPL-2.0-only
//! The levels of an edit in place, and the undo and redo of the steps between them (#4438).

use crate::types::CameraState;
use oblikovati_api::types::ProjectionTypeEnum;
use oblikovati_foundation::DocumentId;

pub(crate) type DocumentCamera = (CameraState, ProjectionTypeEnum);

/// Where to go from a component that is edited in place.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum InPlaceReturnTarget {
    /// The assembly that contains the edited component.
    Parent,
    /// The assembly where the edit in place started.
    Top,
}

impl InPlaceReturnTarget {
    /// The name in the menus and in the undo list.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::InPlaceReturnTarget;
    /// assert_eq!(InPlaceReturnTarget::Top.label(), "Return to Top");
    /// ```
    pub fn label(self) -> &'static str {
        match self {
            Self::Parent => "Return to Parent",
            Self::Top => "Return to Top",
        }
    }

    /// The parent of the first level is the top, thus Top has its own work from level 2.
    ///
    /// # Example
    /// ```
    /// use oblikovati_workspace::InPlaceReturnTarget;
    /// assert!(InPlaceReturnTarget::Parent.available_at(1));
    /// assert!(!InPlaceReturnTarget::Top.available_at(1));
    /// ```
    pub fn available_at(self, depth: usize) -> bool {
        match self {
            Self::Parent => depth >= 1,
            Self::Top => depth >= 2,
        }
    }
}

/// One component on the way from the top assembly to the edited component.
#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct InPlaceLevel {
    pub(crate) owner: DocumentId,
    pub(crate) occurrence: u64,
    pub(crate) name: String,
    pub(crate) component: DocumentId,
}

/// The last change of the document in front. A step between levels is the next one to undo only
/// while no other change came after it.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct HistoryPlace {
    pub(crate) document: DocumentId,
    pub(crate) last_change: Option<u64>,
}

#[derive(Clone, Debug)]
pub(crate) struct InPlaceStep {
    pub(crate) label: String,
    pub(crate) before: Vec<InPlaceLevel>,
    pub(crate) after: Vec<InPlaceLevel>,
    pub(crate) left: HistoryPlace,
    pub(crate) entered: HistoryPlace,
}

/// An undone step, and the number that the next change of the document would have. A new change
/// takes that number, and then the step cannot be done again.
#[derive(Clone, Debug)]
struct UndoneStep {
    step: InPlaceStep,
    next_change: u64,
}

/// One edit in place. It sleeps while a document other than the edited one is in front.
#[derive(Debug)]
pub(crate) struct InPlaceSession {
    pub(crate) top: DocumentId,
    pub(crate) levels: Vec<InPlaceLevel>,
    /// The camera that the edited component had in its own window; the edit in place shows the
    /// component from the camera of the assembly.
    pub(crate) own_camera: Option<(DocumentId, Option<DocumentCamera>)>,
    undo: Vec<InPlaceStep>,
    redo: Vec<UndoneStep>,
}

impl InPlaceSession {
    pub(crate) fn new(top: DocumentId) -> Self {
        Self {
            top,
            levels: Vec::new(),
            own_camera: None,
            undo: Vec::new(),
            redo: Vec::new(),
        }
    }

    /// The document that the session edits now.
    pub(crate) fn edited(&self) -> DocumentId {
        document_of(self.top, &self.levels)
    }

    pub(crate) fn mentions(&self, document: DocumentId) -> bool {
        let undone = self.redo.iter().map(|undone| &undone.step);
        let steps = self.undo.iter().chain(undone);
        let kept = steps.flat_map(|step| step.before.iter().chain(&step.after));
        let mut levels = self.levels.iter().chain(kept);
        self.top == document || levels.any(|level| level.component == document)
    }

    pub(crate) fn levels_after(&self, target: InPlaceReturnTarget) -> Vec<InPlaceLevel> {
        match target {
            InPlaceReturnTarget::Parent => {
                let parent = self.levels.len().saturating_sub(1);
                self.levels[..parent].to_vec()
            }
            InPlaceReturnTarget::Top => Vec::new(),
        }
    }

    pub(crate) fn record(&mut self, step: InPlaceStep) {
        self.redo.clear();
        self.undo.push(step);
    }

    pub(crate) fn next_undo(&self, place: HistoryPlace) -> Option<&InPlaceStep> {
        self.undo.last().filter(|step| step.entered == place)
    }

    pub(crate) fn next_redo(&self, place: HistoryPlace, next_change: u64) -> Option<&InPlaceStep> {
        let undone = self.redo.last()?;
        let same = undone.step.left == place && undone.next_change == next_change;
        same.then_some(&undone.step)
    }

    /// Note that the last step is undone; `next_change` is of the document in front after it.
    pub(crate) fn step_undone(&mut self, next_change: u64) {
        let step = self.undo.pop();
        let undone = step.map(|step| UndoneStep { step, next_change });
        self.redo.extend(undone);
    }

    pub(crate) fn step_done_again(&mut self) {
        let undone = self.redo.pop();
        self.undo.extend(undone.map(|undone| undone.step));
    }
}

pub(crate) fn document_of(top: DocumentId, levels: &[InPlaceLevel]) -> DocumentId {
    levels.last().map_or(top, |level| level.component)
}
